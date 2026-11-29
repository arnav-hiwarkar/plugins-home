# QW-STORECORRUPT (ST-2, S1): a corrupt `store.json` is an error, not an empty store
REPO kit. BASE kit `plugins` after the break (else `run/api3-land`). Mac.
FILES `crates/ext-store/src/registry.rs:631-633` (`fn snapshot`, `unwrap_or_else(|_| Store::fresh())`) and its 9 callers in the same file: use `self.read_store()?` and return `BundleError`; callers that return a plain value today return `Result` (grep callers in ext-manager, cli, plugin-host `lifecycle`, launcher, ec `plugin_store.rs` and name the ones in other repos in the report).
TEST `a_corrupt_store_file_is_an_error_not_an_empty_store` (write `{` to `store.json`, the public list call returns `Err`, and nothing is retired or rewritten).
GATE ext-store, ext-manager, cli, plugin-host: check, clippy, fmt; nextest on ext-store and `lifecycle`.
