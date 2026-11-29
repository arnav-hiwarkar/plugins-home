# QW-MANAGERFETCH (ST-16): a package that fails to fetch says why on its card
REPO kit. BASE `run/integ` (has QW-STAGING in the same file). Mac. Not on QW-ST18IDS's lines (ids only).
FILES `crates/ext-manager/src/store.rs:191-200` (`package_file`: `self.catalogue.package_file(row).ok()?` drops the error): keep `Err(why)` per card id until the row's `file_sha256` changes, and pass it to the card as its problem text; a failed fetch is not retried every frame (same key as the cache). `model.rs` card gains the field if it has none.
TEST  `a_package_that_fails_to_fetch_says_why_on_its_card` (fake catalogue returns `Err`: the card shows the reason, the backend was asked once over two refreshes), `a_new_file_sha_retries_the_fetch`.
GATE  ext-manager: check, clippy, fmt, nextest `store|model`.
