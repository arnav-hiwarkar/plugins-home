---
name: kit-build-paused
description: Plugin kit build (2026-11-27/28) paused by owner; resume from craft-extensions docs/kit/STATUS.md on branch kit
metadata:
  node_type: memory
  type: project
  originSessionId: e1ff60be-d392-4350-8c1f-a3227f97c217
  modified: 2026-11-28T04:25:04.121Z
---

The plugin kit build (kit moved into craft-extensions, EffectCraft rejoined onto upstream, helper, immutable store, manager, launcher tab, author CLI, measurement) was paused by the owner on 2026-11-28 10:30 IST.

**Why:** owner wanted a break and a full status review before deciding how to proceed.

**How to apply:** start from `docs/kit/STATUS.md` on craft-extensions-plugin-beta branch `kit` (also `build-1127/STATUS.md` on archbox). It lists landed heads, unfinished branches with next steps, measured performance, the ranked backlog and owner decisions. Process rules live in `docs/kit/BUILD.md` (rule 20: never run a full EffectCraft CI; targeted jobs only). Start no new units until the owner says how to proceed. See [[archbox-via-forgejo]] and [[pluginkit-current-system]].
