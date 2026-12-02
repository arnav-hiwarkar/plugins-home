# Rules

These hold for every person and agent working on the Craft plugin system. A rule changes only when the owner says
so; the change goes here with its date.

## What we are building

1. **One plugin system: ours.** The Craft plugin kit (repo `plugins-craft-extensions`, branch `plugins`) is the
   only plugin system. Every other plugin implementation in every Craft app is purged and replaced by it: upstream
   EffectCraft's own wasm effect loader and Plug-in Library, its script/ScriptUI plugin paths where they act as a
   plugin system, the plugin code in PhotoCraft, FilmCraft, VectorCraft, AniCraft, SoundCraft and the rest, and
   every earlier system of ours (platform beta, craft-libs pluginkit). No compatibility layer, no migration of old
   plugins, no "keep both". EffectCraft first, then the other apps.
2. **Better than what it replaces.** Faster, more capable, simpler. A replacement that loses a capability the old
   system had is not done until it has it.
3. **Shared first.** Everything not specific to one app lives in the kit (SDK, runtime, GPU, helper, lifecycle,
   forwarding, UI painter, store, manager, `craft-ext`). An app holds only wiring: its effect registry, commands,
   dock, theme and data access. A second app's adapter should be about 2,000 lines.
4. **The newest work wins.** The `plugins` branches carry the most recent and highest work. Anything older (the
   `archive/` branches and the OLD repos) is history to read, never a base to build on.

## Repositories and branches

5. Only GitHub `arnav-hiwarkar/*` and Forgejo `ash/*`. Never push, open PRs or issues, or comment on `storytold/*`.
   Upstream is read-only (push URL disabled in every clone). Always pass `--repo` to `gh`.
6. In every `plugins-*` repo: `main` = upstream's main, updated only by fast-forward from upstream, never committed
   to; `plugins` = our integrated work; `wip/<name>` = unfinished work; `archive/<name>` = old branches, frozen.
7. Work happens on a branch from `plugins` in its own worktree under `~/Projects/artCraft/plugins/wt/`. One writer per
   branch. Nothing lands on `plugins` unless the merged tree compiles and its targeted tests pass.
8. Bring upstream in by merging `main` into `plugins` on purpose, not by rebasing. Our plugin code wins conflicts
   in plugin areas; upstream wins elsewhere.
9. Never force-push `plugins` or `main`. Never delete branches without the owner.
10. The OLD repos (descriptions start with "OLD (superseded") are not worked on, pushed to or used as dependencies.

## Code

11. Rust only. No Python, shell, JavaScript or other scripts in any repo: tools, checks, CI glue and helpers are
    Rust commands in `craft-ext` or an `xtask`. A script you touch gets ported, not extended.
12. Simplest design that works. Delete before adding. No speculative options or layers.
13. Model the data first: name the type or state machine a change turns on; make wrong states unrepresentable;
    validate at the boundary only.
14. No comments except `// SAFETY:` and doc comments on public SDK items. Fix lints, never silence them. Non-test
    code does not panic. `unsafe` only where needed, each block with `// SAFETY:`.
15. Our own words for every feature name; no other company's product or feature names in the product (clean room:
    never read GPL code or another product's SDK or install).
16. Plugins have no network access until the owner decides otherwise.
17. Tests check behaviour through the public surface with relations, not timings or sleeps. A bug fix adds a test
    that fails without it. Never weaken, ignore or delete a test to pass.

## Checks and machines

18. Lean checks while working: `cargo check -p <crate> --all-targets`, `cargo clippy -p <crate> --all-targets -- -D
    warnings`, `cargo nextest run -p <crate> <filter>`, `cargo fmt --all --check`. No whole-workspace test runs on
    the Mac; full suites only on CI, and only targeted jobs (never a full EffectCraft CI run).
19. On the Mac, at most 3 builds at once, `-j 3`, 3 test threads, 4 worker threads per build. A command that runs
    over 15 minutes is wrong: stop it. No `while pgrep` or sleep loops.
20. Never launch the windowed app, osascript or screencapture unless the task says so; close what you open.
21. Before calling anything done, prove it on the real artifact: the app running the plugin, not only "it compiles".

## Agents and process

22. Few agents. Two or three at a time, each with one worktree, one clear goal, and a written brief. Designs and
    reviews on the strongest model; routine edits on a medium model.
23. Do not split one feature into a kit branch and a later app branch that wait on each other; carry a feature
    through the kit and EffectCraft together so it is usable when it lands.
24. EffectCraft must stay in step with the kit: pinned by exact `rev`, checked by `craft-ext pin --check`. No kit
    feature is "done" until EffectCraft uses it.
25. Commits: small, one verifiable step each, plain-words message, `[skip ci]` while iterating, a truthful
    `Co-Authored-By` line.
26. Secrets: never read, print, copy or move signing keys or tokens. The catalogue key lives only on archbox
    (`~/.config/craft/catalogue.key`); only the owner's key signs the catalogue.
27. Status lives in files, not in chat: `STATUS.md` here is updated when a branch lands or a decision is made.

## 2026-11-29, run-1129 only

These owner changes hold for run-1129 and end with it. Everything above still holds where these are silent.

- **End of run (owner, ~19:30 on 2026-11-29).** The run ends at 39/39 plus one green final batch on `plugins`.
  - **Finish:** the 39 units, the review fixes, the units already pushed (QW-SCHEMAPRESET, QW-CONFKIT, the S-ECADAPT-REG steps) and U-CI.
  - **Stopped:** no new units, no new coders. The planner stops at the current list.
  - **Next run's queue:** RP4-HISTORY, N-ARND, P1-ENTRIES, DOC-TEXT and P1-RIG.
  - **After the final batch:** the handoff, covering what a plugin author can do today, the proofs owed, and what store publishing still needs.
- **ORCH-SYSTEM (owner, ~18:10 on 2026-11-29).** [docs/run-1129/ORCH-SYSTEM.md](docs/run-1129/ORCH-SYSTEM.md) and [CI-GATE-PLAN.md](docs/run-1129/CI-GATE-PLAN.md) govern the rest of the run, and win where the lines below disagree.
  - **Lifted:** "Not this run: CI", "review passes" and "no standing planners".
  - **Commits:** code commits no longer carry `[skip ci]`; board and doc commits in the home repo still do.
  - **Team caps:** at most 14 agent processes on the Mac, 8 coders and 3 cargo builds through cslot. Keep 40 GB of disk and 6 GB of RAM free.
  - **Machines:** archbox runs at most one verifier, off the critical path.

- **RULES 22.** Up to 3 coders on the Mac and 3 on archbox at once (owner, later on 2026-11-29). Design and
  management agents (one-page designs, the orchestrator) are counted apart from coders. No standing planners.
- **RULES 22, revised (owner, ~12:00 on 2026-11-29).** archbox is slow: at most one coder there (the Spine, to finish
  S-ECADAPT and I1e). The Mac takes more than 3 coders (5 now). The Mac build cap in RULES 19 is unchanged (3 builds,
  `-j 3`), so extra coders write code while they wait for a build slot. Free disk as work moves on: delete a lane's
  target dir and its worktree once its head is pushed and landed or parked, and remove cargo git checkouts that no
  pin uses. Delete a target dir only when its lane has reported done; "no open files" is not enough, because a
  lane between two builds has nothing open (a coder's target was lost mid-gate at 12:51).
- **Throughput (owner, ~13:30 on 2026-11-29).**
  - **Mac coders.** At most 4 coders on the Mac for its 3 build slots.
  - **Landing first.** The API 3 landing has the build slots to itself: `cslot` holds every other build while `wt/.slots/hold` exists. The file lists the paths allowed through.
  - **Gates.** Every gate runs with no fail-fast. sccache is on for all Mac builds, and gates of nearby heads share a target dir.
  - **One combined branch.** After API 3, the integrator keeps one combined branch, `run/integ` in the kit and in EffectCraft. It merges each pushed unit and gates the whole tree about every hour. A red batch is split in half to find the cause. New work branches from `run/integ`, and `plugins` moves only from a green `run/integ`.
  - **Machines.** S-ECADAPT, I1e and N-CATe run on the Mac. archbox takes plugin crates and verification.
  - **Unit size.** Units should be about an hour of coding. Big units are split into steps that each land.
  - **Reports.** Coders send one 2-line report per push, and nothing in between.
- **RULES 7, 21.** A unit lands when the merged tree passes these on every crate it touched:
  `cargo check -p <crate> --all-targets`, `cargo clippy -p <crate> --all-targets -- -D warnings`,
  `cargo fmt --all --check`, and `cargo nextest run -p <crate> <filter>` for the unit's named tests and the tests of
  the files it touched.
- **Not this run.** Whole-workspace builds or tests, release builds, CI, benches, launching the windowed app, review
  passes. In-app checks (RULES 21) go into STATUS as "proof owed".
- **No long debugging.** If a targeted test still fails after two real attempts, the unit goes to `wip/<unit>` with
  one line on the board, and the coder moves on.
- **Approved.** D-SUITE §4 decisions 1 (DOC-CORE, D1e never written), 2 (API 3 is one break) and 7 (kit free of
  craft-libs), as recommended. Every other §4 decision is out of scope for this run.
