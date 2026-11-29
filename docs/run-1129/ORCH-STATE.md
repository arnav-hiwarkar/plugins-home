# run-1129 orchestrator state (for a resumed or compacted thread)

Board: `docs/RUN-1129.md` (owner text at the top, then the board). Landing plan: `docs/run-1129/API3-LAND.md`.
Gate tool: `wt/bin/gate <dir> <target-name> '<nextest filter>|-' <crates...>` (bash; wraps `wt/bin/cslot`).
Landing worktrees on the Mac: kit `wt/land-cx`, EffectCraft `wt/land-ec`, `wt/land-ec2`. archbox has `wt/land-ec`.
Remove `crates/ui-egui/tests/fixtures/modal-key-probe/Cargo.lock` (untracked, made by tests) before `craft-ext pin --check`.
Disk: delete a lane's target dir when the lane moves on (the Mac disk filled once).
Kit pins use the GitHub URL, so any kit commit a pin names must be on `github` too: `git push github origin/<branch>:refs/heads/<branch>` (run/api3-land, run/qw-stack, and `plugins` at every landing).

## Coders (send the next unit to the same thread)

Owner at ~13:30: at most 4 Mac coders for 3 slots. The landing gets the slots first (`wt/.slots/hold`; remove it when API 3 lands). Gates run with no fail-fast, sccache is on, and `run/integ` (INTEG) is gated about every hour. S-ECADAPT, I1e and N-CATe are on the Mac; archbox takes plugin crates and verification.

| Lane | Where | Thread id | Now, then |
|---|---|---|---|
| API3-INT (Opus) | Mac | `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A9167b46f-4389-49e5-8210-070e57425a98` | INTEG: batch 1 landed (log 31); batch 2 (ownparams pair, N-DOC2e) gating; batch 3 next (S-ECADAPT+4c, managerfetch, panickind, checktyped, pulseaudio) |
| UI coder (Fable) | Mac | `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A3c5029e7-6e15-448a-9fe7-a0b587c923db` | N-DOC2e done 9437818b6; S-ECADAPT 4c on `run/ecadapt-4c`; then N-CATe (before REG step 6) |
| Kit-2 (Sonnet) | Mac | `thread:delegated-task:command%3Amcp%3A93887a72-130b-47a7-b800-ed7fcde1166c%3Adelegate-task%3A0128ec6b-5ff5-4c18-9c88-caa3b1b25c2e` | QUICK-WINS-3 + PULSEAUDIO done; S-ECADAPT-REG steps 1-3 on `run/ecadapt-reg`, 4-6 after S-ECCONF and N-CATe; P1-RIG after I1e |
| P1 Mac (Opus) | Mac | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3Ab362a74d-ae3b-42b2-9c35-c2ae9a4339b5` | S-ECADAPT 4b/4d pushed e7fd9ed8e; merges 4c to close it; then I1e + S-ECCONF (+ QW-HELDPANEL); then P1-PALETTE |
| QW-B (Sonnet) | Mac | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3A2dff8646-aa49-42a4-bdb1-cddd074b2365` | closed (9 units pushed; QW-RP10 9de0c7cc8 not gated) |
| Planner (Opus, design) | Mac | `thread:delegated-task:command%3Amcp%3A2433d056-8990-46b3-b6a6-b04a3fdfecfa%3Adelegate-task%3Aec57cd03-c991-4926-bb73-bbe51ab3ffee` | idle; design questions |
| Spine (Fable) | archbox env `45dda522-94a5-416b-b4d9-3a185100979a` | `mcp:launch:6f5cbc0820e64cb7ca090dcfb1daea0e19e74b1fadc892be646bab189dda35a2` | VERIFY-P (13/13 on a3c02a3b5; second pass on f2c09828e running) |
| Render | archbox | `mcp:launch:ef4050e2ff61c804ef85eff715288d38f096bf3bbf71fdad4319600fc38f0ff2` | closed: `run/check-crates` 8b0043d4e (gated on the pre-merge tree only; re-gate on the Mac at landing) |
| A4 | archbox | `mcp:launch:9750f94fd66b5d1af33d497a3785ade272b0e516c0f30ce9965dfde45c4351e7` | closed (QW-CURVESPRUNE 6f0da2d8f pushed) |

Send with `t3_thread_send` (`environmentId` for archbox). `mode: steer` only reaches a running turn; otherwise `auto`/`queue`.

Waiting to land after the break (gate each on the merged tree): kit `run/qw-helperenv` 5929bb4, `run/qw-enable` e6d8de4, `run/qw-pincheck` 882666e, `run/qw-storecorrupt` 0701721 (on qw-enable); launcher `run/launch-pin-2` 34ee2c7 (re-pin to the final kit); ec `run/qw-curvesprune` 6f0da2d8f, `run/check-crates`.

## Landing next

1. API 3 break (owner decision 2): kit `run/api3-land` onto kit `plugins` and ec `run/api3-land` onto ec `plugins`, same sitting, after both
   merged-tree gates pass (Mac logs `wt/api3-kit-gate.log` (d5f729f PASSED 669/669), `wt/api3-ec-gate.log`). Counts as landed: units 15, 16, 27, 28, 29, 30, 32, 34, 35,
   and the kit halves of 37-39 (N-FILEP's ec half too).
2. Then S-DOCe (`wip/sdoce`), S-ECADAPT (`wip/ecadapt`), I1e, each rebased by merge onto the new ec `plugins`.
3. Then the two `check` crates (render coder), proofs owed, STATUS and NEXT-WORK.
