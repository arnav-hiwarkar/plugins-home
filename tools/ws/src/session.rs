use crate::cmd::dirty_count;
use crate::repos::{discover, facts, task_worktrees};
use crate::status::{catalogue_line, memory_lines, now_secs, pending_imports, MEMORY_WARN_LINES};
use crate::sync;
use std::path::{Path, PathBuf};

pub fn stamp_path(session: &str) -> PathBuf {
    let safe: String = session
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    std::env::temp_dir().join(format!("ws-session-{safe}"))
}

pub fn mark_start(session: &str) {
    let path = stamp_path(session);
    if !path.exists() {
        let _ = std::fs::write(path, now_secs().to_string());
    }
}

pub fn started_at(session: &str) -> Option<i64> {
    std::fs::read_to_string(stamp_path(session))
        .ok()?
        .trim()
        .parse()
        .ok()
}

const DEFAULT_BRANCHES: &[&str] = &["main", "plugins"];

pub fn brief(root: &Path) -> String {
    let _ = sync::quick(root);
    let repos = discover(root);
    let mut out = vec![
        "artCraft/plugins workspace. Start from STATUS.md (state) and RULES.md (rules); docs/goals.md has the current milestone. Work in task worktrees (`ws task new <repo> <slug>`), never in the default checkouts.".to_string(),
    ];
    let mut odd = Vec::new();
    for repo in &repos {
        let f = facts(repo);
        let dirty = dirty_count(&repo.path);
        if !DEFAULT_BRANCHES.contains(&f.branch.as_str()) || dirty > 0 {
            odd.push(format!(
                "{} on {} ({dirty} uncommitted)",
                repo.name, f.branch
            ));
        }
    }
    if !odd.is_empty() {
        out.push(format!(
            "Default checkouts off their branch or dirty: {}.",
            odd.join("; ")
        ));
    }
    let worktrees = task_worktrees(root, &repos);
    if !worktrees.is_empty() {
        let shown: Vec<String> = worktrees
            .iter()
            .take(12)
            .map(|w| {
                let rel = w.path.strip_prefix(root).unwrap_or(&w.path);
                format!("{} [{}]", rel.display(), w.branch)
            })
            .collect();
        out.push(format!(
            "Open task worktrees ({}): {}{}.",
            worktrees.len(),
            shown.join(", "),
            if worktrees.len() > 12 { ", ..." } else { "" }
        ));
    }
    if let Some(line) = catalogue_line(root, now_secs()) {
        out.push(line);
    }
    let mem = memory_lines(root);
    if mem >= MEMORY_WARN_LINES {
        out.push(format!(
            "Memory index is {mem} lines; run /curate-memory before it passes 200."
        ));
    }
    let pending = pending_imports(root);
    if pending > 0 {
        out.push(format!(
            "{pending} imported memory files in docs/imported-memory/ await /curate-memory."
        ));
    }
    out.push("Before work in an area, check LESSONS.md for it. After a CI failure, a revert, a reviewer catch or an owner correction, run /retro.".to_string());
    out.join("\n")
}
