---
name: plugin-ui2-programme
description: Plugin UI 2 (2026-11-27) redesign of plugin UI for many apps and framework change; stopped by the owner with WIP on pk branches; resume from PROGRAM-UI2.md Status
metadata:
  type: project
---

On 2026-11-27 the owner asked for a redesign of the pluginkit plugin UI. The goals: shareable across ArtCraft apps, stable when the craft UI framework changes, simpler and faster, with the open UI bugs fixed. The plan and its decisions are in `/Users/ash/Projects/plugin-beta/pluginkit/PROGRAM-UI2.md`, and the trail is `pluginkit/ui2-decisions.tsv`.

Phase 0 bug fixes were merged and pushed. Then the owner said "stop all work and save details". The three foundation units (ui2-reply, ui2-surfaces, ui2-framework) were left as WIP commits on `pk/*` branches on both forks. They are unreviewed and need a rebase onto `pluginkit`.

**Why:** the next session must resume from the saved state, not restart the study.

**How to apply:** when the owner resumes plugin UI work, read the Status section of PROGRAM-UI2.md first. Check CI run 45960499572, then verify and merge in the order it gives. See [[pluginkit-current-system]], [[pluginkit-two-repos]] and [[cheap-agents-for-easy-work]].
