# P1-ENTRIES: the Phase 1 entries the six P1 plugins do not cover

The six P1 plugins cover entries 7 (3D Stroke), 41 (preset packs), 44 (Duik), 55 (script launchers), 90 (comp
duplicator), 91 (project organisers) and 92 (FX Console); Time Warp already covers 34 (retiming). The other 14 of
ROADMAP §10's 22 Phase 1 entries are grouped into eight proof plugins plus one EffectCraft gap. Each row is one
M unit: a new folder `ec/plugins/<name>` (api 3), with tests on the kit test host + `FakeDoc` and
`doc_check::check_edit(&motion::schema("effectcraft"), ..)`, and one `doc_core::edit` per user action.

| Unit | Entries | Plugin | What it proves (named test) | Surfaces | Deps |
|---|---|---|---|---|---|
| PE-MOTION | 47 Motion, 48 Ease and Wizz, 89 Expression packs | `motion-tools` | `align_and_ease_on_the_invoked_layers_and_keys_is_one_undo_step`, `an_expression_preset_lands_on_every_selected_property` | `command_on` + `Invoke.selected/keys`, `Set`, `SetKeys` ease, `Create { kind: EXPRESSION }` | I1e |
| PE-ECHO | 9 Echospace | `echo` | `echo_makes_n_offset_copies_parented_to_one_controller_in_one_undo_step` | `Duplicate`, `Set` (position, start time), `motion::parent`, `new_layer` null | I1e |
| PE-PHYSICS | 14 Newton | `physics` | `a_dropped_box_bakes_falling_and_bouncing_keys_in_one_undo_step` (keys monotonic until the floor, then a bounce) | layer reads (bounds, position), `set_keys`; the sim is plain Rust in the plugin | I1e |
| PE-CONTROLS | 46 Joysticks 'n Sliders, 87 Ray Dynamic Color | `controls` | `a_joystick_null_drives_its_poses_through_expressions`, `a_palette_controller_links_every_fill_colour` | `new_layer` null, `apply_effect` (slider, point, colour controls), `EXPRESSION` nodes, shape-fill props | S-DOCe |
| PE-CAMRIG | 83 Camera rigs | `camera-rig` | `a_camera_rig_is_a_camera_a_target_and_an_orbit_null_in_one_undo_step` | `new_layer` camera + null, `parent`, `EXPRESSION` on point of interest | S-DOCe |
| PE-EXPLODE | 86 Explode Shape Layers | `explode` | `exploding_a_shape_layer_makes_one_layer_per_group_and_keeps_their_paths` | `Children` over `SHAPE_GROUP`, `new_layer` shape, `Create`/`Move` shape content (N-DOC2) | N-DOC2e (landed) |
| PE-LIMB | 45 Rubberhose | `limb` | `a_limb_is_a_path_between_two_nulls_bent_by_an_expression` | `SHAPE_PATH`/`SHAPE_STROKE` create, two nulls, `EXPRESSION` on the path | N-DOC2e |
| PE-DATA | 98 Data-driven charts, 93 Templater | `data` | effect: `a_bar_chart_draws_one_bar_per_csv_row` (raster, `Read::File`); command: `templater_makes_one_comp_per_csv_row_with_its_text_and_footage_in_one_undo_step` | `ParamKind::File` + `Cx::file`, `Duplicate { deep }`, `Set` footage `file` (N-DOC2e), text source | N-FILEP, N-DOC2e, DOC-TEXT |
| PE-TEXT | 84 TypeMonkey | `type-beats` | `a_sentence_becomes_one_text_layer_per_word_keyed_on_the_beat` | `new_layer` text + its source text, `set_keys` scale/opacity | DOC-TEXT |
| PE-TAO | 4 Tao | extend `plugins/stroke` | `an_extruded_stroke_follows_the_mask_under_the_comp_camera` | `Read::Masks` + `Read::Scene`, `Render::scene` (test host) | P1-STROKE (landed) |

**EffectCraft gap, DOC-TEXT (M, ec, owns `engine/src/docs.rs` text reads and `docs/edit.rs` text props; after N-CATe lands).**
EffectCraft's schema makes text layers (`layer.newText`) but exposes no source text prop, so neither TypeMonkey nor
Templater can write words. Add a `text` prop on `text` layers: read the source text (`docs.rs` reads near `:497`); `Set` lowers
to the existing text command; keys hold `Text` values. Tests: `a_text_layers_source_text_round_trips_get_after_set`,
`keyed_source_text_reads_back_at_each_key`.

**Order.** Can start now: PE-CONTROLS, PE-CAMRIG, PE-EXPLODE, PE-LIMB, PE-TAO. After I1e: PE-MOTION, PE-ECHO,
PE-PHYSICS. After DOC-TEXT: PE-TEXT, PE-DATA. Lanes: plugin units suit any coder (one crate each, no app build);
DOC-TEXT is an ec engine unit. Each plugin touches only its own folder plus one `plugins/README.md` section. The
in-app proofs stay owed for the next run.

**Expressions on shape props (answer to the planner, for the next run).** A plugin never builds an app path. In kit DOC-SHAPEEXPR (after QW-FAKECOLOR), `shape-group`/`-path`/`-fill`/`-stroke` may parent an `expression` whose `prop` is one of that kind's own animatable props, and `check_edit` enforces it. `FakeDoc` also refuses a layer-owned expression on a prop its schema lacks. EffectCraft DOC-SHAPEEXPR-E (`docs/edit.rs`, after DOC-TEXT) resolves the shape node to its path with the lookup `Set` already uses. PE-LIMB and PE-CONTROLS need only the kit half.
