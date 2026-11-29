id / size / lane type: QW-ECDOCS / S / quick    deps: none    (BUGS EU-6, part)
repo(s) and base: ec, origin/plugins
goal: the plugin author and design docs name the kit repo and `craft-ext`, not craft-libs or removed tooling
design: none
owns: docs/plugin-{system,reference,gpu,helper}.md, plugins/README.md (the intro only)
reads: those files' stale lines (system.md:115,164; reference.md:1189; README.md:4); the root Cargo.toml kit pins
tests: none new; `every_rust_block` in xtask/tests/it/plugins.rs still passes
packages: xtask    filter: test(every_rust_block)
done when: `git grep -nE "craft-libs-plugin-beta|craft-libs .crates/plugin|xtask plugin" -- docs/plugin-*.md plugins`
  is empty and every changed sentence was checked against the code it names
not in scope: AGENTS.md (synced file), docs/plugin-build/**, cookbook code, plugin table rows (P1-README)
