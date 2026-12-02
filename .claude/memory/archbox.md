---
name: archbox
description: "archbox is the owner's Linux box: 8 cores, 7 GB RAM, Forgejo host, catalogue key; reach it via T3 delegate_task or ssh; sync through Forgejo, never rsync of repos"
metadata:
  type: reference
---

archbox (`ssh archbox`; Forgejo on it at `forgejo:` port 2222) has the same workspace at
`~/Projects/artCraft/plugins`. It has 8 cores and 7 GB RAM: one build at a time, no full app builds. The catalogue
signing key lives only there (`~/.config/craft/catalogue.key`, owner use only).

**Why:** owner, 2026-11-27: "it has forgejo connections and all, cant you just push and pull" after rsync copies were
interrupted twice.

**How to apply:** move work between machines by pushing branches to Forgejo/GitHub and pulling, never rsync or scp of
repos (docs are fine). Run agents there with T3 `delegate_task` using archbox's `environmentId` from
`t3_environment_links`. Per-machine caps go in `.claude/ws.local.env`. See [[workspace-layout]].
