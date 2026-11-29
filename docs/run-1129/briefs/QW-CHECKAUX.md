id / size / lane type: QW-CHECKAUX / M / normal    deps: none    (BUGS CLI-4, part)
repo(s) and base: kit, origin/plugins
goal: a `craft-ext check` fixture can give depth and normal planes, so an effect that reads them is checked
design: none
owns: crates/cli/src/fixture.rs, crates/cli/src/check.rs, crates/cli/tests/it/main.rs
reads: fixture.rs (time, scale, masks, layer pictures); plugin-host testing.rs `Render::aux`, `AuxPlanes`
tests: `check_renders_a_fixture_with_depth_planes` (the frame differs from one with no planes),
  `a_fixture_plane_of_the_wrong_size_is_refused_with_its_name`
packages: craft-ext-cli    filter: test(fixture) | test(check)
done when: both tests pass and the author doc comment or help text names the new fixture keys
not in scope: finer-than-8-bit compare, check on native-only plugins, render/bench commands
