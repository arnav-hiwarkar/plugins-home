use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use ws::guard::{self, Ctx, Verdict};
use ws::{check, session, status, sync, task, workspace};

const USAGE: &str = "ws: the artCraft/plugins workspace tool

  ws status                          repos, task worktrees, memory, catalogue expiry, disk
  ws doctor                          tools, remotes, hooks binary, memory path, disk
  ws sync [--quick]                  rewrite docs/repos.md; full: also settings.local.json and upstream push URLs
  ws task new <repo> <slug> [--base <ref>]
                                     worktree wt/<repo>-<slug> on wip/<slug> from origin/plugins (else origin/main)
  ws task list                       open task worktrees
  ws task done <repo> <slug> [--force]
                                     remove the worktree and its target dir once its head is pushed (branch kept)
  ws hook <session-start|guard|fmt|check>
                                     Claude Code hook entry points (read the hook JSON on stdin)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if matches!(words.first(), Some(&"-h" | &"--help" | &"help") | None) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(root) = workspace::find_root() else {
        eprintln!(
            "ws: no workspace found (no {} above here)",
            workspace::MARKER
        );
        return if words.first() == Some(&"hook") {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(2)
        };
    };
    match run(&root, &words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ws: {message}");
            ExitCode::from(1)
        }
    }
}

fn run(root: &Path, words: &[&str]) -> Result<(), String> {
    match words {
        ["status"] => {
            status::lines(root).iter().for_each(|l| println!("{l}"));
            Ok(())
        }
        ["doctor"] => {
            let checks = status::doctor(root);
            let failed = checks.iter().filter(|(ok, _)| !ok).count();
            for (ok, what) in &checks {
                println!("{} {what}", if *ok { "ok  " } else { "FAIL" });
            }
            if failed == 0 {
                Ok(())
            } else {
                Err(format!("{failed} checks failed"))
            }
        }
        ["sync", "--quick"] => {
            let changed = sync::quick(root)?;
            println!(
                "{} {}",
                sync::MAP,
                if changed { "updated" } else { "unchanged" }
            );
            Ok(())
        }
        ["sync"] => {
            let report = sync::full(root)?;
            println!(
                "{} {}; {} written",
                sync::MAP,
                if report.map_changed {
                    "updated"
                } else {
                    "unchanged"
                },
                sync::SETTINGS_LOCAL
            );
            report.notes.iter().for_each(|n| println!("note: {n}"));
            Ok(())
        }
        ["task", "new", repo, slug, rest @ ..] => {
            let base = match rest {
                [] => None,
                ["--base", b] => Some(*b),
                _ => return Err("usage: ws task new <repo> <slug> [--base <ref>]".to_string()),
            };
            let path = task::new(root, repo, slug, base)?;
            println!("{}", path.display());
            println!(
                "branch {}{slug}; build here so the worktree keeps its own target/",
                task::BRANCH_PREFIX
            );
            Ok(())
        }
        ["task", "list"] => {
            let repos = ws::repos::discover(root);
            for w in ws::repos::task_worktrees(root, &repos) {
                println!(
                    "{:<44} {:<16} {} dirty {}",
                    w.path.strip_prefix(root).unwrap_or(&w.path).display(),
                    w.repo,
                    w.branch,
                    ws::cmd::dirty_count(&w.path)
                );
            }
            Ok(())
        }
        ["task", "done", repo, slug, rest @ ..] => {
            let force = match rest {
                [] => false,
                ["--force"] => true,
                _ => return Err("usage: ws task done <repo> <slug> [--force]".to_string()),
            };
            let done = task::done(root, repo, slug, force)?;
            println!(
                "removed {} (branch {} kept)",
                done.removed.display(),
                done.branch
            );
            Ok(())
        }
        ["hook", name] => hook(root, name),
        _ => Err(format!("unknown command; run `ws help`\n{USAGE}")),
    }
}

fn stdin_json() -> Value {
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

fn field<'a>(v: &'a Value, path: &[&str]) -> Option<&'a str> {
    path.iter().try_fold(v, |acc, key| acc.get(key))?.as_str()
}

fn hook(root: &Path, name: &str) -> Result<(), String> {
    let input = stdin_json();
    let session_id = field(&input, &["session_id"]).unwrap_or("none").to_string();
    match name {
        "session-start" => {
            session::mark_start(&session_id);
            let out = json!({
                "hookSpecificOutput": {
                    "hookEventName": "SessionStart",
                    "additionalContext": session::brief(root),
                }
            });
            println!("{out}");
            Ok(())
        }
        "guard" => {
            let cwd = field(&input, &["cwd"]).map_or_else(|| root.to_path_buf(), PathBuf::from);
            let ctx = Ctx {
                root: root.to_path_buf(),
                cwd: cwd.clone(),
                macos: cfg!(target_os = "macos"),
            };
            let verdict = match field(&input, &["tool_name"]) {
                Some("Bash") => guard::bash(
                    field(&input, &["tool_input", "command"]).unwrap_or(""),
                    &ctx,
                ),
                Some("Edit" | "Write" | "MultiEdit" | "NotebookEdit") => {
                    let path = field(&input, &["tool_input", "file_path"])
                        .or_else(|| field(&input, &["tool_input", "notebook_path"]))
                        .unwrap_or("");
                    let exists = workspace::normalize(&cwd, path).exists();
                    guard::file_write(path, exists, &ctx)
                }
                _ => Verdict::Allow,
            };
            let (decision, reason) = match verdict {
                Verdict::Allow => return Ok(()),
                Verdict::Ask(r) => ("ask", r),
                Verdict::Deny(r) => ("deny", r),
            };
            let out = json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": decision,
                    "permissionDecisionReason": format!("ws guard: {reason}"),
                }
            });
            println!("{out}");
            Ok(())
        }
        "fmt" => {
            if let Some(path) =
                field(&input, &["tool_input", "file_path"]).filter(|p| p.ends_with(".rs"))
            {
                rustfmt(Path::new(path));
            }
            Ok(())
        }
        "check" => {
            match check::run(root, &session_id) {
                check::Outcome::Clean => check::reset_attempts(&session_id),
                check::Outcome::Skipped(why) => {
                    check::reset_attempts(&session_id);
                    eprintln!("ws check skipped: {why}");
                }
                check::Outcome::Failed(errors) => {
                    let n = check::bump_attempts(&session_id);
                    if n <= check::MAX_ATTEMPTS {
                        let out = json!({
                            "decision": "block",
                            "reason": format!(
                                "ws check (attempt {n}/{}): crates you changed do not compile. Fix these, or say why they are expected to fail:\n{errors}",
                                check::MAX_ATTEMPTS
                            ),
                        });
                        println!("{out}");
                    } else {
                        check::reset_attempts(&session_id);
                        eprintln!(
                            "ws check: still failing after {} attempts; stopping anyway",
                            check::MAX_ATTEMPTS
                        );
                    }
                }
            }
            Ok(())
        }
        other => Err(format!("unknown hook {other}")),
    }
}

fn edition_for(file: &Path) -> Option<String> {
    for dir in file.ancestors().skip(1) {
        let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let found = text.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            let key = key.trim();
            (key == "edition").then(|| value.trim().trim_matches('"').to_string())
        });
        if let Some(edition) = found.filter(|e| e.starts_with("20")) {
            return Some(edition);
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    None
}

fn rustfmt(file: &Path) {
    if !file.is_file() {
        return;
    }
    let edition = edition_for(file).unwrap_or_else(|| "2021".to_string());
    let _ = Command::new("rustfmt")
        .arg("--edition")
        .arg(edition)
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
