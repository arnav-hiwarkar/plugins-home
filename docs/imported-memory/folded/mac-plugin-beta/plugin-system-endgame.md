---
name: plugin-system-endgame
description: "Owner's rule (2026-11-24) — one plugin system for all ArtCraft apps later, replacing every current one; now finish EffectCraft plugins first, distribution after; keep learning notes"
metadata:
  node_type: memory
  type: project
  originSessionId: 5b2ab796-37b7-4447-be76-3bb6052ac610
  modified: 2026-11-24T11:25:22.988Z
---

The owner said (2026-11-24): "we have to later on make a system for the entire plugins in artcraft apps, and completely replace all other current implementations, but for now we'll first do and learn a lot and finish the first implementation of the effectcraft plugins, once we get plugins to work we'll work on the distribution as well. but first, we need to get the plugins and effectcraft to work functionally till the levels i want."

Order of work:
1. Now: make EffectCraft plugins work fully, to the owner's level. Learn and write it down.
2. Then: distribution (packaging, installing, updates, catalogue).
3. Later: one plugin system for every ArtCraft app (VectorCraft, PhotoCraft and the rest), replacing their current plugin systems entirely (VectorCraft and PhotoCraft each ship their own upstream wasmi plugin crates today).

**Why:** learn on one app before generalising; avoid building a cross-app system on unproven ideas.

**How to apply:** do not start a second-app adapter or replacement until the owner says EffectCraft is done (they chose "hold" on 2026-11-24). Keep the shared pieces in craft-libs and the adapter contract small so the later replacement is mostly adapters. Keep the playbook and adapting notes current as we learn (`pluginkit/effectcraft/docs/plugin-build/playbook.md`, craft-libs `crates/plugin-host/ADAPTING.md`). See [[pluginkit-two-repos]], [[pluginkit-current-system]].
