# QW-ENABLE (ST-9, S1): `craft-ext enable` approves the digest the person saw
REPO kit. BASE kit `plugins` after the break (else `run/api3-land`). Mac.
FILES `crates/cli/src/store.rs:96-100` (`["enable", id]`): require `--digest <hex>` and call `Registry::approve_digest`; a bundle with only a native build also needs `--full-access` and goes through `approve_choosing(.., true)`, else it is refused with a line naming the flag. `list` prints each bundle's digest so the person can pass it. Help text in `crates/cli/src/main.rs`.
TEST `enable_refuses_a_bundle_whose_files_changed_since_listing`, `enable_refuses_a_native_only_bundle_without_full_access` (in the existing `store.rs` test module).
GATE cli: check, clippy, fmt, nextest `store`.
