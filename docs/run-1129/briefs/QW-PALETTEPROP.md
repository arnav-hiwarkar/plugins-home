id / size / lane type: QW-PALETTEPROP / S / quick    deps: QW-SCHEMAPRESET, P1-PALETTE, S-ECADAPT-REG, DOC-TEXT
repo(s) and base: ec, origin/plugins (pin at or past QW-SCHEMAPRESET)
goal: EffectCraft's catalogue names the apply property, and the palette reads it instead of keeping its own constant
design: ../designs/L-ITEMS.md ("Not L")
owns: crates/engine/src/docs.rs (`catalogue`), crates/engine/src/tests/docs.rs, plugins/palette/src/**
reads: docs.rs `catalogue` and `APPLY_PRESET`; kit `CatalogueItem.apply_prop`; palette run.rs and items.rs
tests: `a_single_effect_preset_in_the_catalogue_names_its_apply_prop` (engine),
  `the_palette_applies_a_preset_through_the_catalogues_property` (palette, fake catalogue with another name)
packages: effectcraft-engine effectcraft-plugin    filter: test(catalogue) | test(every_reference_plugin)
done when: both pass and no string "apply_preset" is left under plugins/palette
not in scope: preset values (QW-PRESETVALUES), the kit
