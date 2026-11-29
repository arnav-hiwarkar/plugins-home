id / size / lane type: QW-CRYPTO / S / quick    deps: S-ECADAPT-REG    (board Blockers; Mac only, Metal)
repo(s) and base: ec, origin/plugins
goal: the two cryptomatte GPU upload tests pass, or the upload count they check is shown to be right as it is
design: none
owns: crates/gpu/src/tests/fx_depth.rs, crates/gpu/src/fx_depth.rs, the upload counter in crates/gpu/src/context.rs
reads: tests/fx_depth.rs `crypto_direct` and the two tests; `counters().uploads` and who increments it
tests: `cryptomatte_full_resolution_uploads_only_the_matte_and_is_bit_identical` and
  `cryptomatte_half_resolution_uploads_the_filtered_matte` fail first on base
packages: effectcraft-gpu    filter: package(effectcraft-gpu)
done when: all of effectcraft-gpu passes on the Mac and the report names the extra upload; never loosen `uploads == 1`
  without naming the upload and why it is correct
not in scope: other GPU tests, render crate. Pre-existing upstream failure: two attempts, then park
