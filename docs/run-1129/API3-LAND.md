# API3-LAND: landing the API 3 break

API 3 is one break. The kit's API 3 wire refuses api 2 plugins (D-API3 §8), and EffectCraft at API 3 refuses every
plugin built before it. So nothing below reaches a `plugins` branch alone: kit `plugins` moves only when EffectCraft
`plugins` moves in the same sitting, and in EffectCraft the app, the 13 plugins, the fixtures and the pin land as one
push. Every merge happens on an integration branch; `plugins` only fast-forwards to the gated head.

Must not land separately: kit `wip/api3` without `wip/sconf` (the adapter tests import `conformance`); kit API 3
before EffectCraft is ready (EffectCraft `plugins` pins the kit by rev, so it is safe, but the launcher's next pin and
any `craft-ext new` template would then build api 3 plugins the landed EffectCraft refuses); `wip/api3-ec`, S-DOCe,
S-ECADAPT, I1e without `wip/api3-plugins` + DOC-P (the app would refuse all 13 plugins); any plugin folder without
the root pin move (plugins at api 3 cannot load in an api 2 app).

## Ready check (before step K1)
All of: `wip/api3-ec` merged with ec `origin/plugins` and green; `wip/sdoce`, `run/S-ECADAPT`, `run/I1e` (stacked on
S-ECADAPT), `wip/api3-plugins` (the 8 plugins other than DOC-P's five), `run/DOC-P` each pushed with a passing coder
gate; `effectcraft_passes_the_adapter_conformance_suite` green on S-ECADAPT. API3-P does not touch `pulse`, `glide`,
`curves`, `cookbook`, `tracker` (DOC-P owns their API 3 port).

## Kit (cx), worktree `wt/land-api3-cx`, branch `run/api3-land` from `origin/plugins` (d209cf2)
| Step | Merge | Expected conflicts | Gate on the merged tree |
|---|---|---|---|
| K1 | `origin/wip/api3` (8deb035) | `crates/cli/tests/it/main.rs` (module list: keep both sides). Semantic: F6K-2 templates (`crates/cli` templates and the quickstart) still say `"api": 2` and use API 2 calls; fix them to api 3 in the merge commit | check, clippy, fmt on plugin-sdk, plugin-host, plugin-helper, plugin-ui, plugin-adapter, cli; nextest all of those |
| K2 | `origin/wip/sconf` (b1d6b5a) | none expected (adapter files and `tests/it/main.rs` mod line; `wip/sconf` sits on 17aaf59, the probe changes of 2383fbc/8deb035 are kit-side only) | check, clippy, fmt, nextest on plugin-adapter (conformance: sound fake passes, ten broken fakes fail only their case); nextest `probe` on plugin-host |

K-land: fast-forward kit `plugins` to the K2 head **only after step E8 passes**. Record `KIT=<K2 sha>`. Push the
branch `run/api3-land` first so EffectCraft can pin `KIT` by rev while kit `plugins` has not moved.

## EffectCraft (ec), worktree `wt/land-api3-ec`, branch `run/api3-land` from `origin/plugins` (1c86892a6)
| Step | Merge | Expected conflicts | Gate on the merged tree |
|---|---|---|---|
| E1 | `origin/wip/api3-ec` | none textual (checked with `git merge-tree`). Semantic: F3d's `effects.rs` GPU path (craft-plugin-wgpu) against API 3's `RasterCx`/`RasterHost` split, and int3's M1e `mask_coverage` against `Read::Masks` | check, clippy on plugin, effects, engine, project, ui-egui, gpu |
| E2 | `wip/sdoce` | `plugin/src/gate.rs` (`DocHost` impl), `engine/src/lib.rs` Session fields | check, clippy on plugin, engine; nextest `doc` filters on plugin |
| E3 | `run/I1e` (contains S-ECADAPT) | against S-DOCe: `gate.rs` (S-ECADAPT's `AccessTable` replaces the family lists S-DOCe may call; keep S-DOCe's schema calls, S-ECADAPT's access), `engine/src/lib.rs` (S-ECADAPT's `plugins: Option<Arc<dyn PluginSide>>` replaces `plugin_commands`/`plugin_hooks`; port any S-DOCe use onto it), `Cargo.lock` | check, clippy on plugin, engine, project, effects, ui-egui |
| E4 | `origin/wip/api3-plugins` | none expected (8 plugin folders); `plugins/README.md` if both edited it: keep both | per plugin crate: check, clippy |
| E5 | `run/DOC-P` | none (five other folders) | per plugin crate: check, clippy |
| E6 | pin move | root `Cargo.toml`, `crates/plugin` and `crates/ui-egui` fixtures, 13 plugin manifests (retro has 2), `xtask/tests`: `craft-ext pin KIT` in one commit; add `craft-plugin-adapter` at `KIT` to the root manifest if S-ECADAPT's line points elsewhere; refresh only the kit entries of each `Cargo.lock` (`cslot cargo update -p craft-plugin` per workspace) | `craft-ext pin --check` passes; `git grep 35f639e\|c562077\|8420bd8 -- '*Cargo.toml'` is empty; no `[patch]` or `--config` patch committed |
| E7 | full merged-tree gate on the Mac (`-j 3`) | - | check, clippy, fmt on plugin, engine, project, effects, render, gpu, ui-egui, xtask and apps/effectcraft; nextest plugin, engine, project, effects, ui-egui with no filter (expect the 31 API 3 plugin-test failures of the board to be 0); each of the 13 plugin crates: nextest; xtask `every_rust_block` |
| E8 | named proofs | - | nextest: `an_api2_plugin_is_refused_with_rebuild_advice`, `a_reordered_choice_keeps_saved_projects`, `a_save_while_a_command_waits_on_a_form_does_not_block`, `a_file_param_is_read_at_render_and_relinked_on_open`, `a_doc_edit_is_one_undo_step`, `effectcraft_passes_the_adapter_conformance_suite`, `a_context_menu_command_gets_the_right_clicked_layer`, `two_sessions_in_one_process_keep_their_own_plugins` |

E-land, in this order and one sitting: kit `plugins` fast-forwards to `KIT`; EffectCraft `plugins` fast-forwards to the
E8 head; board landing log gets two rows (kit: API 3 + S-ADAPT 2 + S-DOC 2 + H1 + I1 + N-DOC2 + N-CAT + N-FILEP +
S-CONF; ec: API3-E + H1e + P1e + S-DOCe + S-ECADAPT + F5b part 2 + I1e + API3-P + DOC-P, pin `KIT`).

After: the launcher pin moves to `KIT` (LAUNCH-PIN pattern) only once the launcher understands api 3 apps; until
then it keeps 0b87b0f. Proofs owed in the app (RULES 21, review finding 10): F7 re-run at API 3 (install and render
all 13 packaged plugins), and "Pulse makes null, effect and keys with one undo step".

If a step fails its gate twice: stop, push `run/api3-land` as `wip/api3-land` in that repo, move neither `plugins`.
