# QW-PINCHECK (CLI-7): `craft-ext pin` reports a manifest it cannot read
REPO kit. BASE kit `plugins` after the break (else `run/api3-land`). Mac.
FILES `crates/cli/src/pin.rs:40` (`pins`) and `:94` (rewrite): `let Ok(doc) = .. else { continue }` becomes a problem `"{path}: not valid TOML: {error}"` (`pins`) and an error (rewrite). EffectCraft's `xtask/templates/Cargo.toml` is gone, so nothing in ec, the kit or the launcher should trip it; run `craft-ext pin --check` on all three and say so.
TEST `pin_check_names_an_unreadable_manifest` (temp tree with one valid and one broken `Cargo.toml`: `--check` fails and names the broken path).
GATE cli: check, clippy, fmt, nextest `pin`.
