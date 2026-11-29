# run-1129 orchestrator state (for a resumed or compacted thread)

Board: `docs/RUN-1129.md` (owner text at the top, then the board). Landing plan: `docs/run-1129/API3-LAND.md`.
Gate tool: `wt/bin/gate <dir> <target-name> '<nextest filter>|-' <crates...>` (bash; wraps `wt/bin/cslot`).
Landing worktrees on the Mac: kit `wt/land-cx`, EffectCraft `wt/land-ec`, `wt/land-ec2`. archbox has `wt/land-ec`.
Remove `crates/ui-egui/tests/fixtures/modal-key-probe/Cargo.lock` (untracked, made by tests) before `craft-ext pin --check`.
Disk: delete a lane's target dir when the lane moves on (the Mac disk filled once).

## Coders (send the next unit to the same thread)

| Lane | Where | Thread id | Now |
|---|---|---|---|
| API3-INT (Opus) | Mac local | `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A9167b46f-4389-49e5-8210-070e57425a98` | final merges: kit motion-keys, testhost-scene, qw-fetch; ec DOC-P 693d34a8c, plugins (BENCH-RS), re-pin |
| UI coder (Fable) | Mac local | `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A3c5029e7-6e15-448a-9fe7-a0b587c923db` | S-DOCe landing prep: merge api3-land into `wip/sdoce` |
| Kit-2 (Sonnet) | Mac local | `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A0128ec6b-5ff5-4c18-9c88-caa3b1b25c2e` | LAUNCH-PIN-2 on launcher `run/launch-pin-2` (QW-FETCH 7ae79dd done) |
| Planner (Opus, design) | Mac local | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3Aec57cd03-c991-4926-bb73-bbe51ab3ffee` | available for design questions |
| Spine (Fable) | archbox env `45dda522-94a5-416b-b4d9-3a185100979a` | `mcp:launch:6f5cbc0820e64cb7ca090dcfb1daea0e19e74b1fadc892be646bab189dda35a2` | S-ECADAPT on ec `wip/ecadapt`, then I1e |
| Render (Fable) | archbox | `mcp:launch:ef4050e2ff61c804ef85eff715288d38f096bf3bbf71fdad4319600fc38f0ff2` | the two `check` crates on ec `run/check-crates` from api3-land |
| A4 (Sonnet) | archbox | `mcp:launch:9750f94fd66b5d1af33d497a3785ade272b0e516c0f30ce9965dfde45c4351e7` | VERIFY-13 done (10/13, the 3 need DOC-P); VERIFY-13b on the final head |

Send with `t3_thread_send` (`environmentId` for archbox). `mode: steer` only reaches a running turn; otherwise `auto`/`queue`.

## Landing next

1. API 3 break (owner decision 2): kit `run/api3-land` onto kit `plugins` and ec `run/api3-land` onto ec `plugins`, same sitting, after both
   merged-tree gates pass (Mac logs `wt/api3-kit-gate.log` (d5f729f PASSED 669/669), `wt/api3-ec-gate.log`). Counts as landed: units 15, 16, 27, 28, 29, 30, 32, 34, 35,
   and the kit halves of 37-39 (N-FILEP's ec half too).
2. Then S-DOCe (`wip/sdoce`), S-ECADAPT (`wip/ecadapt`), I1e, each rebased by merge onto the new ec `plugins`.
3. Then the two `check` crates (render coder), proofs owed, STATUS and NEXT-WORK.
