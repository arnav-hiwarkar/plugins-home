---
name: zero-comments-code-as-proof
description: "No code comments; names, types, small functions and deterministic checks carry the meaning; lessons become checks"
metadata:
  type: feedback
---

Write no code comments, except `// SAFETY:` on unsafe blocks and rustdoc on public SDK items (RULES 14). Let names,
types, small functions and tests carry the meaning; prefer APIs that remove nuanced decisions from callers. Back
rules with deterministic checks that fail, and encode learned practice where agents read it.

**Why:** owner, 2026-11-17: "dont use comments, try to use the code as the proof ... get it to 0".

**How to apply:** strip `//` comments from code you write or edit; turn a repeated lesson into a check (guard hook,
lint, test) via /retro rather than prose alone. See [[retro-lessons-as-checks]].
