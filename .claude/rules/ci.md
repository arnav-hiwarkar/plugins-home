---
paths:
  - "**/.github/**"
  - "**/.forgejo/**"
  - "**/xtask/**"
---

# CI and gates

- Never edit `nightly-sign.yml`, `release.yml` or anything holding signing material. Never touch secrets or variables.
- Targeted jobs only (RULES 18); never a full upstream EffectCraft CI run. Upstream workflows that call storytold or
  outside services stay disabled on the forks (GitHub settings, not file edits).
- Required jobs never retry. A flake gets a QUARANTINE.md row (test id, signature, origin SHA, runner, owner,
  expiry); quarantined tests still run in a non-required job, and a new signature blocks.
- A job whose computed scope is empty fails; a cancelled job or one that ran 0 tests is not a pass.
- GPU suites set `EFFECTCRAFT_REQUIRE_GPU=1` so a runner without a GPU fails instead of skipping.
- Keep `cancel-in-progress` off for `plugins`. Commit-message job selection is replaced by `xtask ci --affected`.
- Cache keys: no workspace-crate caching; a reviewed prefix-key epoch; one shared key per scope; seed from a
  build-only job on `plugins`.
- CI glue is Rust (`xtask`, `craft-ext`). A shell or Python step you touch gets ported, not extended.
