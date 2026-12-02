use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use ws::{check, envfile, repos, sync, task};

fn temp_root(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("ws-test-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(dir.join(".claude")).ok();
    std::fs::create_dir_all(dir.join("docs")).ok();
    std::fs::write(dir.join(".claude/ws.env"), "CARGO_BUILD_JOBS=3\n").ok();
    dir.canonicalize().unwrap_or(dir)
}

fn sh_git(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn repo_with_origin(root: &Path, name: &str) -> PathBuf {
    let origin = root.join(format!(".origin-{name}.git"));
    assert!(sh_git(
        root,
        &[
            "init",
            "--quiet",
            "--bare",
            "-b",
            "plugins",
            origin.to_str().unwrap_or("")
        ]
    ));
    let repo = root.join(name);
    std::fs::create_dir_all(repo.join("crates/a/src")).ok();
    std::fs::write(
        repo.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/a\"]\n",
    )
    .ok();
    std::fs::write(
        repo.join("crates/a/Cargo.toml"),
        "[package]\nname = \"alpha\"\nedition = \"2021\"\n",
    )
    .ok();
    std::fs::write(repo.join("crates/a/src/lib.rs"), "pub fn a() {}\n").ok();
    assert!(sh_git(&repo, &["init", "--quiet", "-b", "plugins"]));
    assert!(sh_git(&repo, &["add", "."]));
    assert!(sh_git(&repo, &["commit", "--quiet", "-m", "start"]));
    assert!(sh_git(
        &repo,
        &["remote", "add", "origin", origin.to_str().unwrap_or("")]
    ));
    assert!(sh_git(
        &repo,
        &[
            "remote",
            "add",
            "upstream",
            "https://github.com/storytold/x.git"
        ]
    ));
    assert!(sh_git(&repo, &["push", "--quiet", "origin", "plugins"]));
    repo
}

#[test]
fn env_files_merge_with_local_overrides() {
    let root = temp_root("env");
    std::fs::write(
        root.join(".claude/ws.local.env"),
        "CARGO_BUILD_JOBS=6\nexport WS_CHECK='0'\n# note\n",
    )
    .ok();
    let env = envfile::load(&root);
    assert!(env.contains(&("CARGO_BUILD_JOBS".to_string(), "6".to_string())));
    assert!(env.contains(&("WS_CHECK".to_string(), "0".to_string())));
    assert_eq!(
        env.iter().filter(|(k, _)| k == "CARGO_BUILD_JOBS").count(),
        1
    );
}

#[test]
fn sync_maps_repos_and_disables_upstream_push() {
    let root = temp_root("sync");
    repo_with_origin(&root, "kit");
    let report = sync::full(&root);
    assert!(
        report.is_ok_and(|r| r.map_changed && r.notes.iter().any(|n| n.contains("now disabled")))
    );
    let map = std::fs::read_to_string(root.join(sync::MAP)).unwrap_or_default();
    assert!(map.contains("| `kit` | `plugins` | cargo workspace"));
    assert!(map.contains("(push off)"));
    assert!(matches!(sync::quick(&root), Ok(false)));
    let local = std::fs::read_to_string(root.join(sync::SETTINGS_LOCAL)).unwrap_or_default();
    assert!(local.contains("autoMemoryDirectory") && local.contains("CARGO_BUILD_JOBS"));
}

#[test]
fn task_worktrees_are_made_under_wt_and_kept_until_pushed() {
    let root = temp_root("task");
    repo_with_origin(&root, "kit");
    assert!(task::new(&root, "kit", "bad/slug", None).is_err());
    let path = task::new(&root, "kit", "u1", None).unwrap_or_default();
    assert_eq!(path, root.join("wt/kit-u1"));
    let found = repos::task_worktrees(&root, &repos::discover(&root));
    assert!(found.iter().any(|w| w.branch == "wip/u1"));
    std::fs::write(
        path.join("crates/a/src/lib.rs"),
        "pub fn a() {}\npub fn b() {}\n",
    )
    .ok();
    let changed = check::changed_crates(&root, 0);
    assert_eq!(changed.get(&path), Some(&vec!["alpha".to_string()]));
    assert!(task::done(&root, "kit", "u1", false).is_err());
    assert!(sh_git(&path, &["commit", "--quiet", "-am", "b"]));
    assert!(task::done(&root, "kit", "u1", false).is_err());
    assert!(sh_git(&path, &["push", "--quiet", "origin", "wip/u1"]));
    assert!(sh_git(&path, &["fetch", "--quiet", "origin"]));
    assert!(task::done(&root, "kit", "u1", false).is_ok());
    assert!(!path.exists());
}

#[test]
fn a_file_maps_to_its_package_and_workspace() {
    let root = temp_root("crate");
    let repo = repo_with_origin(&root, "app");
    let krate = check::crate_of(&repo.join("crates/a/src/lib.rs"));
    assert_eq!(
        krate,
        Some(check::Crate {
            name: "alpha".to_string(),
            workspace: repo.clone()
        })
    );
}
