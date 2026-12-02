---
name: plugin-beta-ci
description: Plugin beta builds/tests run in Actions on arnav-hiwarkar/craft-extensions-plugin-beta; Mac allows only cheap scoped checks; CI dispatch needs explicit approval
metadata:
  node_type: memory
  type: project
  originSessionId: e1ff60be-d392-4350-8c1f-a3227f97c217
  modified: 2026-11-17T10:08:13.573Z
---

All full compiling and testing for the Craft plugin beta runs in `.github/workflows/plugin-beta.yml` in arnav-hiwarkar/craft-extensions-plugin-beta (push to plugin-beta, or `gh workflow run -R arnav-hiwarkar/craft-extensions-plugin-beta`). It checks out the app repos (arnav-hiwarkar/*-plugin-beta, branch plugin-beta) beside it. The six arnav-hiwarkar repos were deliberately made public (secret-scanned) so Actions incl. macOS are free; the user still calls them "private remotes".

**Why:** builds exhausted the Linux host; on 2026-11-13 the user forbade Mac builds. The 2026-11-17 handoff relaxed this to genuinely cheap scoped checks with one build owner (e.g. `nice cargo test -p craft-ext-store`/`craft-ext-host` against craft-extensions' warm `target/`); app crates (EffectCraft/PhotoCraft/FigCraft) have no warm cache and are not cheap.

**How to apply:** every commit carries `[skip ci]`; CI dispatch, CI edits, release builds need the user's explicit approval for that phase. Push app repos before any approved run; fix from `gh run view --log-failed`. See [[never-touch-storytold]].

**Superseded for the platform build (2026-11-20):** the owner said "keep all ci and builds on github ci" for the approved plugin platform build. Platform slices open PRs into the `platform` branch of each arnav-hiwarkar/*-plugin-beta fork, and CI runs on every PR, with no `[skip ci]` and no per-run approval. Upstream workflows that reach external services (SonarCloud) stay disabled on the forks. Mac rule unchanged: scoped `cargo check/test -p` only. See [[platform-build-program]].

**Superseded again (2026-11-21):** the owner said not to run CI on PRs. All fork workflows are disabled. PRs are verified by scoped local `cargo check`/`test` plus agent reviews. One Linux-only CI run on `platform` happens at the end of each phase, followed by a review and improvement pass. See [[platform-build-program]].

**Superseded again (2026-11-24):** the owner said "ensure that none of the big tests and gates and ci run on my mac, they should run on my github forks on the github ci, and ensure that you properly monitor them and do things fast and quickly". For pluginkit: the EffectCraft fork's `Plugin kit` workflow runs on every push to branch `pluginkit` (parallel jobs checks, tests, ui, plugins, kit; the kit job tests craft-libs at the pinned rev). The Mac runs only fmt, clippy on touched crates and filtered tests for the change; no full suites, e2e, wasm or gate scripts. Monitor each run (PR 3 watch, or read the run) and fix failures quickly. Rules in `pluginkit/AGENT-RULES.md`, "Tests and CI".
