# BUGS-SYNC: rows marked OPEN in BUGS.md that run-1129 fixed

"Landed" = on `plugins` (landing log row #). "Break" = on `run/api3-land`, landing with API 3: mark `WIP:run/api3-land` now, FIXED when the break lands.

| Row | New status | Evidence |
|---|---|---|
| T-1 | FIXED | F1 kit 81d94cf (log 2): lifecycle test manifests at api 2, nextest 83/83 |
| ST-1 | FIXED (kit half) | F1 kit 81d94cf merged `wip/store-import` (log 2) |
| ST-2 | PARTIAL: `try_bundles` landed with F1 81d94cf; `Registry::snapshot` still maps errors to `Store::fresh()` (`registry.rs:632`), QW-STORECORRUPT | F1 log 2 |
| ST-18 | Escape and initial focus FIXED on `plugins` 5b68e47 (log 15); automation ids OPEN | log 15 |
| SDK-1 | FIXED | C1 kit 307b3bb (log 3) + C1e ec e0c0beed8 (log 25) |
| SDK-2 | WIP:run/api3-land | P1 + P1e (Choice by id, `a_reordered_choice_keeps_saved_projects`) |
| SDK-3 | WIP:run/api3-land (kit I1 10e4c90); ec I1e todo | board unit 35, 36 |
| EA-1 | FIXED | F5a ec f231715b2 (log 6), commit 1b752e429 |
| EA-2 | FIXED | F5a, 0e45f86c1 (read-only hook host); H1e on the break |
| EA-3 | FIXED | F5a, 4a5e70f32 (one project writer records plugins) |
| EA-4 | FIXED | F5a, e133b7cd3 (store upgrade without undo or dirty flag) |
| EA-8 | PARTIAL: `plugin.run` uses `run_blocking` with a deadline (F3bc, log 25); `wait_for_tasks` still polls 2 ms | F3bc e0c0beed8 |
| EA-12 | FIXED | F3bc e0c0beed8 (log 25), `a_command_that_edits_twice_is_one_undo_step` |
| EA-13 | FIXED | F5b part 1 ec 1c86892a6 (log 27), `a_data_file_past_the_256th_changes_the_stamp` |
| EA-14 | PARTIAL: overlays laid out on preview pixels (U6, e0c0beed8, log 25); tools get no render scale, offset still 0 | board decision U6 |
| EA-18 | FIXED | F3a bca48cc0e (log 21), int2 e0c0beed8 (pin 35f639e), int3 218920984 (pin c562077) |
| EA-19 | FIXED: masks and `mask_coverage` (M1e, log 26); doc API through S-DOCe (replaces `doc_read/doc_edit`) | int3 218920984 |
| RT-19 | FIXED | F3bc: `AppQueue::notify` from the waker (`crates/plugin/src/panels.rs:358` `queue.notify()`), log 25 |
| RP-1 | FIXED | C1e / PINUP in int2 e0c0beed8 (log 25): Time Warp integrates speed, `reads_param_history` |
| RP-2 | WIP:run/api3-land | DOC-P (pulse) merged by API3-INT, ec ecf3c86e3 |
| RP-3 | WIP:run/api3-land | DOC-P (glide), ec ecf3c86e3 |
| RP-6 | thumbnails FIXED (51fde3abc, log 18); one-undo apply WIP:run/api3-land (DOC-P curves); pruning OPEN (QW-CURVESPRUNE) | |
| LA-1 | FIXED | LAUNCH-PIN launcher 6166e8a (log 17): pins kit 0b87b0f by rev on the new URL |
| LA-2 | FIXED | LAUNCH-PIN 6166e8a builds against 0b87b0f (49/49) |
| LA-5 | PARTIAL: EffectCraft uses the kit manager `Runner` (U12-EC, int3, log 26); the launcher's copy remains | U12-K 1101ee2 (log 13) |
| TP-2 | FIXED for kit and ec (F2 5045889, F3a new URL, log 1 and 21) and the launcher (LAUNCH-PIN, log 17) | |
| TP-10 | FIXED | F2 kit 5045889 (log 1): `KIT_URL` is `plugins-craft-extensions`, `craft-ext new` writes a compile-time rev |

Left OPEN on purpose (not fixed tonight, though touched): EA-10 and EA-15 (S-ECADAPT), EA-5, EA-7, EA-9, RP-4, TP-3 (CI), TP-5 (`plugins/lib.sh` still there), CLI-7, HLP-1, ST-9, ST-7, RT-20, SDK-12 (quick wins queued).
Check before applying: EA-14 and LA-5 wording; RT-19 by the grep above.
