# run-1129 orchestrator state (survives compaction; update on every event)

System: [ORCH-SYSTEM.md](ORCH-SYSTEM.md) (owner, ~18:10; wins over RULES/CODER). CI plan: [CI-GATE-PLAN.md](CI-GATE-PLAN.md). Board: `docs/RUN-1129.md`. Ready list: [READY.md](READY.md) (planner).

**Owner, ~19:30: the run ends at 39/39 plus one green final batch.** No new units and no new coders. Then write the handoff (what a plugin author can do today, proofs owed, store publishing).

**Landed: 39 of 39 units. Run complete** (final batch ec 1b50c8b93). Open, not blocking: `run/ci-apt` lands as its own unit; then rerun `integ/6` on GitHub to record green, plus the warm-time probe.
`plugins`: kit c96d3b9, ec 7b7776ea4, launcher aed9396 (on origin and github). Known red on ec `plugins`: the 2 cryptomatte GPU upload tests, which already failed at the run's start (b4db6c323).

## Team (Mac: 10 agent processes of 14; coders 5 of 8; cslot 3 builds)

| Role | Model | Thread | Now |
|---|---|---|---|
| Orchestrator | Opus | this thread | never codes |
| Architect | Opus | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3Aec57cd03-c991-4926-bb73-bbe51ab3ffee` | list of remaining L items, then designs |
| Planner | Sonnet | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3Ae71caa12-d71d-4245-a5b7-cc22a527af0c` | READY.md, ≥8 ready briefs |
| Reviewer A | Sonnet | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3A56b43886-c352-4f52-a000-5821f8ee662c` | reviews Opus code: S-ECADAPT, I1e, U-CI |
| Reviewer B | Opus | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3Ac488eb5c-2c82-4a05-a890-63251f90979e` | reviews Sonnet and Fable code: N-CATe, palette, REG 1-4 |
| Integrator (INTEG) | Opus, for now | `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A9167b46f-4389-49e5-8210-070e57425a98` | batch 4 (S-ECADAPT + N-CATe + cli fix) held on the controls fix; batch 5 (I1e, palette) next. A Sonnet integrator takes over after batch 5, and this thread becomes an Opus feature coder |
| Coder, feature | Opus | P1 coder `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3Ab362a74d-ae3b-42b2-9c35-c2ae9a4339b5` | controls fix on `run/S-ECADAPT` (2f051d44f pushed, report due); then I1e re-pin to QW-CONFKIT; then P1-RIG |
| Coder, feature | Sonnet (existing) | Kit-2 `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A0128ec6b-5ff5-4c18-9c88-caa3b1b25c2e` | S-ECADAPT-REG 5, 5c, then merge 5b, then 6, 6b |
| Coder, normal | Fable (existing) | UI coder `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A3c5029e7-6e15-448a-9fe7-a0b587c923db` | QW-SCHEMAPRESET (kit `run/qw-schemapreset` 33cbdec7f) |
| Coder, normal | Opus | U-CI `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3A539ae7a8-9d5d-4376-ae73-f26e2e13f588` | U-CI: `run-gate.yml` ×3 on `run/ci-gate` |
| archbox verifier | Fable | Spine `mcp:launch:6f5cbc0820e64cb7ca090dcfb1daea0e19e74b1fadc892be646bab189dda35a2` (env `45dda522-94a5-416b-b4d9-3a185100979a`) | VERIFY-P; never on the critical path |

No coders are added (owner). P1-RIG and all designs are next-run.

## In review
- S-ECADAPT: **blocked** by A (3 findings in 4c: plugin panels cross the JSON/control boundary as `plugin-slot:N`). Fix: UI coder on `run/ecadapt-4c-fix`, which P1 merges. Left, not blocking: `Tool::Plugin(SlotId)`. The controls fix 2f051d44f looks right.
- I1e 68fa41b78 **approved** (A): coalescing, right-click layer, lock removed. Ready for batch 5.
- U-CI **approved** (A): kit e4058d3, ec 1c1c12ad2, launcher 3516348. Owed: header comments removed, kit and ec runs green. Then land, then probe.
- S-ECADAPT **approved** (A) at 563635f77, which is the `run/S-ECADAPT` head. Batch 4 waits only on INTEG's ui-egui and panels rerun. The three new comments (control.rs:852, dock_ui.rs:85, panels.rs:321) are removed in batch 5 by the UI coder.
- I1e (older): fixes written (queue per (plugin, topic or timer); the right-click layer; Cargo.lock removed), being reverted to prove the tests; push due. P1-RIG parked on `wip/p1-rig` for the next run.
- I1e (earlier): **blocked** by A (Time and timer posts queue without bound; a right-click picks an unselected layer; a stray `Cargo.lock`). Fix: P1 coder on `run/I1e`. S-ECCONF **approved**.
- N-CATe **approved** (B). QW-CONFKIT **approved** (A). REG steps 1-4 **approved** (B); for step 6, key the GPU cache by a unique registry id plus build digest, not the address.
- P1-PALETTE + QW-PRESETVALUES: **blocked** by B (text presets go to `anim.applyBuiltinPreset`; also fix the `recent.json` refusal). Fix: UI coder after 4c-fix.
- QW-SCHEMAPRESET **approved** (B). It adds a public `CatalogueItem.apply_prop`, which breaks ec struct literals, so it pairs with the palette fix's re-pin. REG 5b **approved** (B); in 5c, key the menu cache by registry id plus generation.
- QW-SCHEMAPRESET ec half 12a7c9563 **approved** (B). INTEG re-pins to kit integ 85982bb (confkit + schemapreset), with `apply_prop: None` in `plugins/presets/src/tests.rs:46`.
- Both reviewers found no agent-directed text in any reviewed diff or commit, and now block on it.
- REG step 5 (dfe19cc05) **approved** (B). The manage.rs conflict with N-CATe resolves by keeping both; INTEG has the note. Kit-2 is doing 5b merge, then 5c (with the gate.rs callers :206/:479/:500), then 6 and 6b.
- REG 5c pushed 3ebaba518 (Kit-2): plugin 208/208, ui-egui 1699/1699, engine group 1707/1707. REG step 6 5a4d1fa20 **blocked** (B): audio.rs:163 and text_panels.rs:274 build EvalCtx without a registry (they lose plugin effects); drop the registry id from the GPU program_revision (churn); make `static NONE` read-only. Fixes pushed as c751122dd (fix 25db15188), CI run 46275360060, B re-reviewing; 8 core crates 3603/3605 locally. The 3 media tests are pre-existing (FFmpeg 9 on plugins). The fix is **approved** (B). 6b at 3554359c3 is **approved** (B); CI run 46275920687. Every review in the run is done. Final batch (owner, ~21:00): `integ/6` 3554359c3 lands on a **Mac gate** in `wt/integ-ec` (full workspace, at most 2 cslot slots, plus all of effectcraft-gpu). Only the 5 known failures are allowed. GitHub's red on `integ/6` (run 46276049830) is the CI apt cache. `run/ci-apt` 4f250883b lands separately as a normal unit; after it lands, rerun `integ/6` on GitHub to record green. That rerun blocks nothing. 5c **approved** (B). NEXT_ID is exempt from the step 6 static grep (an id counter with no plugin state). Next: merge the 4c fix 563635f77, then 6 (engine lib.rs:403, render pipeline.rs:185, effects lib.rs:751, gpu tests plugin.rs:96/462/466; GPU cache keyed by registry id plus digest), then 6b. For A: the S-ECADAPT and I1e fix diffs, then U-CI.
- SAVEDID-K: owner decision asked (slash saved ids); waiting.
- ~19:00, the "Owner:" block in Kit-2's report: the owner confirmed it was theirs (pasted from a side chat) and applied it directly at ~19:30.

## In CI
**U-CI landed** (landing log 37): kit 68bd8c3, ec 9fb4d628e, launcher 7aea240. Coding lanes now push `run/<id>` to github and the Tier 1 gate runs there. Cold times: kit 13, ec 21, launcher 14.5 min. Warm times come from the U-CI coder's `run/ci-probe` after plugins' first cache-saving run.

## Batches
- 4: ec `run/integ` c4da20c86 (S-ECADAPT with the controls fix, N-CATe, FIX-CLI-TASK, the new plugins head), pinned to kit c96d3b9. **Full gate green:** 5366/5368 (the 2 known cryptomatte) and all 16 plugin crates. Still owed: the 4c-fix merge, the ui-egui and panels rerun, and A's approval.
- 5: I1e 68fa41b78 (approved), `run/p1-palette-fix` 64487318d (approved; it holds QW-SCHEMAPRESET 12a7c9563), the 4c cleanup d78558e04 (approved, A), kit integ 85982bb (confkit and schemapreset, both approved). One re-pin commit, which also adds `apply_prop: None` in presets tests and drops the comment at palette panel.rs:58-59.

## Designs (architect, committed ff6bbed)
All **next run** (owner, ~19:30: no new units this run): RP4-HISTORY (step 1 on top of REG), N-ARND (kit K1/K2 first; ec E1 after REG 6), P1-ENTRIES (10 M proof plugins: PE-CONTROLS, CAMRIG, EXPLODE, LIMB, TAO, MOTION, ECHO, PHYSICS, TEXT, DATA), DOC-TEXT, PROOF-APP, UI-SPLIT, and P1-RIG (`wip/p1-rig`). Queue order: READY.md "Next run queue" and NEXT-RUN.md.

## Final batch: stopped
`integ/6` 3554359c3, Mac gate: 7844/7850, gpu 376/378, clippy and fmt clean. One failure outside the allowed 5: `effectcraft-cli::it cli::render_progress_reports_frames_on_a_piped_stderr`, which passed in batches 4 and 5. Reported to the owner. It fails 2/5 on integ/6 and passes 5/5 on plugins. Cause: the CLI's `--progress` prints only after 250 ms, and REG's export takes 0.22 s. Fix with Kit-2: always print a final progress line. Then rerun the cli crate and the test 5×, then land. Nothing lands until then.

## U-CI follow-up
- `run/ci-apt`: launcher **landed** 2be53f1 and ec **landed** fd39adc29 (log 39). The ec version 2195cd774 sits on 9fb4d628e (not a fast-forward), so the U-CI coder merges plugins 1b50c8b93 in before it lands. On `integ/ci-apt` the fix works (lint and test-ui green); test fails only the 2 pre-existing cryptomatte tests (QW-CRYPTO is next run). Earlier heads: ec 4f250883b, launcher 7d1850f. It replaces the broken apt cache action (no `apt-get update`, so it saved an empty cache) with plain apt plus fonts-noto-cjk. CI: ec 46278582789, launcher 46278595848. Review: A. It lands as its own unit, a fix to U-CI. Then rerun `integ/6` on GitHub to record green (blocks nothing).
- `run/ci-probe` (kit 1a0f2d6, ec fceb3d716): warm-time measurement only, never lands.
- Caches saved on plugins: ec lint 0.9, test 1.5, test-ui 1.5 GB; kit 0.9 and 0.3 GB.

## Disk
`wt/.target` 118 GB (cap 50), about 70 GB free. INTEG keeps only `integ-ec` (30 GB) after U-CI lands. Other big ones: `ecadapt-4c` 26 GB (UI coder, live), `kit2-ec` 12 GB (Kit-2, live), `i1e-mac` 11 GB (P1 coder, live).

## Rules to remember
- Event-driven: update this file first on every event. No polling.
- Assign in order: fixes for red or blocked work, critical path, unblockers, quick wins. At least 2 lanes always on critical-path features.
- CI budget: at most 8 Tier-1 gates and 1 batch in flight. No Cargo.lock or toolchain changes mid-run.
- Disk: wt/.target ≤50 GB and sccache ≤30 GB. **Below 40 GB free, clean up landed lanes' targets before anything else** (owner), and stop assigning until it's freed. Delete only targets of lanes that reported done.
- Kit commits that ec pins must be on github. zsh doesn't split words: put multi-arg shell in bash scripts (`scratchpad/land.sh`).
- Remove `crates/ui-egui/tests/fixtures/modal-key-probe/Cargo.lock` before `craft-ext pin --check`.
