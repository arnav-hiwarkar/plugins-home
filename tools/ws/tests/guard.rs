use std::path::PathBuf;
use ws::guard::{bash, file_write, segments, words, Ctx, Verdict};

fn ctx() -> Ctx {
    Ctx {
        root: PathBuf::from("/w"),
        cwd: PathBuf::from("/w"),
        macos: true,
    }
}

fn in_dir(dir: &str) -> Ctx {
    Ctx {
        cwd: PathBuf::from(dir),
        ..ctx()
    }
}

fn denied(cmd: &str) -> bool {
    matches!(bash(cmd, &ctx()), Verdict::Deny(_))
}

fn allowed(cmd: &str) -> bool {
    bash(cmd, &ctx()) == Verdict::Allow
}

#[test]
fn ordinary_work_is_allowed() {
    for cmd in [
        "git -C effectcraft status --short",
        "git push origin wip/foo",
        "git push github wip/foo",
        "git -C wt/effectcraft-x push -u origin wip/x",
        "cargo check -p craft-plugin --all-targets",
        "cargo nextest run -p craft-plugin-host lifecycle",
        "gh run list --repo arnav-hiwarkar/plugins-effectcraft --branch plugins",
        "gh run view 123 -R arnav-hiwarkar/plugins-craft-extensions --log-failed",
        "gh api repos/arnav-hiwarkar/plugins-home/commits",
        "rm -rf wt/effectcraft-x/target",
        "git worktree list",
        "git log --oneline -5 2>&1 | head",
        "grep -n release.yml .github/workflows/run-gate.yml",
    ] {
        assert!(allowed(cmd), "{cmd}");
    }
}

#[test]
fn force_push_in_any_spelling_is_denied() {
    for cmd in [
        "git push --force origin plugins",
        "git push -f origin plugins",
        "git push -uf origin wip/x",
        "git push --force-with-lease origin wip/x",
        "git push --force-with-lease=wip/x origin wip/x",
        "git push origin +wip/x",
        "git push --mirror github",
        "cd effectcraft && git push -f github plugins",
    ] {
        assert!(denied(cmd), "{cmd}");
    }
}

#[test]
fn storytold_and_upstream_are_read_only() {
    for cmd in [
        "git push upstream plugins",
        "git push https://github.com/storytold/effectcraft.git wip/x",
        "gh pr create --repo storytold/effectcraft",
        "gh issue comment 5 -R storytold/craft-libs --body hi",
        "git remote set-url --push upstream https://github.com/storytold/effectcraft.git",
    ] {
        assert!(denied(cmd), "{cmd}");
    }
    assert!(allowed(
        "git remote set-url --push upstream DISABLED-storytold-is-read-only"
    ));
    assert!(allowed("git fetch upstream"));
}

#[test]
fn branch_deletion_needs_the_owner() {
    for cmd in [
        "git branch -D wip/reg6-keep",
        "git branch -d run/U5",
        "git branch --delete run/U5",
        "git push origin --delete run/U5",
        "git push origin :run/U5",
        "git push -d origin run/U5",
    ] {
        assert!(denied(cmd), "{cmd}");
    }
    assert!(allowed("git branch --show-current"));
    assert!(allowed("git branch -r --contains HEAD"));
}

#[test]
fn gh_needs_an_explicit_repo() {
    assert!(denied("gh run list --branch plugins"));
    assert!(denied("gh pr list"));
    assert!(denied("gh secret list -R arnav-hiwarkar/plugins-home"));
    assert!(allowed("gh auth status"));
    assert!(allowed(
        "gh repo view arnav-hiwarkar/plugins-home --json visibility"
    ));
}

#[test]
fn secrets_are_never_touched() {
    for cmd in [
        "cat ~/.config/craft/catalogue.key",
        "scp archbox:.config/craft/catalogue.key .",
        "gh auth token",
        "security find-generic-password -s github",
        "cat ~/.ssh/id_ed25519_forgejo",
    ] {
        assert!(denied(cmd), "{cmd}");
    }
}

#[test]
fn catalogue_publication_is_the_owners() {
    assert!(denied(
        "cargo run -p craft-ext -- store index build craft-plugins"
    ));
    assert!(denied("craft-ext catalogue resign --serial 4"));
    assert!(allowed(
        "craft-ext catalogue verify --url https://example.invalid/index.json"
    ));
}

#[test]
fn signing_workflows_are_not_edited() {
    assert!(denied("sed -i 's/a/b/' .github/workflows/nightly-sign.yml"));
    assert!(denied("echo x >> .github/workflows/release.yml"));
    assert!(allowed("cat .github/workflows/release.yml"));
    let c = ctx();
    assert!(matches!(
        file_write(
            "/w/effectcraft/.github/workflows/nightly-sign.yml",
            true,
            &c
        ),
        Verdict::Deny(_)
    ));
    assert!(matches!(
        file_write("/w/effectcraft/.github/workflows/run-gate.yml", true, &c),
        Verdict::Allow
    ));
}

#[test]
fn polling_loops_are_denied() {
    assert!(denied("while pgrep -f cargo; do sleep 5; done"));
    assert!(denied("until [ -f done ]; do sleep 10; done"));
}

#[test]
fn whole_workspace_tests_are_ci_only_on_the_mac() {
    assert!(denied("cargo nextest run --workspace"));
    assert!(denied("cargo test --workspace --locked"));
    assert!(allowed("cargo check --workspace"));
    let linux = Ctx {
        macos: false,
        ..ctx()
    };
    assert_eq!(
        bash("cargo nextest run --workspace", &linux),
        Verdict::Allow
    );
}

#[test]
fn worktrees_live_under_wt() {
    assert!(allowed(
        "git -C effectcraft worktree add -b wip/x ../wt/effectcraft-x origin/plugins"
    ));
    assert!(allowed(
        "git -C /w/craft-extensions worktree add /w/wt/craft-extensions-y wip/y"
    ));
    assert!(denied(
        "git -C effectcraft worktree add -b wip/x ../effectcraft-x origin/plugins"
    ));
    assert!(denied(
        "git -C /w/craft-extensions worktree add /tmp/y wip/y"
    ));
    assert!(denied(
        "git -C effectcraft worktree add wt/x origin/plugins"
    ));
}

#[test]
fn one_target_dir_per_worktree() {
    let lane = in_dir("/w/wt/effectcraft-a");
    assert_eq!(
        bash("CARGO_TARGET_DIR=target cargo check -p x", &lane),
        Verdict::Allow
    );
    assert_eq!(
        bash(
            "CARGO_TARGET_DIR=/w/wt/effectcraft-a/target-mac cargo check",
            &lane
        ),
        Verdict::Allow
    );
    assert!(matches!(
        bash(
            "CARGO_TARGET_DIR=/w/wt/effectcraft-b/target cargo check -p x",
            &lane
        ),
        Verdict::Deny(_)
    ));
    assert!(matches!(
        bash("export CARGO_TARGET_DIR=/w/wt/shared-target", &lane),
        Verdict::Deny(_)
    ));
    assert!(matches!(
        bash(
            "cd /w/wt/effectcraft-b && CARGO_TARGET_DIR=/w/wt/effectcraft-a/target cargo check",
            &ctx()
        ),
        Verdict::Deny(_)
    ));
}

#[test]
fn memory_lessons_and_decisions_are_not_deleted() {
    assert!(denied("rm .claude/memory/old.md"));
    assert!(denied("rm -f LESSONS.md"));
    assert!(denied(
        "git -C . rm -r docs/decisions && rm -rf docs/decisions"
    ));
}

#[test]
fn windowed_apps_need_confirmation() {
    assert!(matches!(
        bash("osascript -e 'quit app \"EffectCraft\"'", &ctx()),
        Verdict::Ask(_)
    ));
    assert!(matches!(
        bash("open -a EffectCraft", &ctx()),
        Verdict::Ask(_)
    ));
    assert!(allowed("open docs/goals.md"));
}

#[test]
fn new_scripts_are_refused_but_existing_ones_can_be_edited() {
    let c = ctx();
    assert!(matches!(
        file_write("/w/effectcraft/tools/land.sh", false, &c),
        Verdict::Deny(_)
    ));
    assert!(matches!(
        file_write("/w/tools/check.py", false, &c),
        Verdict::Deny(_)
    ));
    assert_eq!(
        file_write("/w/effectcraft/plugins/e2e.sh", true, &c),
        Verdict::Allow
    );
    assert_eq!(
        file_write("/w/tools/ws/src/guard.rs", false, &c),
        Verdict::Allow
    );
    assert!(matches!(
        file_write("docs/repos.md", true, &c),
        Verdict::Deny(_)
    ));
}

#[test]
fn quoted_text_stays_one_word_and_separators_split_commands() {
    assert_eq!(
        words("git commit -m 'a b; c'"),
        vec!["git", "commit", "-m", "a b; c"]
    );
    assert_eq!(segments("a && b; c | d"), vec!["a", "b", "c", "d"]);
    assert!(allowed(
        "git commit -m 'never force-push: git push --force is banned'"
    ));
}
