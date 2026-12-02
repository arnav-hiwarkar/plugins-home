use crate::cmd::git;
use crate::envfile;
use crate::repos::{discover, task_worktrees};
use crate::session::{stamp_path, started_at};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, UNIX_EPOCH};

pub const MAX_ATTEMPTS: u32 = 3;
const DEFAULT_TIMEOUT_SECS: u64 = 480;
const LOOKBACK_SECS: i64 = 4 * 3600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    pub name: String,
    pub workspace: PathBuf,
}

pub fn crate_of(file: &Path) -> Option<Crate> {
    let mut package: Option<(String, PathBuf)> = None;
    for dir in file.ancestors().skip(1) {
        let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        if package.is_none() && text.contains("[package]") {
            package = Some((package_name(&text)?, dir.to_path_buf()));
        }
        if text.contains("[workspace]") {
            let (name, _) = package?;
            return Some(Crate {
                name,
                workspace: dir.to_path_buf(),
            });
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    package.map(|(name, dir)| Crate {
        name,
        workspace: dir,
    })
}

fn package_name(manifest: &str) -> Option<String> {
    let section = manifest.split("[package]").nth(1)?;
    let section = section.split("\n[").next()?;
    section.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "name").then(|| value.trim().trim_matches('"').to_string())
    })
}

fn modified_since(file: &Path, since: i64) -> bool {
    std::fs::metadata(file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .is_some_and(|secs| secs >= since)
}

pub fn changed_crates(root: &Path, since: i64) -> BTreeMap<PathBuf, Vec<String>> {
    let repos = discover(root);
    let mut dirs: Vec<PathBuf> = repos.iter().map(|r| r.path.clone()).collect();
    dirs.extend(task_worktrees(root, &repos).into_iter().map(|w| w.path));
    let mut out: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for dir in dirs {
        let Some(status) = git(&dir, &["status", "--porcelain", "--untracked-files=all"]) else {
            continue;
        };
        for line in status.lines() {
            let Some(rel) = line.get(3..) else { continue };
            let rel = rel.rsplit(" -> ").next().unwrap_or(rel);
            if !(rel.ends_with(".rs") || rel.ends_with("Cargo.toml")) {
                continue;
            }
            let file = dir.join(rel);
            if !file.exists() || !modified_since(&file, since) {
                continue;
            }
            if let Some(krate) = crate_of(&file) {
                let names = out.entry(krate.workspace).or_default();
                if !names.contains(&krate.name) {
                    names.push(krate.name);
                }
            }
        }
    }
    out
}

pub enum Outcome {
    Clean,
    Skipped(String),
    Failed(String),
}

fn run_with_timeout(mut cmd: Command, timeout: Duration) -> Result<(bool, String), String> {
    let path = std::env::temp_dir().join(format!("ws-check-{}.log", std::process::id()));
    let log = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    let err = log.try_clone().map_err(|e| e.to_string())?;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(err)
        .spawn()
        .map_err(|e| e.to_string())?;
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) => break Some(status),
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            None => std::thread::sleep(Duration::from_millis(250)),
        }
    };
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    match status {
        Some(s) => Ok((s.success(), text)),
        None => Err(format!("timed out after {}s", timeout.as_secs())),
    }
}

fn errors_only(log: &str) -> String {
    let lines: Vec<&str> = log
        .lines()
        .filter(|l| {
            l.starts_with("error")
                || l.contains(": error")
                || l.starts_with("warning: unused")
                || l.contains("-->")
        })
        .take(60)
        .collect();
    if lines.is_empty() {
        log.lines()
            .rev()
            .take(30)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        lines.join("\n")
    }
}

pub fn run(root: &Path, session: &str) -> Outcome {
    if envfile::get(root, "WS_CHECK").as_deref() == Some("0") {
        return Outcome::Skipped("WS_CHECK=0".to_string());
    }
    let since = started_at(session).unwrap_or_else(|| crate::status::now_secs() - LOOKBACK_SECS);
    let crates = changed_crates(root, since);
    if crates.is_empty() {
        return Outcome::Clean;
    }
    let clippy = envfile::get(root, "WS_CHECK_CMD").as_deref() == Some("clippy");
    let timeout = envfile::get(root, "WS_CHECK_TIMEOUT")
        .and_then(|t| t.parse().ok())
        .unwrap_or(DEFAULT_TIMEOUT_SECS);
    let mut failures = Vec::new();
    let mut skipped = Vec::new();
    for (workspace, names) in crates {
        let target = std::env::var_os("CARGO_TARGET_DIR")
            .map_or_else(|| workspace.join("target"), PathBuf::from);
        if !target.is_dir() {
            skipped.push(format!(
                "{} (cold target; run `cargo check -p {}` yourself)",
                workspace.display(),
                names.join(" -p ")
            ));
            continue;
        }
        let mut cmd = Command::new("cargo");
        cmd.current_dir(&workspace)
            .arg(if clippy { "clippy" } else { "check" })
            .arg("--all-targets")
            .arg("--message-format=short")
            .arg("--quiet");
        for name in &names {
            cmd.arg("-p").arg(name);
        }
        if clippy {
            cmd.args(["--", "-D", "warnings"]);
        }
        match run_with_timeout(cmd, Duration::from_secs(timeout)) {
            Ok((true, _)) => {}
            Ok((false, log)) => failures.push(format!(
                "{} -p {}:\n{}",
                workspace.display(),
                names.join(" -p "),
                errors_only(&log)
            )),
            Err(e) => skipped.push(format!("{}: {e}", workspace.display())),
        }
    }
    if !failures.is_empty() {
        Outcome::Failed(failures.join("\n\n"))
    } else if !skipped.is_empty() {
        Outcome::Skipped(skipped.join("; "))
    } else {
        Outcome::Clean
    }
}

pub fn attempts_path(session: &str) -> PathBuf {
    let mut p = stamp_path(session).into_os_string();
    p.push(".check");
    PathBuf::from(p)
}

pub fn bump_attempts(session: &str) -> u32 {
    let path = attempts_path(session);
    let n = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0)
        + 1;
    let _ = std::fs::write(&path, n.to_string());
    n
}

pub fn reset_attempts(session: &str) {
    let _ = std::fs::remove_file(attempts_path(session));
}
