use crate::workspace::{normalize, owner_dir, WORKTREES};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Ask(String),
    Deny(String),
}

impl Verdict {
    fn rank(&self) -> u8 {
        match self {
            Verdict::Allow => 0,
            Verdict::Ask(_) => 1,
            Verdict::Deny(_) => 2,
        }
    }

    fn worst(self, other: Verdict) -> Verdict {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
}

#[derive(Debug, Clone)]
pub struct Ctx {
    pub root: PathBuf,
    pub cwd: PathBuf,
    pub macos: bool,
}

const SECRETS: &[&str] = &[
    "catalogue.key",
    ".config/craft/",
    "id_ed25519",
    "id_rsa",
    "gh auth token",
    "find-generic-password",
    "find-internet-password",
    "dump-keychain",
];

const SIGNING_WORKFLOWS: &[&str] = &["nightly-sign.yml", "release.yml"];

const MUTATORS: &[&str] = &[
    "sed -i", "perl -i", "> ", ">>", "tee ", "mv ", "cp ", "rm ", "truncate", "git rm", "git mv",
];

const PROTECTED: &[&str] = &[
    ".claude/memory",
    ".claude/agent-memory",
    "LESSONS.md",
    "docs/decisions",
];

const GH_NEEDS_REPO: &[&str] = &[
    "pr",
    "issue",
    "run",
    "workflow",
    "release",
    "cache",
    "label",
    "ruleset",
    "attestation",
];

const SCRIPT_EXTENSIONS: &[&str] = &["py", "sh", "bash", "zsh", "fish", "pl", "rb"];

fn deny(rule: &str, why: &str) -> Verdict {
    Verdict::Deny(format!("{rule}: {why}"))
}

pub fn bash(command: &str, ctx: &Ctx) -> Verdict {
    let lower = command.to_lowercase();
    let mut verdict = Verdict::Allow;
    if let Some(hit) = SECRETS.iter().find(|s| lower.contains(*s)) {
        return deny(
            "RULES 26",
            &format!("never read, print, copy or move signing keys or tokens (matched {hit:?})"),
        );
    }
    if lower.contains("store index build") {
        return deny(
            "Catalogue",
            "`store index build` uses the unix time as the serial and raises the serial floor for good; only the owner publishes, with `catalogue resign`",
        );
    }
    if lower.contains("catalogue resign") || lower.contains("catalogue sign") {
        return deny(
            "RULES 26",
            "only the owner signs the catalogue, by hand on archbox (docs/runbooks/catalogue-resign.md)",
        );
    }
    if SIGNING_WORKFLOWS.iter().any(|w| lower.contains(w))
        && MUTATORS.iter().any(|m| lower.contains(m))
    {
        return deny(
            "Signing",
            "never edit nightly-sign.yml, release.yml or anything holding signing material",
        );
    }
    if (lower.contains("while ") || lower.contains("until "))
        && (lower.contains("pgrep") || lower.contains("sleep"))
    {
        return deny(
            "RULES 19",
            "no polling loops; wait on the process or task directly (t3_background_wait, or run it in the foreground)",
        );
    }
    let mut dir = ctx.cwd.clone();
    for segment in segments(command) {
        let words = words(&segment);
        let (assigns, rest) = split_assignments(&words);
        let Some(program) = rest.first().map(|p| basename(p)) else {
            for (key, value) in &assigns {
                verdict = verdict.worst(target_dir(key, value, &dir, ctx));
            }
            continue;
        };
        for (key, value) in &assigns {
            verdict = verdict.worst(target_dir(key, value, &dir, ctx));
        }
        let args: Vec<&str> = rest.iter().skip(1).map(String::as_str).collect();
        let v = match program {
            "cd" => {
                if let Some(next) = args.first() {
                    dir = normalize(&dir, next);
                }
                Verdict::Allow
            }
            "export" => args
                .iter()
                .filter_map(|a| a.split_once('='))
                .fold(Verdict::Allow, |acc, (k, v)| acc.worst(target_dir(k, v, &dir, ctx))),
            "git" => git(&args, &dir, ctx),
            "gh" => gh(&args),
            "cargo" => cargo(&args, ctx),
            "rm" | "rmdir" | "unlink" | "trash" => remove(&args),
            "osascript" | "screencapture" => Verdict::Ask(
                "RULES 20: launching or scripting windowed apps needs the task to say so; confirm this is the proof lane".to_string(),
            ),
            "open" if args.iter().any(|a| *a == "-a" || a.ends_with(".app")) => Verdict::Ask(
                "RULES 20: launching the windowed app needs the task to say so; close it after".to_string(),
            ),
            _ => Verdict::Allow,
        };
        verdict = verdict.worst(v);
        if matches!(verdict, Verdict::Deny(_)) {
            return verdict;
        }
    }
    verdict
}

pub fn file_write(path: &str, exists: bool, ctx: &Ctx) -> Verdict {
    let lower = path.to_lowercase();
    if SECRETS.iter().any(|s| lower.contains(s)) || lower.ends_with(".key") {
        return deny("RULES 26", "never write signing keys or tokens");
    }
    if SIGNING_WORKFLOWS
        .iter()
        .any(|w| lower.ends_with(&format!(".github/workflows/{w}")))
    {
        return deny(
            "Signing",
            "never edit nightly-sign.yml, release.yml or anything holding signing material",
        );
    }
    let full = normalize(&ctx.cwd, path);
    if full == ctx.root.join("docs/repos.md") {
        return deny(
            "Generated",
            "docs/repos.md is written by `ws sync`; edit REPOS.md instead",
        );
    }
    let script = full
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SCRIPT_EXTENSIONS.contains(&e));
    if script && !exists {
        return deny(
            "RULES 11",
            "Rust only: tools, checks and helpers are Rust commands in craft-ext, an xtask, or tools/ws",
        );
    }
    Verdict::Allow
}

fn git(args: &[&str], dir: &Path, ctx: &Ctx) -> Verdict {
    let mut base = dir.to_path_buf();
    let mut i = 0;
    while let Some(arg) = args.get(i) {
        match *arg {
            "-C" => {
                if let Some(d) = args.get(i + 1) {
                    base = normalize(&base, d);
                }
                i += 2;
            }
            "-c" | "--git-dir" | "--work-tree" | "--namespace" => i += 2,
            a if a.starts_with('-') => i += 1,
            _ => break,
        }
    }
    let Some(sub) = args.get(i) else {
        return Verdict::Allow;
    };
    let rest = args.get(i + 1..).unwrap_or(&[]);
    match *sub {
        "push" => push(rest),
        "branch"
            if rest
                .iter()
                .any(|a| matches!(*a, "-D" | "-d" | "--delete") || is_cluster(a, &['D', 'd'])) =>
        {
            deny(
                "RULES 9",
                "never delete branches without the owner; list them for the owner instead",
            )
        }
        "worktree" if rest.first() == Some(&"add") => {
            worktree_add(rest.get(1..).unwrap_or(&[]), &base, ctx)
        }
        "remote"
            if rest.iter().any(|a| a.contains("storytold"))
                && rest.first() != Some(&"get-url")
                && !rest.iter().any(|a| a.starts_with("DISABLED")) =>
        {
            deny(
                "RULES 5",
                "storytold remotes are fetch-only; push URL stays DISABLED",
            )
        }
        _ => Verdict::Allow,
    }
}

fn is_cluster(arg: &str, flags: &[char]) -> bool {
    arg.starts_with('-')
        && !arg.starts_with("--")
        && arg.chars().skip(1).any(|c| flags.contains(&c))
}

fn push(args: &[&str]) -> Verdict {
    let force = args.iter().any(|a| {
        matches!(*a, "--force" | "--mirror" | "--force-if-includes")
            || a.starts_with("--force-with-lease")
            || is_cluster(a, &['f'])
    });
    if force {
        return deny(
            "RULES 9",
            "never force-push; push a new branch or merge instead",
        );
    }
    if args.iter().any(|a| a.contains("storytold")) {
        return deny("RULES 5", "never push to storytold");
    }
    let positional: Vec<&str> = args
        .iter()
        .filter(|a| !a.starts_with('-'))
        .copied()
        .collect();
    if positional.first() == Some(&"upstream") {
        return deny("RULES 5", "upstream is storytold and read-only");
    }
    let deleting = args
        .iter()
        .any(|a| *a == "--delete" || is_cluster(a, &['d']))
        || positional.iter().skip(1).any(|r| r.starts_with(':'));
    if deleting {
        return deny("RULES 9", "never delete remote branches without the owner");
    }
    if positional.iter().skip(1).any(|r| r.starts_with('+')) {
        return deny("RULES 9", "a +refspec is a force-push");
    }
    Verdict::Allow
}

fn worktree_add(args: &[&str], base: &Path, ctx: &Ctx) -> Verdict {
    let mut i = 0;
    let mut path = None;
    while let Some(arg) = args.get(i) {
        match *arg {
            "-b" | "-B" | "--reason" => i += 2,
            a if a.starts_with('-') => i += 1,
            a => {
                path = Some(a);
                break;
            }
        }
    }
    let Some(path) = path else {
        return Verdict::Allow;
    };
    let full = normalize(base, path);
    let wt = ctx.root.join(WORKTREES);
    if full.starts_with(&wt) && full != wt {
        Verdict::Allow
    } else {
        deny(
            "RULES 7",
            &format!(
                "task worktrees live under {}; use `ws task new <repo> <slug>`",
                wt.display()
            ),
        )
    }
}

fn gh(args: &[&str]) -> Verdict {
    if args.iter().any(|a| a.contains("storytold")) {
        return deny("RULES 5", "never touch storytold with gh");
    }
    let Some(sub) = args.first() else {
        return Verdict::Allow;
    };
    if matches!(*sub, "secret" | "variable") {
        return deny("RULES 26", "secrets and variables are the owner's");
    }
    let has_repo = args.iter().any(|a| {
        *a == "-R"
            || *a == "--repo"
            || a.starts_with("--repo=")
            || (a.starts_with("-R") && a.len() > 2)
    });
    if GH_NEEDS_REPO.contains(sub) && !has_repo {
        return deny("RULES 5", "always pass --repo arnav-hiwarkar/<name> to gh");
    }
    Verdict::Allow
}

fn cargo(args: &[&str], ctx: &Ctx) -> Verdict {
    let testing = args.iter().any(|a| matches!(*a, "test" | "nextest"));
    let whole = args.iter().any(|a| matches!(*a, "--workspace" | "--all"));
    if ctx.macos && testing && whole {
        return deny(
            "RULES 18",
            "no whole-workspace test runs on the Mac; test the touched crates with -p, full suites run on CI",
        );
    }
    Verdict::Allow
}

fn remove(args: &[&str]) -> Verdict {
    match args.iter().find(|a| PROTECTED.iter().any(|p| a.contains(p))) {
        Some(hit) => deny(
            "Memory",
            &format!("{hit} holds memory, lessons or decisions; edit it, never delete it (or run /curate-memory)"),
        ),
        None => Verdict::Allow,
    }
}

fn target_dir(key: &str, value: &str, dir: &Path, ctx: &Ctx) -> Verdict {
    if key != "CARGO_TARGET_DIR" {
        return Verdict::Allow;
    }
    let target = normalize(dir, value);
    let owner = owner_dir(&ctx.root, dir);
    let shared_wt = target.starts_with(ctx.root.join(WORKTREES)) && !target.starts_with(&owner);
    let outside = target.starts_with(&ctx.root) && !target.starts_with(&owner);
    if shared_wt || outside {
        deny(
            "LESSONS",
            &format!(
                "one target dir per worktree: {} is outside {}",
                target.display(),
                owner.display()
            ),
        )
    } else {
        Verdict::Allow
    }
}

fn basename(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

fn split_assignments(words: &[String]) -> (Vec<(String, String)>, Vec<String>) {
    let mut assigns = Vec::new();
    let mut i = 0;
    while let Some(word) = words.get(i) {
        let wrapper = matches!(
            word.as_str(),
            "env" | "nice" | "time" | "command" | "exec" | "sudo" | "nohup" | "caffeinate"
        );
        match word.split_once('=') {
            Some((k, v))
                if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') =>
            {
                assigns.push((k.to_string(), v.to_string()));
            }
            _ if wrapper => {}
            _ if word.starts_with('-')
                && i > 0
                && words.get(i - 1).is_some_and(|w| w == "nice") => {}
            _ => break,
        }
        i += 1;
    }
    (
        assigns,
        words.get(i..).map(<[String]>::to_vec).unwrap_or_default(),
    )
}

pub fn segments(command: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let chars: Vec<char> = command.chars().collect();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        match quote {
            Some(q) if c == q => {
                quote = None;
                current.push(c);
            }
            Some(_) => current.push(c),
            None => match c {
                '\'' | '"' => {
                    quote = Some(c);
                    current.push(c);
                }
                ';' | '\n' | '|' | '&' | '(' | ')' | '{' | '}' => {
                    if !current.trim().is_empty() {
                        out.push(current.trim().to_string());
                    }
                    current.clear();
                }
                _ => current.push(c),
            },
        }
        i += 1;
    }
    if !current.trim().is_empty() {
        out.push(current.trim().to_string());
    }
    out
}

pub fn words(segment: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in segment.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => current.push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started || !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            None => current.push(c),
        }
    }
    if started || !current.is_empty() {
        out.push(current);
    }
    out
}
