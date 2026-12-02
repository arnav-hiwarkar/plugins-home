---
name: ci-and-releases
description: "Big tests and gates run on GitHub CI on the arnav-hiwarkar forks, targeted jobs only; the Mac runs lean scoped checks; releases and tags need the owner"
metadata:
  type: feedback
---

Full suites, other OSes and gates run on GitHub Actions on the arnav-hiwarkar forks (`run-gate.yml`), never on the
Mac. The Mac runs fmt, clippy and filtered tests for the touched crates. Never a full EffectCraft CI run. Release
builds, tags and enabling new workflows need the owner's explicit approval at the time.

**Why:** owner, 2026-11-13 ("CI releases last, with permission") and 2026-11-24 ("none of the big tests and gates
and ci run on my mac ... monitor them"). Run-1129 recorded a failed run as green; the retro requires a run id at the
exact SHA.

**How to apply:** read results with the `ci-triage` agent or `gh run view --repo ... --log-failed`; check the
runner's clippy is newer than the Mac's; run scripts with `CI=true` locally first when a job depends on it.
See [[never-touch-storytold]].
