id / size / lane type: PE-ECHO / M / normal    deps: I1e
repo(s) and base: ec, origin/plugins
goal: a new `echo` plugin makes N offset copies of the invoked layer, parented to one controller null, in one undo
  step (entry 9)
design: ../designs/P1-ENTRIES.md (row PE-ECHO)
owns: plugins/echo/** (new, with its own README.md)
reads: plugins/organiser (layout, pins); kit plugin-sdk `Invoke.selected`, doc_core.rs `DocOp::Duplicate`, motion.rs
  `new_layer` and `parent`; kit plugin-host testing/doc.rs (`duplicate` handles comps only: check layers first)
tests: `echo_makes_n_offset_copies_parented_to_one_controller_in_one_undo_step` (position and start time step per
  copy); `doc_check::check_edit` accepts the edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the test passes with `cargo nextest run --manifest-path plugins/echo/Cargo.toml` and the reference test
  loads the plugin
not in scope: plugins/README.md, app code. If FakeDoc cannot duplicate a layer, report it as a kit unit
