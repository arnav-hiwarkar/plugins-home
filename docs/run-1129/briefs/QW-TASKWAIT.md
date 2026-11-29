id / size / lane type: QW-TASKWAIT / S / quick    deps: S-ECADAPT, S-ECADAPT-REG    (BUGS EA-8 rest)
repo(s) and base: ec, origin/plugins
goal: `plugin.run` waiting for a task wakes when the task ends instead of polling every 2 ms
design: none
owns: crates/plugin/src/manage.rs (`wait_for_tasks` and its waker)
reads: manage.rs `wait_for_tasks`; panels.rs `Panels::set_waker`; kit forward.rs waker and plugin-host tasks.rs
tests: `waiting_for_a_task_returns_when_it_ends_and_at_its_timeout_when_it_does_not` (a held task the test releases;
  relations only)
packages: effectcraft-plugin    filter: test(waiting_for_a_task) | test(deadline)
done when: no `thread::sleep` is left in manage.rs and the existing plugin.run deadline tests pass
not in scope: engine commands, panels.rs queueing. If the kit offers no wake for a finished task, report it as a kit unit
