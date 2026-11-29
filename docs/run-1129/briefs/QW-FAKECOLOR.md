id / size / lane type: QW-FAKECOLOR / S / quick    deps: none    (board Later: kit test host)
repo(s) and base: kit, origin/plugins
goal: a plugin test can set and read back a colour param through `FakeDoc`
design: none
owns: crates/plugin-sdk/src/doc.rs, crates/plugin-sdk/src/doc_core/motion.rs,
  crates/plugin-host/src/testing/doc.rs
reads: doc.rs `DocValue`; motion.rs `value`, `motion_value`; testing/doc.rs `apply` (`Set`), `value`
tests: `a_color_param_set_through_the_document_is_read_back_as_a_color` (fails first: "the fake document keeps
  motion values only")
packages: craft-plugin craft-plugin-host    filter: test(color) | test(doc)
done when: the test passes, a colour round-trips as `Color` (not `Point`), and every `doc::DocValue` match in the kit,
  `effectcraft/crates` and `effectcraft/plugins` is listed in the report with whether it still compiles
not in scope: PropSpec limits (QW-PROPRANGE), presets (QW-FAKEPRESET), doc_core.rs
