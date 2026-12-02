---
name: archbox-via-forgejo
description: "Owner runs heavy studies/subagents on archbox (Linux box); sync repos there by pushing to Forgejo and cloning, not by scp/rsync of repos"
metadata:
  node_type: memory
  type: feedback
  originSessionId: e1ff60be-d392-4350-8c1f-a3227f97c217
  modified: 2026-11-27T11:21:09.537Z
---

When the owner says to run subagents "on archbox, not here", launch them with `delegate_task` using archbox's `environmentId` (from `t3_environment_links`). Get repos there by pushing local branches to the Forgejo forks (no force) and cloning on archbox from `forgejo:ash/<repo>.git`.

**Why:** on 2026-11-27 the owner interrupted my rsync and git-over-ssh copies twice and said "it has forgejo connections and all, cant you just push and pull". archbox's own `~/repos` clones are partial (promisor), so alternates to them break.

**How to apply:**
- The study workspace is `/home/ash/projects/plugin-beta/study-1127/`, with `git/` holding bare clones with `refs/up/main`, plus `work/`, `context/` and `out/`.
- Copy only docs with rsync.
- archbox has 8 cores and 7 GB RAM, so agents there do no full builds.

See [[cheap-agents-for-easy-work]] and [[never-touch-storytold]].
