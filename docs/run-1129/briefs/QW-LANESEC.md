id / size / lane type: QW-LANESEC / S / quick    deps: S-ECADAPT, I1e, S-ECADAPT-REG    (board Later: Lanes::busy)
repo(s) and base: ec, origin/plugins
goal: EffectCraft asks the kit lanes whether a key is waiting instead of tracking it a second time
design: none
owns: crates/plugin/src/panels.rs
reads: panels.rs `newest`, `posted`, `waiting`, the answer check that compares `order`; kit forward.rs `Lanes::busy`
tests: existing panels and controls tests; add `a_key_is_waiting_until_its_newest_post_is_answered` if none covers it
packages: effectcraft-plugin    filter: test(panels) | test(controls)
done when: `waiting` is `Lanes::busy`, `newest` is deleted if the order check no longer needs it (else the report says
  why it stays), and the tests pass
not in scope: kit code, task waiting (QW-TASKWAIT), panel behaviour changes
