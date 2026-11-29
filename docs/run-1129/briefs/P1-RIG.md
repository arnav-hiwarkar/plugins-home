# P1-RIG: rig assistant (Duik class), DOC + UNDO + EXP + INV end to end. Waits for I1e. Lane Kit-2 (Mac).
PATH  new crate `ec/plugins/rig` (api 3, `document.write`). BASE ec `plugins` after I1e lands.
KIT   `command_on("make-rig", ..)` with `Invoke.selected` (I1), `motion::new_layer` (nulls), `motion::parent`, `DocOp::Create { kind: motion::EXPRESSION }` on a layer's rotation, `motion::apply_effect` (slider control on the controller), `Ref`s to nodes made earlier in the edit; one `doc_core::edit`.
DO    From N selected layers in chain order: one bone null per layer at its anchor, parented in a chain, a controller null with a "Bend" slider, and an expression on each bone's rotation reading the slider. All one edit; returns the controller's `NodeRef` to automation.
TEST  kit test host + `FakeDoc` through `TestPlugin::run("make-rig", Invoke { selected, .. })`: `a_rig_of_three_layers_is_bones_nulls_and_expressions_in_one_undo_step` (3 bones, 1 controller, parent chain, 3 expressions naming the slider; `undo_steps()` grows by 1), `a_rig_with_nothing_selected_changes_nothing_and_says_why`; `doc_check::check_edit` accepts the edit.
PROOF in app: ROADMAP Phase 1 exit "the rig assistant creates bones, nulls and expressions in one undo step"; run from the timeline context menu on the right-clicked layers.
DEPS  S-DOCe, I1e (context menu `Invoke`).
