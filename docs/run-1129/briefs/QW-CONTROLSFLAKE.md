id / size / lane type: QW-CONTROLSFLAKE / S / quick    deps: S-ECADAPT    (board Later: load flake)
repo(s) and base: ec, origin/plugins
goal: the queued-press controls test waits on the plugin's waker, not on 2 ms polls, and passes under load
design: none
owns: crates/plugin/tests/it/controls.rs
reads: controls.rs `pump`; panels.rs `Panels::set_waker`, `idle`; tests/it/panels.rs waits
tests: keep `a_queued_press_stops_when_its_effect_is_removed_or_another_edit_lands_while_it_runs` and
  `plugin_press_runs_without_the_app_window_in_one_undo_step`
packages: effectcraft-plugin    filter: test(press)
done when: `pump` blocks on a channel the waker feeds (one generous bound that only fails), no sleep is left in the
  file, and the tests pass three times while another build runs
not in scope: panels.rs behaviour (a failure that is not timing goes to the architect), other polling tests
