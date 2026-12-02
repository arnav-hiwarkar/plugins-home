---
name: pluginkit-two-repos
description: "Owner's repo layout for pluginkit work (2026-11-24) — two main repos, EC fork and craft-libs fork, both on GitHub and Forgejo; shared code in craft-libs first"
metadata:
  node_type: memory
  type: project
  originSessionId: 5b2ab796-37b7-4447-be76-3bb6052ac610
  modified: 2026-11-24T07:28:22.789Z
---

The owner said (2026-11-24): "keep most of the things on 2 main repos, an ec fork where we're working on our plugins and then a craft libs and also then other repos on my github and forgejo ... keep everything simple and working ... very maintainable, fluid and scalable".

- EffectCraft fork: `pluginkit/effectcraft`, branch `pluginkit`, remotes github arnav-hiwarkar/effectcraft-pluginkit and forgejo ash/effectcraft-pluginkit.
- craft-libs fork: `pluginkit/craft-libs` (worktree of `plugin-beta/craft-libs`), branch `pluginkit` from storytold/craft-libs main 249a41bd, remotes github arnav-hiwarkar/craft-libs-plugin-beta and forgejo ash/craft-libs-plugin-beta. All 30 workflows on that GitHub fork are disabled.
- Any other repo: arnav-hiwarkar GitHub and Forgejo only, never storytold.

**Why:** the owner wants shared plugin code in common libraries every Craft app can use, with thin per-app adapters.

**How to apply:** put each piece at the lowest shared layer (craft-libs first), move code once as a pure move, record the layout in `pluginkit/AGENT-RULES.md` (Repositories section). See [[never-touch-storytold]], [[pluginkit-current-system]].
