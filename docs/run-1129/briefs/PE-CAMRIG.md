id / size / lane type: PE-CAMRIG / M / normal    deps: none
repo(s) and base: ec, origin/plugins
goal: a new `camera-rig` plugin makes a camera, a target null and an orbit null, linked, in one undo step (entry 83)
design: ../designs/P1-ENTRIES.md (row PE-CAMRIG)
owns: plugins/camera-rig/** (new, with its own README.md)
reads: plugins/organiser (command plugin layout, pins, api 3); kit plugin-sdk doc_core/motion.rs (`new_layer`,
  `parent`, EXPRESSION); kit plugin-host testing/doc.rs; ec crates/engine/src/docs.rs camera props
tests: `a_camera_rig_is_a_camera_a_target_and_an_orbit_null_in_one_undo_step` (three layers, parent link, the
  point-of-interest expression, `undo_steps()` grows by 1); `doc_check::check_edit` accepts the edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the test passes with `cargo nextest run --manifest-path plugins/camera-rig/Cargo.toml` and the reference
  test loads the plugin
not in scope: plugins/README.md, kit or app code. If EffectCraft's schema has no point-of-interest prop, report it
