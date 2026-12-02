---
name: platform-build-program
description: "Approved plugin platform build (2026-11-20): linear phases, Opus 5.5 high implementer + 2 Opus reviewers per slice, PRs into fork `platform` branches; program state file location"
metadata:
  type: project
---

On 2026-11-20 the owner approved PLATFORM-SPEC.md and asked for implementation phase by phase, linearly. Each slice gets one Opus 5.5 high implementer and two Opus 5.5 high reviewers, plus a simplification pass after each phase. App defects found along the way are logged in a separate doc. The owner also wants big proof plugins to test at the end.

**Why:** the owner's explicit build mandate. Older lean-plan and beta-branch instructions are superseded for this build.

**How to apply:** standing orders and live status are in `docs/plugin-platform-design/build/PROGRAM.md` (workspace /Users/ash/Projects/plugin-beta). The issues log is `build/app-issues.md`. Read PROGRAM.md first on resume. The integration branch is `platform` in each fork, starting at the baseline pins. Never storytold. See [[plugin-beta-ci]], [[never-touch-storytold]], [[zero-comments-code-as-proof]].

Owner update (2026-11-21):
- Parallel slices are fine when unrelated.
- No CI on PRs; one Linux CI run per phase end, then a review and improvement pass.
- Every phase needs a runnable, showable demo building to an MVP (end of phase 3: plugin panel plus undoable edit in both apps).
- Every brief carries the recurring-findings checklist: silent passes, panics, exact boundaries, disabled paths, duplication.
- One reviewer for small slices, two for risky ones.
