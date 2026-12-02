# Lessons (what happened -> what prevents it)

Read the rows for your area before starting work. `/retro` adds rows; each row names the check that stops it
recurring, or says why there can be none. A lesson without a check was repeated in run-1129, so the check matters
more than the prose.

## Checks in force (2026-12-02)

| Lesson | Check | Where |
|---|---|---|
| One target dir per worktree | Guard denies `CARGO_TARGET_DIR` outside the current worktree; `ws task new` builds in place | `tools/ws/src/guard.rs`, `ws task` |
| Worktrees in one place | Guard denies `git worktree add` outside `wt/` | guard |
| No polling loops | Guard denies `while`/`until` loops with `pgrep` or `sleep` | guard |
| No whole-workspace tests on the Mac | Guard denies `cargo test/nextest --workspace` on macOS | guard |
| Rust only | Guard denies creating `.py`/`.sh`/other script files | guard |
| Never force-push, never delete branches, never storytold | Guard denies; deny rules in `.claude/settings.json`; upstream push URL disabled by `ws sync` | guard, settings |
| Never touch signing keys or signing workflows | Guard and deny rules | guard, settings |
| Never publish with `store index build` | Guard denies it and `catalogue resign`/`sign` (owner only) | guard |
| Merged trees must compile | `/land` gates the merged tree; `ws hook check` runs `cargo check` on changed crates before a stop | skills, hooks |
| Prove in the app | Owed: `cargo xtask proof <id>` and a board "proven in app M/T" header (retro P2, goals step 3) | not yet built |
| "Green" means a run at the exact SHA | Owed: landing receipts and `xtask landing check` (retro T5, P1) | not yet built |
| Build slots, disk floor, exit codes | Owed: `xtask slot`/`gate` in Rust (retro T6); `ws status`/`doctor` warn under 60 GB | partly built |
| Few agents | `/run-open` makes the team size an owner-approved, versioned number | skills |

## From run-1129 (2026-11-29/30; retrospective: https://claude.ai/artifact/Bsou4wLjg68nNzZZvWqaTi)
- A failed CI run was recorded as "green" on the board, and "green" meant four different things -> green is a
  successful required job at the exact SHA, with the run id; anything else shows as waived (retro P1, T5).
- 39/39 units "landed" but nothing was shown in the app and no phase exit was met -> the board counts in-app proofs
  separately, and a phase exit counts only app proofs (P2).
- One Claude account's weekly limit stopped every agent for 3 h 42 min -> coders on a second provider; landing
  state in a repo file any provider can resume from (P3).
- A deliberately held API 3 break parked 15 units on `wip/` for 3 h 13 min -> an incompatible kit change lands
  alone, first; at most 3 units may wait on one future landing (P6).
- Review came after 86 % of the code and approved ranges, not the landed tree -> reviewers start before the first
  coder; approvals name base and head; any change gets a delta review (P5).
- The opening spec changed twice in 15 minutes and seven direction changes followed; relayed advice entered the
  rules unchecked -> a versioned run spec (`/run-open`); only direct owner messages change it (P7, P13).
- 26 push monitors were re-armed every 30 minutes as polling -> events come from coder reports and CI conclusions;
  no monitor re-arms (P10).
- Waste CI ran for 16.7 h before it was disabled -> capture and restore the workflow map at run start and end (P11).
- A deletion lost 4 behaviours -> a deletion lists each entry point and behaviour with its replacement test first (P12).
- Run-only rules suspended RULES 21 and 22 with no reason given, and ten earlier lessons recurred -> a run spec names
  each suspended rule and why; every lesson gets a mechanical check (P8).
- The cryptomatte GPU pair failed every time but skipped silently before the apt fix -> GPU suites require a GPU
  (`EFFECTCRAFT_REQUIRE_GPU=1`) and fail instead of skipping (T2).
- An EXR test raced only under CPU contention (18 failures in 3,035 stressed runs, 0 in 2,090 unstressed) -> required
  jobs never retry; flakes get an expiring QUARANTINE.md row and a diagnose job (T4).

## From the 2026-11-28 run
- Twenty agents and about fifty small units produced activity, merge queues and conflicts, not a usable app ->
  two or three agents; carry each feature through kit and EffectCraft together (RULES 22-24).
- Kit features landed for hours while EffectCraft stayed on the morning's kit, so nothing was visible in the app
  -> no kit feature is done until EffectCraft uses it; pin checked by `craft-ext pin --check`.
- Two branches merged cleanly in git but broke the build together (a missing match arm) -> landing compile-checks
  the merged tree before pushing.
- Load average 134 on 10 cores made native-helper tests time out for five agents -> cap build jobs, test threads
  and worker threads per build; tests give plugin loading its own generous limit.
- An agent wrote catalogue tools in Python and shell because the brief said "script" -> Rust only, written in the
  rules every agent reads.
- New SDK surface (masks, command context, document API) was added before the existing system was proven in the
  app -> prove in the app first, then add capabilities.
- Product calls (dropping popups without a compat layer, parking the UI framework, data caps) were made without the
  owner -> decisions that change what users or authors see go to the owner.

## Earlier (from the kit build)
- A `while pgrep -f` loop matched itself and hung an agent 45 min -> no polling loops.
- Worktrees sharing one target dir picked up each other's artifacts -> one target per worktree.
- The macOS sandbox aborted the helper at start (needs read of `/`; temp paths under /private/var) -> run
  macOS-only checks on macOS before calling a sandbox done.
- Mutable plugin folders kept racing in three reviews -> bundles are immutable, named by digest; all store
  metadata in one atomically written file.
- A buffer-reuse speedup passed the bench but broke a contract -> bench digests do not cover every contract;
  reuse changes get a strong review.
- Band-edge tests assumed 4 bands, but bands follow the core count -> such tests use a fixed-size thread pool.
- Full EffectCraft CI runs queued behind GitHub's job limit -> targeted jobs only.
