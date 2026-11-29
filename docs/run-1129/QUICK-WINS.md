# run-1129 quick wins (after the API 3 break)

Each is under an hour of coding, in scope (kit or the EffectCraft plugin system; no CI, signing or network), and touches
none of S-ECADAPT's or I1e's files (`panels.rs`, `cmd/plugin.rs`, `engine/src/lib.rs`, `effects.rs`, `engine/src/docs.rs`,
`crates/plugin/**`). Checked against kit `run/api3-land` d5f729f and ec `run/api3-land` ecf3c86e3. Base: `plugins` once
the break lands. Briefs: `briefs/QW-<name>.md`.

| # | Brief | Bug | Repo, crates | Where |
|---|---|---|---|---|
| 1 | QW-HELPERENV | HLP-1 S1: any app honours `CRAFT_PLUGIN_HELPER` | kit plugin-host, cli | Mac |
| 2 | QW-ENABLE | ST-9 S1: CLI `enable` skips the digest and full-access choice | kit cli | Mac |
| 3 | QW-STORECORRUPT | ST-2 S1: corrupt `store.json` read as empty | kit ext-store (+ callers) | Mac |
| 4 | QW-MISPLACED | SDK-12: builder misuse panics inside `export!` | kit plugin-sdk, cli | Mac |
| 5 | QW-TIMELIMIT | Later: time limit matched by error text | kit plugin-host | Mac |
| 6 | QW-STAGING | ST-7 S2: fixed `.part` staging name in the rollback cache | kit ext-manager | Mac |
| 7 | QW-PINCHECK | CLI-7: `pin --check` skips unreadable manifests | kit cli | Mac |
| 8 | QW-WGPUSTOP | RT-20: loop-cap stop list is a process static | kit plugin-wgpu | Mac (needs Metal) |
| 9 | QW-CURVESPRUNE | RP-6 rest: Curves never prunes instance state | ec `plugins/curves` | archbox |

Pairs that share a file run one after another: 2 and 7 (`cli`, different files, safe in parallel), 4 and 5 (`plugin-host`
tests only). 3 changes signatures that the launcher and ec `plugin_store.rs` call: run it after LAUNCH-PIN-2.
Not picked: BUGS.md rows already fixed tonight but still marked OPEN (T-1, RP-1, RP-2, RP-3, EA-8, EA-12, EA-13,
SDK-1..3, LA-1); EA-7, EA-26, RP-4 (they need `effects.rs` or `crates/plugin`); CI, catalogue and signing rows.

## Gaps after S-DOCe, S-ECADAPT and I1e land (units 37, 38, ROADMAP Phase 0/1 exit)

1. N-DOC2e (unit 37 ec half), UI coder: `docs.rs` has no footage `Create` from a `FileRef` (import) and no `Set file` (replace footage). None of the three §8.1 tests exist (`a_deep_duplicate_and_source_swap_is_one_undo_step`, `precompose_moves_the_layers_and_returns_the_new_comp`, `set_shapes_round_trips_a_shape_tree_read`).
2. N-CATe (unit 38 ec half), UI coder, after S-ECADAPT: `docs.rs::catalogue` answers `Effect` and `Command` only. Missing: presets, transitions and plugin commands. It reads owners from the `dynamic::owners()` static that S-ECADAPT removes. `catalogue_lists_built_in_and_plugin_effects_once` does not exist.
3. Phase 0, F7-APP, A4 on the Mac (windowed): install and render the 13 packaged plugins in the app at API 3, plus the plugin vs built-in bench. Both are still owed proofs (RULES 21, review finding 10).
4. Phase 0, "one kit revision everywhere": the launcher moves with LAUNCH-PIN-2 (Kit-2). "No duplicated kit code": EffectCraft's `common.wgsl` copy (EG-7) needs a unit, EG7-DEDUP, Render.
5. Phase 1 exit (biggest), P1-PROOFS, Render + Kit-2: none of the six proof plugins exist (rig assistant, preset pack applier, stroke along masks, particle v2, project organiser and comp duplicator, command palette). The in-app proofs "rig in one undo step" and "deep comp duplicate is one undo step" need them. PROOF-22, A4: no audit yet of the 22 Phase 1 entries of ROADMAP §10 against their proofs.
6. BUGS-SYNC, orchestrator: BUGS.md marks about 15 rows OPEN that tonight fixed; re-mark them so later triage is honest.
