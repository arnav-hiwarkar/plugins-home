---
name: workspace-layout
description: "Since 2026-12-02 all plugin work happens in ~/Projects/artCraft/plugins (Mac and archbox); ~/Projects/plugins is the old copy, kept as history"
metadata:
  type: project
---

On 2026-12-02 the owner had the workspace rebuilt at `~/Projects/artCraft/plugins` on both machines: the
`plugins-home` repo with the 15 product repos cloned inside, agent setup in `.claude/`, committed memory, and the
Rust `ws` tool (ADR 0001). The old `~/Projects/plugins` folders still hold run-1129's worktrees and logs (`wt/`);
treat them as read-only history and do not work there.

**Why:** the owner wanted one proper project that learns from its failures, on the claude-ws pattern.

**How to apply:** start sessions from `~/Projects/artCraft/plugins`; work only in `wt/` task worktrees. Salvaged
unpushed work from the old folder is in `docs/salvage/` and on local branches noted in STATUS.md.
See [[archbox]], [[run-1129-retro]].
