id / size / lane type: PE-PHYSICS / M / normal    deps: I1e
repo(s) and base: ec, origin/plugins
goal: a new `physics` plugin bakes a falling, bouncing box into position keys on the invoked layers in one undo step
  (entry 14)
design: ../designs/P1-ENTRIES.md (row PE-PHYSICS)
owns: plugins/physics/** (new, with its own README.md)
reads: plugins/organiser (layout, pins); kit plugin-sdk motion.rs layer reads and `set_keys`, `Invoke.selected`;
  kit plugin-host testing/doc.rs
tests: `a_dropped_box_bakes_falling_and_bouncing_keys_in_one_undo_step` (y moves one way until the floor, then turns
  back with a lower peak); `doc_check::check_edit` accepts the edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the test passes with `cargo nextest run --manifest-path plugins/physics/Cargo.toml` and the reference test
  loads the plugin
not in scope: rotation, collisions between layers, plugins/README.md, kit or app code
