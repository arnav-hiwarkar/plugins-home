---
name: ci-releases-last-with-permission
description: "Plugin beta — do all building/fixing first; big commands and CI release builds on GitHub forks only at the very end, after asking the user"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 328ae242-9e1b-41af-92a5-9a2bcd06905e
  modified: 2026-11-13T14:31:18.430Z
---

Finish all implementation, fixes and verification first; run heavy commands (release builds, full suites) only at the end. Cross-platform releases (mac/linux/windows) via GitHub Actions on the user's forks are allowed only once everything is done AND the user grants permission at that time.

**Why:** user asked (2026-11-13) for senior-engineer process: simple, straightforward work, big commands later; earlier hard rule was "no CI, no releases".
Update 2026-11-13: user approved GitHub Actions on the private *-plugin-beta forks for builds/tests (fast, parallel, artifacts); don't build locally on the Mac. Releases/tags still need separate approval.

**How to apply:** never enable Actions or create releases mid-work; when ready, ask explicitly before turning on CI/releases.
