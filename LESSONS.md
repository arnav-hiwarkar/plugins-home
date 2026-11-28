# Lessons (what happened -> what prevents it)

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
