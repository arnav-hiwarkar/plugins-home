id / size / lane type: PE-EXPLODE / M / normal    deps: none (N-DOC2e landed)
repo(s) and base: ec, origin/plugins
goal: a new `explode` plugin turns a shape layer into one layer per shape group, paths kept, in one undo step (entry 86)
design: ../designs/P1-ENTRIES.md (row PE-EXPLODE)
owns: plugins/explode/** (new, with its own README.md)
reads: plugins/organiser (layout, pins, api 3); kit plugin-sdk doc_core.rs (`DocRead::Children`) and
  doc_core/motion.rs shape kinds; kit plugin-host testing/doc.rs (`create`, `Move` of shape items);
  ec crates/engine/src/docs/edit.rs shape create/move
tests: `exploding_a_shape_layer_makes_one_layer_per_group_and_keeps_their_paths`; a layer with no group changes
  nothing and says why (`exploding_a_layer_without_groups_changes_nothing`); `doc_check::check_edit` accepts the edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: both tests pass with `cargo nextest run --manifest-path plugins/explode/Cargo.toml` and the reference test
  loads the plugin
not in scope: plugins/README.md, kit or app code (report a FakeDoc gap, do not patch it)
