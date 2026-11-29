id / size / lane type: QW-PROPRANGE / S / quick    deps: QW-SCHEMAPRESET (in integ), QW-FAKECOLOR    (board Later)
repo(s) and base: kit, origin/run/integ (origin/plugins once it holds QW-SCHEMAPRESET)
goal: a document schema says a number prop's limits, and an effect's params carry theirs
design: none
owns: crates/plugin-sdk/src/doc_core.rs, crates/plugin-sdk/src/doc_core/motion.rs,
  crates/plugin-host/src/doc_check.rs
reads: `PropSpec`; motion.rs `effect_props`, `param_type`; wire.rs `ParamKind` ranges and `Param::fit`; how
  `effectcraft/crates/engine/src/docs/edit.rs` treats an out-of-range `Set` (clamp or refuse)
tests: `an_effect_prop_carries_its_params_limits`, `a_set_outside_a_props_limits_is_handled_as_the_app_does_it`
packages: craft-plugin craft-plugin-host    filter: test(doc)
done when: `PropSpec.range` is `#[serde(default)]` and additive, `doc_check` does what the app does, and an old
  schema without ranges is read as before
not in scope: EffectCraft's schema, FakeDoc storage, UI sliders
