id / size / lane type: PE-CONTROLS / M / normal    deps: architect answer on shape-prop expressions
repo(s) and base: ec, origin/plugins
goal: a new `controls` plugin builds a joystick rig and a colour palette controller, each as one undo step (entries 46, 87)
design: ../designs/P1-ENTRIES.md (row PE-CONTROLS)
owns: plugins/controls/** (new, with its own README.md)
reads: plugins/presets (layout, pins, api 3); kit plugin-sdk doc_core/motion.rs; kit plugin-host testing/doc.rs;
  ec crates/engine/src/docs/edit.rs (expression owners: layer or effect only)
tests: `a_joystick_null_drives_its_poses_through_expressions`, `a_palette_controller_links_every_fill_colour`;
  `doc_check::check_edit(&motion::schema("effectcraft"), ..)` accepts every edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: both tests pass with `cargo nextest run --manifest-path plugins/controls/Cargo.toml` and the reference
  test loads the plugin
not in scope: plugins/README.md (P1-README), kit or app code, a tests/frames folder. An expression sits on a layer or
  effect, not a shape item: if the protocol cannot name a fill's prop path from the layer, push the joystick half
  and report the gap to the architect
