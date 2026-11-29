id / size / lane type: QW-QUARANTINE / S / quick    deps: none    (BUGS ST-6, S1)
repo(s) and base: kit, origin/plugins
goal: rolling back never runs a version this app quarantined, and approving one version keeps the others' quarantines
design: none
owns: crates/ext-store/src/registry.rs, crates/ext-store/src/registry/tests.rs
reads: registry.rs approval (`consents.insert` then `quarantined.retain`), `bind_apps`, `roll_back`, `recover`
tests: `rolling_back_onto_a_quarantined_version_leaves_the_app_where_it_is`,
  `approving_a_new_version_keeps_the_old_versions_quarantine` (both fail first)
packages: craft-ext-store    filter: test(quarantin) | test(roll)
done when: `bind_apps` skips an app whose target digest is quarantined, approval clears only the approved digest's
  record, re-approving that digest still clears it, and the existing registry tests pass
not in scope: the digest walker (QW-SYMLINK), manager UI, ext-market
