id / size / lane type: QW-SYMLINK / S / quick    deps: QW-QUARANTINE (same file)    (BUGS ST-10, S1)
repo(s) and base: kit, origin/plugins
goal: a bundle holding a symlink or special file is refused instead of installed with that entry ignored
design: none
owns: crates/ext-store/src/registry.rs, crates/ext-store/src/registry/tests.rs
reads: registry.rs `list_files`, `read_files`, `copy_dir`, `copy_bundle_files`, `sync_tree`; package.rs zip check
tests: `a_bundle_with_a_symlink_is_refused_with_its_path` (fails first), on unix
packages: craft-ext-store craft-ext-cli    filter: package(craft-ext-store) | test(install)
done when: digest and copy report the path of any entry that is neither file nor folder, and a grep for symlinked
  bundles in kit and EffectCraft tests (and `craft-ext dev`) is in the report
not in scope: native lease paths, data-only LUT readers, ext-market
