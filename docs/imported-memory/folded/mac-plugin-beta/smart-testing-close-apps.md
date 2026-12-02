---
name: smart-testing-close-apps
description: Owner wants tests chosen deliberately, the app closed after each manual check, concise code, and lessons carried between agents
metadata:
  type: feedback
---

On 2026-11-22, during the third pluginkit build, the owner asked that tests and processes be "well thought out", that EffectCraft app testing be scoped to what is needed and the app closed once that part is done, that code be concise and smart, and that the work learn from its own testing and implementation to get better and faster.

**Why:** earlier runs left an app running and spent time on broad checks; the owner wants deliberate, cheap verification and visible learning.

**How to apply:** pick the cheapest check that could fail the claim (unit test, then probe plugin, then CLI, then the real app). Launch the app only for what only it can show, with the steps decided first, and stop it afterwards; confirm with `pgrep`. Never stop the owner's own demo app. Keep a lessons file for agents (`pluginkit/LESSONS.md`) and fold each wave's lessons into it. My interpretation: this applies to every delegated agent's brief too. See [[cheap-agents-for-easy-work]] and [[pluginkit-current-system]].
