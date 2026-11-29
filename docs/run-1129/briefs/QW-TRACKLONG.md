id / size / lane type: QW-TRACKLONG / S / quick    deps: none    (ROADMAP B1 check)
repo(s) and base: ec, origin/plugins
goal: a test proves Tracker stores and reads back a 10,000-frame track
design: none
owns: plugins/tracker/src/tests.rs (plus a fix in plugins/tracker/src only if the test fails)
reads: tracker/src/track.rs `track`, `Track`; tests.rs; kit testing.rs `TestPlugin::frames`, `data`
tests: `a_ten_thousand_frame_track_is_stored_and_read_back` (10,000 small synthetic frames of a moving square, the
  stored track has 10,000 points, `Track::at` returns the last one at the last time)
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the test passes with `cargo nextest run --manifest-path plugins/tracker/Cargo.toml` in under the CI
  60 s slow-timeout (use a tiny frame and search 1)
not in scope: a new storage format, the panel, kit data caps
