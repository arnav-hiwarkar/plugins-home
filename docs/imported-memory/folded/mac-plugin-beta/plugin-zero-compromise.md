---
name: plugin-zero-compromise
description: Owner's 2026-11-18 rules for the plugin system — no deferrals, full app capability, functionality over security with enforced permissions plus third-party disclaimers; instructions persisted in repo
metadata:
  type: feedback
---

Build the plugin system with zero capability compromise and no deferred features: plugins can do anything the app's MCP/CLI can (windows, docking, menus, behaviour changes); if something can't be built now, fix the blocker and build it. Security: as good as reasonably possible, permissions enforced, but functionality and ease of use win; untrackable malicious third-party behaviour is handled by warning the user (third-party, not our responsibility), not by withholding capability. Replace all existing plugin systems. Order: common architecture → EffectCraft, PhotoCraft, FigCraft → FilmCraft and the rest; prove with flagship replicas of big AE/PS/Figma plugins. Architecture/plan with Opus 5.5 high review loops first, explain deeply to the owner, then build in parallel workstreams (app+adapters, common, SDK/commands, flagships).

**Why:** owner said so explicitly 2026-11-18 and asked that all instructions be remembered in the repo.

**How to apply:** full instructions live in craft-extensions `docs/plugins/beta-only/owner-instructions.md` (beta-only; strip paths in `UPSTREAM-EXCLUDE.txt` before upstream merges). Treat "deferred/later" items in older plans as in scope. See [[plugin-architecture-plan]], [[zero-comments-code-as-proof]], [[plugin-beta-ci]].

Also (2026-11-18): during architecture and design loops, work autonomously. Use as many agents as needed, make senior-level decisions, and don't ask the owner until the design plans are done.

Owner answers and build mandate (2026-11-19):
- Web panels dock by default.
- Photoshop and After Effects plugin hosts are built fully now, beta only; no public release until the owner sorts licensing.
- Hardware tests run on the Mac only, targeted; full cross-platform CI runs at the very end.
- Port many popular Photoshop and After Effects plugins as proof, measured ourselves.
- The build is fully autonomous to completion.
- Models: coders on Opus 5.5 medium; planning and reviews on Opus 5.5 high; Sol 6.2 high sparingly for second opinions, since its usage is limited.
- No big local commands (no cargo build, no big git); only scoped checks.
- Process feedback (2026-11-19): the owner said not to run too many things at once or make the process clunky; reviews everywhere slow development. Keep it lean: S tasks have no review; M/L get one review and at most one fix; plans only for L; about 4 tasks in parallel.
- Scope feedback (2026-11-20): the owner found the 388-task v3 plan overcomplicated and too slow ("days"). Design review loops only add scope, so cut aggressively: extend working code, one mechanism per need, and drop infrastructure that doesn't change plugin capability or speed. The build follows build/lean-plan.md (about 50 tasks, depth 8).
