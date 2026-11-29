# Next run: owner settings (given on 2026-11-29, during run-1129)

These apply to the next run, on top of [ORCH-SYSTEM.md](ORCH-SYSTEM.md). Where they disagree, these win.

- **When:** these caps apply only once U-CI's run gate is green and the GitHub cache is warm. Until then, keep ORCH-SYSTEM's caps.
- **Mac caps:** at most 10 coders, at most 16 agent processes, 3 reviewers.
- **Builds:** cslot stays at 3 builds. Coders build only `check`, `clippy` and single tests locally, and CI runs the full gates.
- **Planner:** fills the ready list only from the run's goal list, and never adds units on its own.
- **Kit API changes:** land first and alone, before the units that depend on them.
- **Scaling:** if GitHub jobs wait in the queue more than 15 minutes, stop adding coders.

Starting queue: `docs/run-1129/READY.md` ("Next run queue") and `docs/run-1129/designs/` (RP4-HISTORY, N-ARND, P1-ENTRIES with DOC-TEXT, PROOF-APP, UI-SPLIT), plus P1-RIG.
