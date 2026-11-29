# QW-STAGING (ST-7, S2): rollback cache keeps stage in their own file
REPO kit. BASE kit `plugins` after the break (else `run/api3-land`). Mac.
FILES `crates/ext-manager/src/store.rs:233-239` (`keep`): stage with `tempfile::NamedTempFile::new_in(dir)` (already an optional dep under the `store` feature) and `persist` onto `dest`, instead of the fixed `dest.with_extension("part")`. Uninstall's cache cleanup (same file) removes only `<version>.craftplugin`, never a staging file.
TEST `a_keep_never_writes_over_another_keeps_staging_file` (plant a file at the old `.part` path, call `keep`, the planted bytes are unchanged and `dest` holds the new archive).
GATE ext-manager: check, clippy, fmt, nextest `store`.
