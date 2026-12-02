# Goals

## The product

One plugin system for every Craft app: ours. The kit (`plugins-craft-extensions`, branch `plugins`) runs sandboxed
plugins (Wasm in process, native in a helper process) behind one host-call gate, with a thin adapter per app,
signed distribution through the `craft-plugins` catalogue, and one author toolchain (`craft-ext`). It replaces every
other plugin system in every Craft app (upstream EffectCraft's wasm loader and Plug-in Library, PhotoCraft,
VectorCraft, AniCraft and the rest), with no compatibility layer. EffectCraft first, then the other apps. The goal is
for authors to build the 100 major After Effects plugins in [AE-PLUGINS.md](AE-PLUGINS.md) on it.

## Where we stand (2026-12-02, after run-1129)

- Built and CI-tested across three repos: kit `68bd8c3`, EffectCraft `fd39adc29`, launcher `2be53f1`, all pinned
  at kit `85982bb`. Kit and launcher CI are green; EffectCraft's plugins gate has never been green.
- Nothing has been shown working in the windowed app. No roadmap phase exit is met.
- Confirmed hole: a plugin with only `document.write` can read any file through a File param, and hang the render
  on a FIFO.
- The signed catalogue (serial 3) expires 2026-12-28 05:34:59Z.

The full picture is the run-1129 retrospective: https://claude.ai/artifact/Bsou4wLjg68nNzZZvWqaTi

## Current milestone: make it true, then prove it

In order; each step has a closing gate, and no new capability starts before step 3 closes.

| # | Step | Closing gate |
|---|---|---|
| 0 | Owner re-signs the catalogue ([runbook](runbooks/catalogue-resign.md)) | Serial 4 verified; ec and launcher refresh show it. By 2026-12-21 |
| 1 | Make EffectCraft CI truthful: fix the cryptomatte pair, the EXR ordering race, `EFFECTCRAFT_REQUIRE_GPU=1`, QUARANTINE.md, the cache keys | Three consecutive green Tier 2 runs at exact SHAs |
| 2 | Close the file hole: require FilesRead for a File-param write, non-blocking no-follow regular-file reads, size cap, project-folder confinement, one digest per FileStamp | The S1/S2 closing tests pass in Tier 2 |
| 3 | In-app proof: `cargo xtask proof <id>` on one Mac proof lane; prove the 13 packaged plugins | 13/13 proofs with app SHA, kit pin, bundle digests, screenshots |
| 4 | Phase 1 closure: DOC-TEXT, PE-DATA, PE-TEXT, P1-RIG, RP4, the 14 P1 entries | ROADMAP §3 exits shown in the app |
| 5 | Freeze and publish API 3 (decide `read_key` and SAVEDID-K first) | Wire schema snapshot test in CI; API 3 tagged |
| 6 | Store publication: port `catalogue verify`/`resign` into `crates/cli`, daily expiry check | One API 3 plugin installs from the live catalogue |
| 7 | Native hardening before any non-dev native listing | S4-S8 closing tests pass; Wasm-only listings until then |
| 8-9 | Phases 2-4, then adoption by other apps (adapter ≤ 2,500 lines) | Each ROADMAP phase exit, in the app |

## Non-goals (until the owner says otherwise)

- Plugin network access. Native plugins for third parties. A second app's adapter before step 5.
- Compatibility with any old plugin system, or migrating old plugins.
- New SDK surface before what exists is proven in the app.
- Anything on `storytold/*`.

## Trade-off order

1. Correct: every permission enforced exactly as declared; no silent passes; no claim without evidence.
2. Proven in the real app, not only compiled.
3. Capability: never lose one the replaced system had; full capability, no deferrals (owner, 2026-11-18).
4. Simple: delete before adding; one mechanism per need.
5. Fast: measured, on a quiet machine, before and after.

Security is as good as reasonably possible with permissions enforced; past that, functionality and ease of use win
over extra restriction, with third-party risk handled by warnings (owner, 2026-11-18). The file hole is a broken
permission, so it is a correctness fix, not a trade-off.
