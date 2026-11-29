id / size / lane type: QW-EMBERFLAKE / S / quick    deps: none    (board Later: load flake)
repo(s) and base: ec, origin/plugins
goal: ember's cold/in-order/again native test passes under a fully loaded Mac because it asserts relations only
design: none
owns: plugins/ember/tests/host.rs, plugins/ember/examples/harness/mod.rs
reads: both files; kit plugin-host testing.rs `TestPlugin::load` and plugin.rs `Limits` (2 s interactive, 60 s work)
tests: keep `a_frame_is_identical_cold_in_order_and_again_natively`; first reproduce the failure while another build
  runs and put the failing message in the report
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the cause is named and removed, the test passes three times under load with
  `--manifest-path plugins/ember/Cargo.toml`, and no sleep, retry or weaker assertion was added
not in scope: Ember's sim or look, kit code. If the cause is the test host's limits, stop and report: a kit unit
