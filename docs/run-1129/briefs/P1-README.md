id / size / lane type: P1-README / S / quick    deps: QW-ECDOCS, P1-RIG, P1-PALETTE, every PE-* that has landed
repo(s) and base: ec, origin/plugins
goal: plugins/README.md lists every reference plugin with what it does and which test proves it
design: ../designs/P1-ENTRIES.md
owns: plugins/README.md
reads: each new plugins/<name>/README.md and plugin.json; xtask/src/readmes.rs (no repeated `##` heading)
tests: none new; `cargo xtask readmes` passes
packages: xtask    filter: test(readmes)
done when: every folder in plugins/ with a plugin.json has one table row and `readmes` passes
not in scope: plugin code, author docs
