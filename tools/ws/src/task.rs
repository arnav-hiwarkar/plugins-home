use crate::cmd::{dirty_count, git, git_run};
use crate::workspace::WORKTREES;
use std::path::{Path, PathBuf};

pub const BRANCH_PREFIX: &str = "wip/";

pub fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 48
        && slug
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        && !slug.starts_with(['-', '.'])
}

pub fn path_for(root: &Path, repo: &str, slug: &str) -> PathBuf {
    root.join(WORKTREES).join(format!("{repo}-{slug}"))
}

pub fn new(root: &Path, repo: &str, slug: &str, base: Option<&str>) -> Result<PathBuf, String> {
    if !valid_slug(slug) {
        return Err(format!(
            "slug {slug:?}: use letters, digits, - _ . (max 48)"
        ));
    }
    let repo_dir = root.join(repo);
    if !repo_dir.join(".git").exists() {
        return Err(format!("{repo} is not a repo in this workspace"));
    }
    let path = path_for(root, repo, slug);
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    git_run(&repo_dir, &["fetch", "--quiet", "origin"])?;
    let base = match base {
        Some(b) => b.to_string(),
        None if git(
            &repo_dir,
            &["rev-parse", "--verify", "--quiet", "origin/plugins"],
        )
        .is_some() =>
        {
            "origin/plugins".to_string()
        }
        None => "origin/main".to_string(),
    };
    let branch = format!("{BRANCH_PREFIX}{slug}");
    let path_str = path.to_string_lossy().to_string();
    let exists = git(
        &repo_dir,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ],
    )
    .is_some();
    if exists {
        git_run(&repo_dir, &["worktree", "add", &path_str, &branch])?;
    } else {
        git_run(
            &repo_dir,
            &[
                "worktree",
                "add",
                "--no-track",
                "-b",
                &branch,
                &path_str,
                &base,
            ],
        )?;
    }
    Ok(path)
}

pub struct Done {
    pub removed: PathBuf,
    pub branch: String,
}

pub fn done(root: &Path, repo: &str, slug: &str, force: bool) -> Result<Done, String> {
    let repo_dir = root.join(repo);
    let path = path_for(root, repo, slug);
    if !path.exists() {
        return Err(format!("{} does not exist", path.display()));
    }
    let branch = git(&path, &["branch", "--show-current"]).unwrap_or_default();
    if !force {
        let dirty = dirty_count(&path);
        if dirty > 0 {
            return Err(format!(
                "{dirty} uncommitted changes in {}; commit and push them, or pass --force",
                path.display()
            ));
        }
        let on_remote = git(&path, &["branch", "-r", "--contains", "HEAD"])
            .is_some_and(|s| !s.trim().is_empty());
        if !on_remote {
            return Err(format!(
                "HEAD of {branch} is on no remote; push it first (or pass --force)"
            ));
        }
    }
    let path_str = path.to_string_lossy().to_string();
    let mut args = vec!["worktree", "remove"];
    if force {
        args.push("--force");
    }
    args.push(&path_str);
    git_run(&repo_dir, &args)?;
    Ok(Done {
        removed: path,
        branch,
    })
}
