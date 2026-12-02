---
name: retro-lessons-as-checks
description: "Lessons written as prose were repeated in run-1129; each lesson needs a mechanical check, and run-only rules must not silently suspend them"
metadata:
  type: feedback
---

Every LESSONS row needs a mechanical check (guard hook, gate, validator, board field) or a stated reason none is
possible. A run spec that suspends a RULES item must name it and give the reason.

**Why:** run-1129 repeated ten lessons already in LESSONS.md (shared target dirs, no app proof, too many agents,
polling monitors, shell tooling, whole-workspace CI), mostly because its run-only rules suspended the guards without
saying why (retro, "Lessons we already knew and repeated").

**How to apply:** /retro picks the lightest fix that will hold and escalates repeats; guard checks live in
`tools/ws/src/guard.rs` with tests. See [[run-1129-retro]], [[zero-comments-code-as-proof]].
