id / size / lane type: PE-MOTION / M / normal    deps: I1e
repo(s) and base: ec, origin/plugins
goal: a new `motion-tools` plugin aligns and eases the invoked layers and keys, and applies expression presets, each
  action one undo step (entries 47, 48, 89)
design: ../designs/P1-ENTRIES.md (row PE-MOTION)
owns: plugins/motion-tools/** (new, with its own README.md)
reads: plugins/glide/src (key eases, `command_on`); kit plugin-sdk `Invoke` (selected, keys), motion.rs `set_keys`
  and EXPRESSION; kit plugin-host testing.rs `TestPlugin::run`
tests: `align_and_ease_on_the_invoked_layers_and_keys_is_one_undo_step`,
  `an_expression_preset_lands_on_every_selected_property`; `doc_check::check_edit` accepts every edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: both tests pass with `cargo nextest run --manifest-path plugins/motion-tools/Cargo.toml` and the reference
  test loads the plugin
not in scope: plugins/README.md, kit or app code, Glide's own curves
