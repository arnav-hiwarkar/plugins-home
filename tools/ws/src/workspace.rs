use std::path::{Component, Path, PathBuf};

pub const MARKER: &str = ".claude/ws.env";
pub const WORKTREES: &str = "wt";

pub fn find_root() -> Option<PathBuf> {
    for var in ["WS_ROOT", "CLAUDE_PROJECT_DIR"] {
        if let Some(dir) = std::env::var_os(var) {
            if let Some(root) = walk_up(Path::new(&dir)) {
                return Some(root);
            }
        }
    }
    if let Some(root) = std::env::current_dir().ok().and_then(|cwd| walk_up(&cwd)) {
        return Some(root);
    }
    std::env::current_exe().ok().and_then(|exe| walk_up(&exe))
}

pub fn walk_up(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|dir| dir.join(MARKER).is_file())
        .map(|dir| dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()))
}

pub fn normalize(base: &Path, path: &str) -> PathBuf {
    let expanded = expand_home(path);
    let joined = if expanded.is_absolute() {
        expanded
    } else {
        base.join(expanded)
    };
    let mut out = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn expand_home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ if path == "~" => {
            std::env::var_os("HOME").map_or_else(|| PathBuf::from(path), PathBuf::from)
        }
        _ => PathBuf::from(path),
    }
}

pub fn owner_dir(root: &Path, dir: &Path) -> PathBuf {
    let Ok(rel) = dir.strip_prefix(root) else {
        return dir.to_path_buf();
    };
    let mut parts = rel.components().filter_map(|c| match c {
        Component::Normal(s) => s.to_str(),
        _ => None,
    });
    match (parts.next(), parts.next()) {
        (Some(WORKTREES), Some(task)) => root.join(WORKTREES).join(task),
        (Some(WORKTREES), None) | (None, _) => root.to_path_buf(),
        (Some(repo), _) => root.join(repo),
    }
}
