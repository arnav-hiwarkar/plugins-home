# Architecture

A shared kit (`craft-extensions`) runs sandboxed plugins; each app adds a thin adapter. EffectCraft is the only app
wired to it. Each layer calls only the one below it. Designs: [D-SUITE](reference/designs/D-SUITE.md) (one system
for eleven apps), [ROADMAP](ROADMAP.md) (phases).

| Layer | Crates and repo | Role |
|---|---|---|
| Distribution | `craft-plugins`: `dist/index.json` + `.sig`, `packages/` | Signed catalogue apps read from GitHub `main`; one Ed25519 key; 30-day expiry |
| Store | kit `craft-ext-core`, `ext-market`, `ext-store`, `ext-manager` | Verify the index, pin and download packages, registry, per-app approval by digest, revocation, manager UI |
| Tools | kit `crates/cli` (`craft-ext`) | `new` (6 templates), `build`, `pack`, `check`, `render --compare`, `bench`, `dev`, `pin`, `store` |
| App | ec `apps/effectcraft`, `ui-egui`, engine `Session`, `render`; the launcher | Holds plugins per Session; keys frames with its own layer cache key |
| App adapter | ec `crates/plugin` (~4,400 lines), `engine/src/docs*.rs`, `gate/census.tsv` | `Lifecycle<Ec>`; implements `CoreHost`, `DocHost` (`SessionHost`), `RasterHost` (`RenderHost`), `TimeReadsHost`, `SceneHost` |
| Adapter kit | kit `craft-plugin-adapter` | `AccessTable`, `SavedRefs`, `Guarded`, `DataBag`, `Slots`, `UndoGroup`, the 7-case conformance suite |
| Host runtime | kit `craft-plugin-host` | Load, lanes and `AppQueue`, tickets, `doc_check`, the host-call gate, failure memo, cache, images, journal, kernels |
| GPU and UI | kit `craft-plugin-wgpu`, `craft-plugin-ui` | GPU passes with a naga loop guard; retained panels, forms, overlays |
| Isolation | Wasmtime in process; `craft-plugin-helper` out of process | Wasm: memory and epoch limits. Native: Unix socket, Landlock + seccomp on Linux, sandbox-exec on macOS, nothing on Windows |
| SDK | kit `craft-plugin` (wire API 3, `Reads`, `AppCap`, `doc_core`, `motion`) | C ABI and JSON wire; what authors build against |
| Plugins | ec `plugins/*` (17 workspaces, all API 3) | Effects, panels, tools, commands, tasks, hooks |

## One render call

1. The ec renderer asks `DynamicEffect` for a frame.
2. `Placed::to_wire` converts params; a File param's file is read and SHA-256'd on every call.
3. The kit hashes a failure memo, serialises the call to JSON, runs the guest per band or pass.
4. The kit checks each host read against the effect's declared `Reads`, then calls ec's `RenderHost`.
5. A `cx.file` read reaches `RenderHost::file`, a plain `std::fs::read`.
6. ec caches the frame under its layer key, which includes each File param's size and mtime (`FileStamp`).

## Known holes and dead ends (fix before building on them)

- **File read hole (S1-S3, confirmed by test).** A plugin with only `document.write` plants a File param path
  through `DocEdit::Set`; `RenderHost::file` then reads any file. A FIFO blocks the render. Fix: goals step 2.
- **`RasterHost::read_key` is dead API**: every host returns 0; the kit's `cache_key` is called only by its own
  test. The ec layer key does re-key on a File change (size + mtime), but a same-size write with a preserved mtime
  would not. Owner decision pending: remove it, with conformance `declared_reads` as the contract.
- **Catalogue tooling.** Only `catalogue resign` on `wip/catalogue-tool` (68091d8) is safe; `store index build`
  writes the unix time as the serial and would raise the serial floor in every app for good. The 30-day expiry is
  hard-coded.
- **CI.** EffectCraft's cryptomatte pair fails on Linux and Metal; an EXR test races under CPU contention; GPU tests
  used to skip silently. Warm caches still recompile (checkout resets mtimes; scoped jobs resolve features
  differently).

## Branches and pins

- In every `plugins-*` repo: `main` = upstream, fast-forward only; `plugins` = integrated work; `wip/<name>`
  unfinished; `archive/<name>` frozen. `run/*` and `integ/*` are run-1129 leftovers awaiting an owner audit.
- EffectCraft and the launcher pin the kit by exact `rev`, checked by `craft-ext pin --check`. Kit commits that
  EffectCraft pins must be on GitHub. No kit feature is done until EffectCraft uses it.
- CI: `.github/workflows/run-gate.yml` Tier 1 (scoped), Tier 2 (full on `integ/**` and `plugins`), Tier 3 (Mac).
