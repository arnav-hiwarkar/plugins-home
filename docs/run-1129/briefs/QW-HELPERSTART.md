id / size / lane type: QW-HELPERSTART / S / quick    deps: none    (BUGS RT-3, S3)
repo(s) and base: kit, origin/plugins
goal: a native helper that never finishes starting fails the load at a deadline instead of blocking the caller
design: none
owns: crates/plugin-helper/src/launch.rs, crates/plugin-host/src/runtime/helper.rs,
  crates/plugin-helper/tests/it/main.rs
reads: launch.rs `spawn` (`answer.recv()`); runtime/helper.rs call site and its `Limits`
tests: `a_helper_start_that_hangs_fails_at_its_deadline` (unix `pre_exec` that waits on a pipe the test releases
  after the error returns, so no wall-clock assertion; `// SAFETY:` on the unsafe block; fails first by hanging)
packages: craft-plugin-helper craft-plugin-host    filter: test(helper)
done when: `spawn` takes a deadline, a child that arrives late is killed by the spawner thread, and later starts
  fail at their deadline rather than queue for ever
not in scope: sandbox, native lanes (wip/native), CRAFT_PLUGIN_HELPER
