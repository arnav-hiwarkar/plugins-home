---
paths:
  - "craft-plugins/**"
  - "**/ext-core/**"
  - "**/ext-market/**"
  - "**/ext-store/**"
  - "**/crates/cli/src/**catalogue**"
  - "**/crates/cli/src/**store**"
---

# Catalogue and store

- Only the owner signs, on archbox, with `catalogue resign` from `wip/catalogue-tool` (68091d8) until it is ported
  to `plugins`. See docs/runbooks/catalogue-resign.md. Never read or move `~/.config/craft/catalogue.key`.
- Never publish an index built by `store index build`: its serial is the unix time and raises every app's serial
  floor for good.
- The serial only increases; an equal serial must be refused (ST-5). Expiry is 30 days, hard-coded in both builders.
- Apps read `dist/index.json` from GitHub `main` of arnav-hiwarkar/craft-plugins; push to both remotes.
- Store state is one atomically written file; bundles are immutable and named by digest.
