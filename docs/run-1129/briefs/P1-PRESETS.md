# P1-PRESETS: preset pack applier with thumbnails (Animation Composer class). Plugin tests start now; in-app after S-DOCe. Lane Kit-2 (Mac), after its quick wins.
PATH  new crate `ec/plugins/presets` (`--template panel`, api 3, `document.write`). BASE ec `plugins` after S-DOCe lands.
KIT   `doc_core::read` (selection, `Active`), `motion::apply_effect`, `Set` on the made effect's `Ref`, `motion::set_keys`, one `doc_core::edit(DocEdit)`; `host::upload_image` for thumbnails (sent once per preset); panel grid from `craft_plugin_ui`; presets as JSON files under the bundle's `assets/presets/` (effect id, params, keys relative to the layer in-point).
DO    Click a preset: one edit that applies it to every selected layer. A preset naming an effect the app lacks is refused before any op (checked by `Find` on the catalogue item).
TEST  kit test host + `FakeDoc`: `applying_a_preset_with_keys_to_two_layers_is_one_undo_step` (`undo_steps()` grows by 1; both layers hold the effect and keys at their own in-points), `a_preset_for_a_missing_effect_changes_nothing`; `doc_check::check_edit(&motion::schema("effectcraft"), ..)` accepts every edit the plugin builds.
PROOF in app: two selected layers get a keyed preset; one Ctrl-Z removes all of it.
DEPS  S-DOCe (in app). I1e later only for "apply from the layer context menu".
