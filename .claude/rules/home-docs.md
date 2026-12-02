---
paths:
  - "*.md"
  - "docs/**"
---

# Home repo docs

- Status lives in files: STATUS.md gets one line when a branch lands or a decision is made. Run boards live in
  `docs/<run>/`. Generated tables (docs/repos.md, run headers) are never edited by hand or by regex.
- RULES.md changes only on the owner's word, with the date. Rule text the owner gave is quoted, not paraphrased.
- Plain words, short sentences, numbers with units and sources (commit, run id, file:line). Mark anything
  unverified. Never record "green" without the run id at that SHA.
- Unit ids and landing-log ids get distinct prefixes (U31 vs L31).
- No personal data, tokens or keys: the GitHub mirror of this repo is public.
