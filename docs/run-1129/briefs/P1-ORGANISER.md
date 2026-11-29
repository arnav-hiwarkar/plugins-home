# P1-ORGANISER: project organiser and comp duplicator. Plugin tests start now; in-app after N-DOC2e. Lane Kit-2 (Mac).
PATH  new crate `ec/plugins/organiser` (`--template panel`, api 3, `document.write`). BASE ec `plugins` after S-DOCe lands.
KIT   `DocRead::Root`/`Children`/`Get` over `motion::{FOLDER, COMP, FOOTAGE, LAYER}`, `DocOp::Create { kind: FOLDER }`, `DocOp::Move`, `DocOp::Duplicate { deep: true }`, `Set` of a layer's `source` to a `Ref` made earlier in the same edit (N-DOC2 kit half).
DO    "Organise Project": folders Comps / Footage / Solids / Missing, every item moved, one edit. "Duplicate Comp Deep": duplicate a comp and every comp it nests, point the copies' layers at the copied precomps, one edit; the comp comes from the panel's pick, or from `Invoke.scope` once I1e lands.
TEST  kit test host + `FakeDoc`: `organising_moves_every_item_into_its_folder_in_one_undo_step`, `a_deep_comp_duplicate_points_its_layers_at_the_copied_precomps` (no copied layer's source is an original comp; `undo_steps()` grows by 1); `doc_check::check_edit` accepts both edits.
PROOF in app: ROADMAP Phase 1 exit "a deep comp duplicate is one undo step".
DEPS  S-DOCe; N-DOC2e for the in-app proof (`a_deep_duplicate_and_source_swap_is_one_undo_step`); I1e optional.
