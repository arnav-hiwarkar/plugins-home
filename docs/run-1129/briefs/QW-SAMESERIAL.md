id / size / lane type: QW-SAMESERIAL / S / quick    deps: none    (BUGS ST-5, S1)
repo(s) and base: kit, origin/plugins
goal: a different signed index under an already accepted serial is refused and the cache stays as it was
design: none
owns: crates/ext-market/src/lib.rs, crates/ext-market/src/tests.rs
reads: lib.rs `refresh`, `floor`, `cached`, `snapshot`, `MarketError`; ext-core signature.rs `open_index`
tests: `a_different_index_under_the_same_serial_is_refused_and_the_cache_kept` (fails first),
  `the_same_index_fetched_again_is_accepted`
packages: craft-ext-market craft-ext-manager craft-ext-cli    filter: package(craft-ext-market)
done when: both tests pass, the refusal is its own `MarketError` variant that `snapshot` never hides behind the
  cache, and every `match` on `MarketError` still compiles
not in scope: signing, keys, the catalogue repo, TUF roles
