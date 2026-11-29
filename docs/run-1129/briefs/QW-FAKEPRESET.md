id / size / lane type: QW-FAKEPRESET / S / quick    deps: QW-SCHEMAPRESET (in integ), QW-FAKECOLOR    (board Later)
repo(s) and base: kit, origin/run/integ (origin/plugins once it holds QW-SCHEMAPRESET)
goal: writing a preset's name to an effect's apply property in `FakeDoc` sets that preset's params, as the app does
design: none
owns: crates/plugin-host/src/testing/doc.rs
reads: doc_core.rs `CatalogueItem.apply_prop`; ec `run/QW-PRESETVALUES` docs/edit.rs behaviour; testing/doc.rs
  `catalogue`, `create`, `Set`
tests: `writing_a_preset_name_to_an_effect_sets_its_params_in_one_undo_step`,
  `an_unknown_preset_name_changes_nothing_and_names_it`
packages: craft-plugin-host    filter: test(preset)
done when: a test lists preset values on the fake document, both creation-time and later writes apply them, and the
  tests pass
not in scope: preset files, the palette plugin, the app schema
