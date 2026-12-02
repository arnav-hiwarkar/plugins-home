use crate::cmd::{dirty_count, free_gib, git, on_path};
use crate::repos::{discover, facts, task_worktrees, UpstreamPush};
use crate::sync::{MEMORY_DIR, SETTINGS_LOCAL};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const CATALOGUE: &str = "craft-plugins/dist/index.json";
pub const RESIGN_MARGIN_DAYS: i64 = 7;
pub const MEMORY_WARN_LINES: usize = 150;
pub const MIN_FREE_GIB: u64 = 60;

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

pub struct Catalogue {
    pub serial: i64,
    pub expires: i64,
}

pub fn catalogue(root: &Path) -> Option<Catalogue> {
    let text = std::fs::read_to_string(root.join(CATALOGUE)).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    Some(Catalogue {
        serial: value.get("serial")?.as_i64()?,
        expires: value.get("expires")?.as_i64()?,
    })
}

pub fn catalogue_line(root: &Path, now: i64) -> Option<String> {
    let c = catalogue(root)?;
    let days = (c.expires - now).div_euclid(86_400);
    let resign_by = days - RESIGN_MARGIN_DAYS;
    Some(if days < 0 {
        format!("CATALOGUE EXPIRED (serial {}): browsing and installs fail in every app. Owner re-signs on archbox (docs/runbooks/catalogue-resign.md).", c.serial)
    } else if resign_by <= 0 {
        format!("CATALOGUE: serial {} expires in {days} days. Re-sign is overdue; owner runs docs/runbooks/catalogue-resign.md on archbox.", c.serial)
    } else if resign_by <= 14 {
        format!("Catalogue: serial {} expires in {days} days; owner re-signs within {resign_by} days (docs/runbooks/catalogue-resign.md).", c.serial)
    } else {
        format!("Catalogue: serial {} expires in {days} days.", c.serial)
    })
}

pub fn memory_lines(root: &Path) -> usize {
    std::fs::read_to_string(root.join(MEMORY_DIR).join("MEMORY.md"))
        .map_or(0, |t| t.lines().count())
}

pub fn pending_imports(root: &Path) -> usize {
    fn walk(dir: &Path) -> usize {
        std::fs::read_dir(dir).map_or(0, |entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .map(|p| {
                    if p.is_dir() && p.file_name().is_some_and(|n| n == "folded") {
                        0
                    } else if p.is_dir() {
                        walk(&p)
                    } else {
                        usize::from(
                            p.extension().is_some_and(|e| e == "md")
                                && p.file_name().is_some_and(|n| n != "README.md"),
                        )
                    }
                })
                .sum()
        })
    }
    walk(&root.join("docs/imported-memory"))
}

pub fn lines(root: &Path) -> Vec<String> {
    let repos = discover(root);
    let mut out = Vec::new();
    out.push(format!("Workspace {}", root.display()));
    for repo in &repos {
        let f = facts(repo);
        let track = git(
            &repo.path,
            &["rev-list", "--left-right", "--count", "@{upstream}...HEAD"],
        )
        .and_then(|s| {
            let mut it = s.split_whitespace();
            Some((it.next()?.to_string(), it.next()?.to_string()))
        })
        .map_or(" no upstream".to_string(), |(behind, ahead)| {
            if behind == "0" && ahead == "0" {
                String::new()
            } else {
                format!(" ahead {ahead} behind {behind}")
            }
        });
        let dirty = dirty_count(&repo.path);
        let dirty = if dirty == 0 {
            String::new()
        } else {
            format!(" dirty {dirty}")
        };
        out.push(format!(
            "  {:<18} {}{}{}",
            repo.name, f.branch, track, dirty
        ));
    }
    let worktrees = task_worktrees(root, &repos);
    out.push(format!("Task worktrees: {}", worktrees.len()));
    for w in &worktrees {
        let rel = w.path.strip_prefix(root).unwrap_or(&w.path);
        out.push(format!(
            "  {:<40} {:<14} {} dirty {}",
            rel.display(),
            w.repo,
            w.branch,
            dirty_count(&w.path)
        ));
    }
    let mem = memory_lines(root);
    out.push(format!(
        "Memory index: {mem} lines{}",
        if mem >= MEMORY_WARN_LINES {
            " (near the 200-line load limit: run /curate-memory)"
        } else {
            ""
        }
    ));
    let pending = pending_imports(root);
    if pending > 0 {
        out.push(format!(
            "Imported memory awaiting /curate-memory: {pending} files in docs/imported-memory/"
        ));
    }
    if let Some(line) = catalogue_line(root, now_secs()) {
        out.push(line);
    }
    if let Some(free) = free_gib(root) {
        out.push(format!(
            "Free disk: {free} GiB{}",
            if free < MIN_FREE_GIB {
                " (below 60 GiB: delete landed worktrees' target dirs)"
            } else {
                ""
            }
        ));
    }
    out
}

pub fn doctor(root: &Path) -> Vec<(bool, String)> {
    let mut checks = Vec::new();
    for tool in [
        "git",
        "gh",
        "cargo",
        "cargo-nextest",
        "rustfmt",
        "sccache",
        "claude",
    ] {
        checks.push((on_path(tool), format!("{tool} on PATH")));
    }
    checks.push((
        root.join(".claude/bin/ws").is_file(),
        ".claude/bin/ws built (cargo install --path tools/ws --root .claude)".to_string(),
    ));
    let local = std::fs::read_to_string(root.join(SETTINGS_LOCAL)).unwrap_or_default();
    checks.push((
        local.contains("autoMemoryDirectory"),
        format!("{SETTINGS_LOCAL} sets autoMemoryDirectory (ws sync)"),
    ));
    for repo in discover(root) {
        let f = facts(&repo);
        match f.upstream_push {
            UpstreamPush::Live(url) => checks.push((
                false,
                format!(
                    "{}: upstream push URL is live ({url}); run ws sync",
                    repo.name
                ),
            )),
            UpstreamPush::Missing if repo.name != "craft-plugins" => checks.push((
                false,
                format!("{}: no upstream remote (read-only storytold)", repo.name),
            )),
            _ => {}
        }
        if f.origin.is_none() || f.github.is_none() {
            checks.push((
                false,
                format!(
                    "{}: needs both origin (Forgejo) and github remotes",
                    repo.name
                ),
            ));
        }
    }
    if let Some(free) = free_gib(root) {
        checks.push((
            free >= MIN_FREE_GIB,
            format!("free disk {free} GiB >= {MIN_FREE_GIB}"),
        ));
    }
    checks
}
