---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Rust (RULES 11-17)

- Model the data first: name the type or state machine the change turns on; make wrong states unrepresentable;
  validate at the boundary only.
- No comments except `// SAFETY:` (on every `unsafe` block) and rustdoc on public SDK items.
- Non-test code does not panic: no `unwrap`, `expect`, `panic!`, `unreachable!`, unchecked indexing on input.
- Fix lints; never `#[allow]` or `#[expect]` them away.
- Tests through the public surface, asserting relations, not timings or sleeps. GPU and helper tests run in
  single-thread nextest test groups. A bug fix adds a test that fails without it. Never weaken, ignore or delete a
  test to pass.
- Simplest design that works; delete before adding; no speculative options.
- Kit pins are exact `rev`s, checked by `craft-ext pin --check`. Never commit a `[patch]` or `--config patch` override.
- Plugin-reachable paths (anything a plugin's params, manifest or wire can name): open with no-follow and
  non-blocking flags, require a regular file, cap the size, confine to the project folder, and test each refusal.
- Checks while working: `cargo check -p <c> --all-targets`, `cargo clippy -p <c> --all-targets -- -D warnings`,
  `cargo nextest run -p <c> <filter>`, `cargo fmt --all --check`. Never whole-workspace tests on the Mac.
