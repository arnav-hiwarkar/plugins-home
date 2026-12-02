---
name: sync-upstream
description: Bring storytold upstream into a plugins-* repo the safe way - fast-forward main from upstream, push to both remotes, then merge main into plugins in a task worktree and land it. Weekly per repo (WORKFLOWS section 4).
argument-hint: <repo>
disable-model-invocation: true
---

Repo: $ARGUMENTS. Upstream is read-only: fetch only.

1. `git -C <repo> fetch upstream && git -C <repo> fetch origin`. Check `main` is an ancestor of `upstream/main`; if
   `main` has commits upstream lacks, stop and report (main is never committed to).
2. Fast-forward: `git -C <repo> push origin upstream/main:main` and the same to `github`. Never force.
3. Watch list before merging: upstream changes to files the adapter's patches touch (command table, document
   struct, panel and tool enums), and any upstream plugin host that collides with our crate names (storytold
   EffectCraft #4225, #3138; craft-libs `craft-plugin-host`). Note them in the report.
4. `ws task new <repo> upstream-<date>`, then `git merge --no-ff origin/main`. Our plugin code wins in plugin
   areas; upstream wins elsewhere. A collision is renamed or purged in the merge commit and recorded in STATUS.md.
5. Gate the crates the merge touched, plus the adapter conformance suite in an app repo; then `/land`.
