# D-ARCH: kit/app boundary, toolchain, pins and landing order

Designer: D-ARCH, 2026-11-28. Read-only study of cx `origin/kit` a094990, ec `kit` 5b4ce23ce (seed), ec
`forgejo/kit-store2` e6939c218, `kit-prooffix` d1e999766, `kit-gpumeasure` 0d5e96138, cx `kit-caps2` (diff vs kit),
launcher `wt/launcher-kit` (branch kit-store2, 87feab7). Nothing was built or run. Line numbers are at those SHAs.

Running units this design must not collide with: K1-runtime (cx plugin-host/sdk/ui, incl. `plugin.rs`,
`runtime/helper.rs`), K2-store (cx ext-core/store/market/manager, `cli/src/store.rs`, the compat branch), K3-native
(cx plugin-helper, `runtime/helper*.rs`), SIGN (catalogue, archbox).

---

## 1. Findings

### F1. The adapter's generic core lives in EffectCraft and is welded to globals

- `manage.rs:134-151` `Inner` holds eight parallel maps (`loaded`, `data`, `failed`, `unavailable`,
  `catalogue_disabled`, `refused`, `seen`, `session_only`). A plugin can be in `loaded` and `failed` at once;
  `info()` (`manage.rs:381-424`) resolves the ambiguity with a nine-arm match. Root cause of most lifecycle
  complexity: the per-plugin state is not one type.
- App-specific pieces in that file are few: `APP_ID`/`APP_VERSION` (`:443-444`), `effects::Engine` register /
  unregister / admit (`:170,236,260`), `data_only::{check,register,unregister}` (`:209-218,256`), and
  `Session` plumbing (`refresh_session :518-529`, `command :1070`). Everything else (store reconcile, catalogue
  revocation polling, session copies, approve snapshot, issue URL, migration) is app-neutral.
- `static PLUGINS: OnceLock<Plugins>` (`manage.rs:745`) makes the second `install()` a silent no-op and couples tests.
- `Bound::check` (`panels.rs:131`) calls `plugins().get(id)` (global mutex) on every forwarded host call to learn
  whether the plugin was reloaded. The same fact could be one atomic on `Loaded`.
- `panels.rs:24-85` the app-thread job queue is a process `static FORWARDED`; `run_now` (`:73-85`) spins
  `serve_one` + 500 µs waits with no deadline or cancel. `panels.rs:435-470,761-830` lanes, worker threads and the
  merge/backlog rules are app-neutral except the `Request` payload (`Target`, `Gesture`).
- `crates/ui-egui/src/panels/plugin_store.rs:29-70` and launcher `crates/ui-egui/src/plugins.rs:100-204` are two
  copies of the same manager runner (job thread, generation, `Effect::Work` dispatch, catch_unwind).

Verified size (non-test, seed): manage 1,509 (incl. ~370 test lines), panels 1,117, effects 742, gate 529, small
modules 561; gpu executor `fx_plugin.rs` 225 + `plugin_draw.rs` 510 + `guard.rs` 272 + ~200 lines of plugin caches
in `gpu/src/context.rs:1615-1730` + `plugin_kernels.wgsl`. The study's ~7,000-line figure holds.

### F2. The GPU executor is plain wgpu behind EC mirror types

- `effectcraft_effects::dynamic::{GpuProgram, GpuPass, GpuDraw, GpuBlend, GpuCull, GpuSlot, GpuBytes, GpuPicture}`
  (`effects/src/dynamic.rs:32-106`) are 1:1 mirrors of kit `Plan`/`Draw`/`PlanImage`; `effects.rs:614-718`
  (`planned`) is a 100-line field-by-field copy plus `kernels::lower`. Root cause: the kit stops at `Plan`, so
  every app must lower and re-type it.
- `gpu/src/fx_plugin.rs:12-70` uses only `wgpu` plus EC's `Enc` (encoder, image pool, dispatch) and
  `GpuContext` plugin caches (`plugin_guard`, `plugin_pipelines`, `host_pipeline`, `plugin_draw_pipeline`,
  `plugin_declined`, `fits`). `PLUGIN_PRELUDE` + `plugin_kernels.wgsl` define the binding contract plugin WGSL is
  written against, which is an SDK contract, not an EC detail.
- EC pins `wgpu = 30.0.1` (`Cargo.toml:129`); the kit has no wgpu dependency today.

### F3. Two author toolchains

- `xtask/src/plugin/{mod,new,check,look,dev}.rs` = 1,482 lines. `new`/`check` duplicate `craft-ext new/check`.
  `look.rs` (render/bench) uses only `craft_plugin_host::testing::{TestPlugin, Pattern, Picture, Render}`, i.e.
  nothing of EC. `dev.rs` talks to the app's control port with `plugin.load` and `plugin.log` (`dev.rs:125,161`),
  which are the store-facing `plugin.*` commands every app with a `Lifecycle` will have.
- cx `crates/cli/src/main.rs:26-52` has `new/build/pack/check/store` and no `render/bench/dev`.

### F4. Pins drift silently

- EC `Cargo.toml:64-71`: eight kit crates by `branch = "kit"`; lock at a3dd698. Launcher `Cargo.toml:47` same.
- All 14 `plugins/*/Cargo.toml` (and their `check/` crates) pin a *different repo*,
  `craft-libs-plugin-beta` rev 9b93c99. `xtask/src/kit_rev.rs:49-55` accepts that because of its "moved kit"
  branch: it only checks the plugins agree with each other.
- The SDK in cx changed in only two commits since the move (`5300e6f` manifest v2, `db6a285` hooks/refs/labels),
  so moving the plugins onto the cx rev is low risk (new fields are serde-default).

### F5. Open branches (verified against NEXT.md verdicts)

- **ec kit-store2**: `manage.rs:907-946` `migrate` iterates `source.bundles()`; at cx `registry.rs:573`
  `snapshot()` turns an unreadable `store.json` into `Store::fresh()`, so `bundles()` returns empty, `retry`
  stays false and `fs::rename(legacy, backup)` retires the source (`:943`). Second: `migrate_bundle :868`
  copies through `install_checked`, which records a file origin, so a catalogue release loses its archive digest
  and update origin. Both blockers confirmed. Root cause is in the kit: there is no fallible enumeration and no
  origin-preserving import between registries.
- **ec kit-prooffix**: confirmed `e2e.sh` goldens go through `xtask plugin render --compare` (kit harness), while
  `render()` (`e2e.sh:39-44`) already proves the app path via `effectcraft-cli render-frame` for 2 plugins.
  `relock-checks.py` only covers `plugins/*/check`.
- **ec kit-gpumeasure**: touches `fx_plugin.rs` and `plugin_draw.rs` (3 lines each) and `context.rs` (124 lines),
  so it must land before the GPU executor moves. Exact pixel digest of lavapipe f32 output is the blocker.
- **cx kit-caps2**: 9 files, all in plugin-host/sdk; `plugin-host/src/plugin.rs` +91 overlaps K1's item 1.
  Five fixes confirmed in `capabilities.md` §4.
- **cx kit-compat**: owned by K2 (rebase + four blockers). Not redesigned here; its API (`for_app_at`,
  `Refusal::Incompatible`, typed app version) is an input to the Lifecycle trait below.

### F6. The upstream patch

`git diff --diff-filter=D upstream/main HEAD`: 32 real deletions (helper-host 13, `engine/src/system/library.rs`,
`host/tests/it/library.rs`, `plugin/src/{wasm,tests}.rs`, `effects/src` 1, examples 8, docs 4) plus upstream's new
`notify-services.yml` (upstream-ahead, not a deletion). 199 upstream files modified. Upstream's `helper-host` is its
old API-2 external-effect system (`crates/host/src/lib.rs:149` uses it). Every upstream edit to a deleted file is a
modify/delete conflict on rejoin. Unreferenced `.rs` files are not compiled unless named by `mod`, so restored
files cost nothing at build time except the `helper-host` crate, which the `crates/*` glob compiles.

---

## 2. Target design

One rule: **the kit owns every state machine; the app supplies four small traits and its UI chrome.**

```
craft-plugin-host
  lifecycle.rs   Lifecycle<A: AppAdapter>, PluginStatus, PluginInfo, Changed, Loaded   (from manage.rs)
  forward.rs     AppQueue<S>, Bound, Lanes<Q>, Lane                                      (from panels.rs)
  values.rs      saved/wire mapping over ParamValues                                     (from effects.rs)
  gate policy    CommandPolicy (allow-list families, write and file rules)               (from gate.rs)
  kernels/gpu.rs GpuProgram (lowered, typed) + GpuProgram::from_layout                   (from effects.rs:614)
craft-plugin-wgpu (new crate)  PluginGpu + Recorder; guard, draw store, plugin kernels   (from ec gpu)
craft-ext-manager::runner      Runner (job thread, generation, effects)                  (from both UIs)
craft-ext-cli                  lib + bin: new/build/pack/check/render/bench/dev/pin/store
```

### 2.1 Data first: one status per plugin

Replace the eight maps with one map of one enum. Wrong states (loaded and failed) become unrepresentable.

```rust
pub enum PluginStatus {
    Running(Arc<Loaded>),
    Data,
    Failed(String),
    Unavailable,
    Refused(Refusal),
    SafeMode,
}

struct Entry {
    status: PluginStatus,
    seen: Installed,
    catalogue_disabled: bool,
    session_copy: Option<Bundle>,
}

struct State {
    registry: Registry,
    suite: Option<PathBuf>,
    plugins: BTreeMap<String, Entry>,
    generation: u64,
    catalogue: CatalogueStamp,
    last_poll: Instant,
}
```

`PluginState` (the serialised view) stays exactly as today; `info()` maps `PluginStatus` to it with one match.
`Running` with `loaded.plugin.failure().is_some()` still maps to `Failed` (lazy load failure), as today.

`Loaded` moves into the kit unchanged plus one field, `stopped: AtomicBool`, set by `stop()`. `Bound::check` then
reads `loaded.stopped` instead of the global map: same answer, no lock per host call.

### 2.2 `AppAdapter` and `Lifecycle`

```rust
pub struct AppId {
    pub id: &'static str,
    pub version: &'static str,
}

pub trait AppAdapter: EffectRegistry<Loaded = Loaded> + Send + Sync + 'static {
    fn app(&self) -> AppId;

    fn register_data(&self, bundle: &Bundle) -> Result<(), String> {
        Err(format!("{} has no data-only plug-ins", self.app().id))
    }

    fn unregister_data(&self, _plugin: &str) {}
}

pub enum StoreAt {
    Private(PathBuf),
    Suite { root: PathBuf, legacy: Option<PathBuf> },
}

pub struct Options {
    pub store: StoreAt,
    pub safe_mode: bool,
    pub revocations: fn(&Path) -> Vec<Revocation>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub effects: bool,
    pub items: bool,
}

pub struct Lifecycle<A: AppAdapter> { app: A, state: Mutex<State> }

impl<A: AppAdapter> Lifecycle<A> {
    pub fn open(app: A, options: Options) -> Lifecycle<A>;
    pub fn app(&self) -> &A;
    pub fn generation(&self) -> u64;
    pub fn poll(&self) -> Changed;
    pub fn reload(&self) -> Changed;
    pub fn list(&self) -> Vec<PluginInfo>;
    pub fn get(&self, id: &str) -> Option<Arc<Loaded>>;
    pub fn running(&self) -> Vec<Arc<Loaded>>;
    pub fn effect_owner(&self, effect_id: &str) -> Result<(Arc<Loaded>, String), String>;
    pub fn install(&self, source: &Path) -> Result<(PluginInfo, Changed), String>;
    pub fn approve(&self, id: &str, digest: &str, installation: &str) -> Result<(PluginInfo, Changed), String>;
    pub fn set_sandboxed(&self, id: &str, sandboxed: bool) -> Result<(PluginInfo, Changed), String>;
    pub fn disable(&self, id: &str) -> Result<Changed, String>;
    pub fn uninstall(&self, id: &str) -> Result<Changed, String>;
    pub fn load_for_session(&self, dir: &Path) -> Result<(PluginInfo, Changed), String>;
    pub fn report_url(&self, id: Option<&str>) -> String;
    pub fn end_run(&self);
    pub fn store_command(&self, id: &str, params: &Value) -> Option<Result<(Value, Changed), String>>;
}
```

`store_command` answers the store-facing half of today's `plugin.*` table (`list, install, load, approve,
setSandbox, disable, uninstall, restart, report, reload, log`). The app keeps the session-facing half (`run, press,
startTask, cancelTask, tasks`). `craft-ext dev` targets exactly the kit half, so it works for any app.

No `static`: the app owns `Arc<Lifecycle<A>>` (EC can keep its own `OnceLock` wrapper during X2 and drop it in X2b).
`Changed` replaces `refresh_session`'s comparison of `dynamic::generation()`.

Usage in a second app (whole lifecycle wiring, ~60 lines in practice):

```rust
struct Vector;

impl EffectRegistry for Vector {
    type Loaded = Loaded;
    fn supports(&self, kind: &ParamKind) -> bool {
        matches!(kind, ParamKind::Slider { .. } | ParamKind::Checkbox { .. } | ParamKind::Color { .. })
    }
    fn register(&self, loaded: &Arc<Loaded>) { vector_fx::register(loaded) }
    fn unregister(&self, plugin: &str) { vector_fx::unregister(plugin) }
}

impl AppAdapter for Vector {
    fn app(&self) -> AppId { AppId { id: "vectorcraft", version: env!("CARGO_PKG_VERSION") } }
}

fn start(doc: &mut Document, suite: PathBuf) -> Arc<Lifecycle<Vector>> {
    let options = Options { store: StoreAt::Suite { root: suite, legacy: None }, safe_mode: false,
        revocations: craft_ext_market::cached_revocations };
    let plugins = Arc::new(Lifecycle::open(Vector, options));
    doc.set_plugin_menu(plugins.list());
    plugins
}

fn each_second(doc: &mut Document, plugins: &Lifecycle<Vector>) {
    let changed = plugins.poll();
    if changed.items { doc.set_plugin_menu(plugins.list()); }
    if changed.effects { doc.migrate_effects_without_undo(); }
}
```

Candidates considered: (a) one big `trait App` with session methods inside the kit (rejected: the kit would need a
`Session` associated type and every command signature; more surface, more generics); (b) callbacks struct of
`Box<dyn Fn>` (rejected: loses `EffectRegistry`, which already exists and is tested); (c) **chosen**: extend the
existing `EffectRegistry` with `AppAdapter` (one method required) and return `Changed` so the kit never calls into
the document. Smallest new surface; the app decides what a change means for its document.

### 2.3 `forward`: the app-thread queue and the lanes

```rust
pub type Waker = Arc<dyn Fn() + Send + Sync>;

pub struct AppQueue<S> { jobs: Mutex<Vec<Job<S>>>, ready: Condvar }

impl<S: 'static> AppQueue<S> {
    pub fn new() -> Arc<AppQueue<S>>;
    pub fn ask<T: Send + 'static>(&self, bound: &Bound, wake: &Waker,
        run: impl FnOnce(&mut S) -> T + Send + 'static) -> Result<T, String>;
    pub fn serve(&self, session: &mut S, project: &Arc<AtomicBool>, budget: Instant) -> bool;
    pub fn run_blocking<T: Send + 'static>(&self, session: &mut S, project: &Arc<AtomicBool>,
        deadline: Instant, call: impl FnOnce() -> T + Send + 'static) -> Result<T, String>;
}

#[derive(Clone)]
pub struct Bound { pub loaded: Arc<Loaded>, project: Arc<AtomicBool>, surface: Weak<()> }

pub enum Lane { Ui, Viewer, Command }

pub trait Queued: Send + 'static {
    type Key: Clone + Eq + Hash + Debug + Send;
    fn key(&self) -> &Self::Key;
    fn call(&self) -> &Call;
    fn bound(&self) -> &Bound;
    fn replaces(&self, queued: &Self) -> bool;
}

pub struct Lanes<Q: Queued, R: Send + 'static> { /* waiting per key, workers per (plugin, Lane), inbox */ }

impl<Q: Queued, R: Send + 'static> Lanes<Q, R> {
    pub fn new(run: Arc<dyn Fn(&Q) -> Result<R, String> + Send + Sync>, wake: Waker) -> Lanes<Q, R>;
    pub fn post(&mut self, request: Q);
    pub fn done(&mut self) -> Option<(Q, Result<R, String>)>;
    pub fn retain(&mut self, live: impl Fn(&Arc<Loaded>) -> bool);
}
```

`post` keeps today's rules (`panels.rs:784-808`): newest overlay replaces an older one, same-handle drag with the
same edit replaces, consecutive tool moves merge, motion trimmed above `MAX_BACKLOG`. The generic part of
`replaces` is a kit fn `craft_plugin_host::forward::merges(&Call, &Call) -> bool`; the app adds only its edit
equality. `Gesture`, `Target::set`, `pressable` and the `Remote` host stay in EC (they are EC undo and `prop.set`).

`run_blocking` is the one behaviour change in this area (unit X3b): today's `run_now` has no deadline; the kit
version takes one and checks `project` and `loaded.stopped`.

Usage (EC after X4):

```rust
let queue: Arc<AppQueue<Session>> = AppQueue::new();
let run = {
    let queue = queue.clone();
    Arc::new(move |request: &Request| run(&queue, request))
};
let mut lanes = Lanes::new(run, waker);
lanes.post(Request { key: Key::Effect(plugin, instance), bound, call, edit: None, gesture: None });
while queue.serve(&mut session, &session.project_closed.clone(), deadline) {}
while let Some((request, reply)) = lanes.done() {
    apply(&mut session, request, reply);
}
```

### 2.4 Typed GPU program in the kit and `craft-plugin-wgpu`

Kit side (plugin-host `kernels/gpu.rs`): the lowered program becomes a kit type, so EC's mirror types and the
100-line mapping go away.

```rust
pub struct GpuProgram {
    pub padding: [u32; 4],
    pub images: Vec<[u32; 2]>,
    pub buffers: Vec<GpuBytes>,
    pub textures: Vec<GpuPicture>,
    pub layers: Vec<String>,
    pub sources: Vec<f64>,
    pub passes: Vec<GpuPass>,
}

impl GpuProgram {
    pub fn from_layout(layout: Layout, frame: [u32; 2], reads_other_frames: bool,
        cached: impl Fn(&str) -> Option<Arc<[u8]>>) -> Result<Option<GpuProgram>, String>;
}
```

`GpuPass/GpuDraw/GpuSlot/GpuBytes/GpuPicture` move verbatim from `effects/src/dynamic.rs:43-106`; `GpuBlend`/
`GpuCull` are replaced by the SDK's `Blend`/`Cull` (same variants).

New crate `crates/plugin-wgpu` (`craft-plugin-wgpu`, deps: `craft-plugin-host`, `wgpu = "30.0.1"`, `naga` same as
EC). It owns the plugin binding layout and prelude (the SDK contract), the loop guard (`guard.rs`), the draw store
(`plugin_draw.rs`), the host kernels WGSL, and the plugin pipeline caches now in `GpuContext`.

```rust
pub trait Recorder {
    fn encoder(&mut self) -> &mut wgpu::CommandEncoder;
    fn image(&mut self, size: [u32; 2]) -> wgpu::Texture;
    fn zeros(&mut self, size: [u32; 2]) -> wgpu::Texture;
    fn fits(&self, size: [u32; 2]) -> bool;
    fn counted(&mut self, _event: Counted) {}
}

pub struct Inputs<'a> {
    pub source: &'a wgpu::Texture,
    pub layers: Vec<wgpu::Texture>,
    pub sources: Vec<wgpu::Texture>,
}

pub struct EffectKey<'a> { pub id: &'a str, pub revision: u64, pub wgsl: &'a str }

pub enum Ran { Done { output: wgpu::Texture, flag: LoopFlag }, Declined(String) }

pub struct PluginGpu { /* device, queue, layouts, compute, host and draw caches, guards */ }

impl PluginGpu {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> PluginGpu;
    pub fn run(&self, rec: &mut dyn Recorder, effect: EffectKey<'_>, program: &GpuProgram, inputs: Inputs<'_>) -> Ran;
    pub fn warm(&self, effect: EffectKey<'_>, program: &GpuProgram);
    pub fn reports(&self, effect: &str) -> Vec<String>;
}
```

EC's `fx_plugin::apply` shrinks to: pad `GBuf`, build `Inputs` (layer and source images are EC compositing), call
`run`, map `Declined` to `plugin_declined`. EC implements `Recorder` for `Enc` (~60 lines).

Candidates: (a) keep the executor in EC and only share types (rejected: a second app re-implements loop guards and
draw passes, the hardest wgpu code); (b) put wgpu into `craft-plugin-host` behind a feature (rejected: every app,
the CLI and wasm builds would carry the wgpu feature matrix); (c) **chosen**: a separate crate, so only GPU apps
pay for wgpu, and the binding layout lives next to the SDK that documents it.

### 2.5 One author toolchain

`craft-ext-cli` gains `src/lib.rs` with `pub fn run(args: &[OsString]) -> Result<(), String>` (main becomes a
3-line wrapper), and the commands `render`, `bench` (ported from `xtask/src/plugin/look.rs`), `dev --bridge PORT`
(from `dev.rs`, speaking only `plugin.load`/`plugin.log`), `pin`. EC's `xtask plugin` becomes:

```rust
pub fn plugin(args: &[String]) -> Result<(), String> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    craft_ext_cli::run(&args)
}
```

`xtask` depends on `craft-ext-cli` at the pinned rev, so `cargo xtask plugin …` and `craft-ext …` are the same
code by construction. `new.rs`, `check.rs`, `look.rs`, `dev.rs`, `kit_rev.rs` are deleted from EC. The guides
(`docs/plugin-sdk.md`, `docs/plugin-reference.md`, `plugins/README.md` author parts) move to cx `docs/authors/`;
EC keeps a one-paragraph pointer.

### 2.6 Pin by revision, with a check that fails on drift

```rust
pub struct Pin { pub url: String, pub rev: String }

pub fn pins(root: &Path) -> Result<Vec<(PathBuf, Pin)>, String>;
pub fn check(roots: &[PathBuf]) -> Result<Pin, String>;
pub fn bump(root: &Path, rev: &str) -> Result<Vec<PathBuf>, String>;
```

`craft-ext pin --check [DIR]...` fails when, across the workspace `Cargo.toml`, every nested standalone manifest
(`plugins/*/Cargo.toml`, `plugins/*/check/Cargo.toml`, skipping `target`, `.git`, `node_modules`) and every
`Cargo.lock` source line:
1. any kit crate (`craft-plugin*`, `craft-ext-*`) uses `branch =` or `tag =`, or no `rev`;
2. any kit crate uses a URL other than `https://github.com/arnav-hiwarkar/craft-extensions-plugin-beta`
   (so `craft-libs-plugin-beta` fails);
3. two revs differ, or a lock's `#<sha>` differs from the manifest rev;
4. several `DIR`s are given (EC and launcher) and their pins differ.

`craft-ext pin <40-hex>` rewrites them all and prints which lockfiles need `cargo update -p … --precise`. The
coordinator's land step runs `craft-ext pin --check ec launcher` before landing any pin bump.

Example (EC workspace `Cargo.toml` after P2):

```toml
craft-plugin = { git = "https://github.com/arnav-hiwarkar/craft-extensions-plugin-beta", rev = "<R>" }
craft-plugin-host = { git = "https://github.com/arnav-hiwarkar/craft-extensions-plugin-beta", rev = "<R>" }
craft-ext-cli = { git = "https://github.com/arnav-hiwarkar/craft-extensions-plugin-beta", rev = "<R>" }
```

### 2.7 Shrinking the upstream patch without sending anything upstream

1. Restore the 32 deleted upstream files verbatim from `upstream/main`. They are dead: nothing names them in a
   `mod`, and `crates/host` keeps not calling `effectcraft_helper_host`. If `crates/helper-host` no longer compiles
   against the fork's `effects`, list it in `[workspace] exclude` (one line) instead of editing it.
2. Move plugin code out of shared upstream files into plugin-only files, leaving one-line dispatches: `ui-egui`
   `app/frame.rs:208-557`, `effect_controls/rows.rs:737-775`, `panel.rs:200-234`, `dock_ui.rs`,
   `menus/invoke.rs:198-216`, `menus/shortcuts.rs`, `native_menu.rs`.
3. The biggest GPU/render overlaps (`gpu/src/context.rs` +296, `fx_plugin.rs`, `plugin_draw.rs`) leave upstream
   files through X5c; `effects/src/dynamic.rs` loses its Gpu mirror types.
4. General (non-plugin) commits stay; they are counted separately so the plugin share is visible.

Check after each step: `git diff --diff-filter=D --name-only upstream/main HEAD | grep -v notify-services` is
empty (after 1) and `git diff --diff-filter=M --name-only upstream/main HEAD | wc -l` drops (target < 150 after
2-3, from 199).

---

## 3. Units

Kind: **FIX** changes behaviour; **REF** must be behaviour-preserving (same tests pass unmodified, apart from
moved paths). Repos: cx = craft-extensions-plugin-beta, ec = effectcraft-pluginkit, ln = launcher. Every unit runs
`bin/cargo check/clippy -p <crate> --all-targets` and the named nextest filter only.

**Most value first: L2, L1, P1, L4a, X1.** (L1/L2 unblock two ready branches today; P1 removes the store-format
time bomb; L4a unblocks store2; X1 is the keystone of the thin adapter.)

### Landing fixes

**L1 — ec — prooffix: honest goldens and full lock check (FIX, S)**
- Goal: the e2e golden step proves the app path, and the lock check covers every plugin manifest.
- Base: `forgejo/kit-prooffix`. Files: `plugins/e2e.sh`, `plugins/goldens.sh`, `plugins/lib.sh`,
  `plugins/relock-checks.py`, `.github/workflows/pluginkit.yml`, `xtask/src/plugin/mod.rs`.
- Do: rename the kit-harness step to "Kit harness goldens"; add `app_goldens` that builds each golden's project with
  the existing `render()` helper and compares `effectcraft-cli render-frame` output to the stored golden with the
  same tolerance `--compare` uses; extend `relock-checks.py` to `plugins/*/Cargo.toml` (it reports, not rewrites,
  the craft-libs pin until P2); refuse two plugins with the same `[lib]` name in the shared target (error names
  both folders).
- Depends: none. Accept: `bash -n` on scripts; xtask test `two_plugins_with_one_lib_name_are_refused`;
  `relock-checks.py --check` lists the 14 craft-libs pins (expected red until P2, so CI marks it informational).

**L2 — ec — gpumeasure: stable bench gate (FIX, S)**
- Goal: the gpu-bench job fails only on real regressions.
- Base: `forgejo/kit-gpumeasure`. Files: `crates/plugin/examples/gpu_bench.rs`, `crates/gpu/src/yuv.rs`,
  `crates/gpu/src/context.rs` (yuv_pipe count only), `.github/workflows/pluginkit.yml`, `docs/gpu-bench.md`.
- Do: pixel digest becomes a printed note; assert `plugin_passes > 0` per plugin case; count modules/pipelines
  inside `YuvPipe::new`; run the example with `--release`.
- Depends: none. Accept: unit test in `gpu_bench.rs` `a_changed_digest_is_a_note_and_zero_plugin_passes_fail`
  (feed two baseline JSON values to `check()`); `nextest -p effectcraft-gpu counters`.

**L3 — cx — caps2 five fixes (FIX, M)**
- Goal: supervision and value-to-text are correct, then the kit side lands.
- Base: `origin/kit-caps2` merged with kit **after K1 lands** (both edit `plugin-host/src/plugin.rs`).
  Files: `crates/plugin-sdk/src/{effect,typed,wire,plugin,lib}.rs`, `crates/plugin-host/src/plugin.rs`,
  `crates/plugin-host/tests/{it/main.rs,probe/src/lib.rs}`, `docs/kit/capabilities.md`.
- Do: use `fit`'s output in `param_changed` and `parse_value`; reject non-finite numbers for every numeric kind;
  store `Range` per instance and refuse one outside the declared range; never cache a failed `format_value`;
  add `instance: u64` to `Call::ParamChanged` (serde default 0); doc states only what EC does.
- Accept (probe tests): `set_13_on_0_to_10_stores_10`, `typed_13_px_parses_to_10`,
  `a_failed_format_is_retried`, `nan_set_is_refused`, `range_outside_declared_is_refused`.

**L4a — cx — fallible enumeration and origin-preserving import (FIX, S)**
- Goal: the kit can move a release between registries without losing provenance or mistaking corruption for empty.
- Files: `crates/ext-store/src/registry.rs`, `crates/ext-store/tests/*`. **After K2 lands** (same crate).
- API:
  ```rust
  impl Registry {
      pub fn try_bundles(&self) -> Result<Vec<Result<Bundle, BundleError>>, BundleError>;
      pub fn import_release(&mut self, from: &Registry, id: &str) -> Result<Bundle, BundleError>;
  }
  ```
  `import_release` copies the current release folder verified by digest, records `from.origin(id)` (archive
  digest and catalogue origin) and applies `self`'s revocations to that origin.
- Accept: `try_bundles_fails_on_a_malformed_store`, `import_keeps_archive_digest_so_a_digest_revocation_applies`,
  `import_keeps_catalogue_origin_for_updates`.

**L4b — ec — store2 blockers + compat adoption (FIX, M)**
- Goal: migration never retires an unread source and keeps provenance; EC uses the compat API.
- Base: `forgejo/kit-store2`, `--config patch` to cx kit with L4a+K2. Files: `crates/plugin/src/manage.rs`,
  `crates/plugin/tests/it/trust.rs`, `crates/engine/src/cmd/plugin.rs`.
- Do: `migrate` uses `try_bundles()?`; rename to backup only when every bundle imported; `migrate_bundle` uses
  `import_release`; open the registry with the typed app (`for_app_at` / required version from K2); show
  `Refusal::Incompatible` text.
- Depends: L4a, K2. Accept: `trust.rs` `a_malformed_old_store_is_kept_and_retried`,
  `a_migrated_catalogue_release_keeps_its_digest_revocation`, `an_incompatible_release_is_refused_with_its_reason`.

### Pins

**P1 — cx — `craft-ext pin` (FIX, S)**
- Goal: one tool that pins every kit consumer by rev and fails on drift.
- Files: `crates/cli/src/{main.rs,pin.rs}`, `crates/cli/tests/it/main.rs`. (Does not touch `cli/src/store.rs`.)
- API: §2.6. Accept (cli tests on temp trees): `a_branch_pin_fails`, `a_craft_libs_url_fails`,
  `a_lock_at_another_rev_fails`, `two_roots_with_different_revs_fail`, `bump_rewrites_every_manifest`.

**P2 — ec — pin EC and the 14 reference plugins to rev R (FIX, M)**
- Goal: EC, its plugins and checks build against exactly the kit the app hosts.
- Base: L4b's branch (store2 must ride along: the new rev reads only `store.json`). Files: `Cargo.toml`,
  `Cargo.lock`, `plugins/*/Cargo.toml`, `plugins/*/Cargo.lock`, `plugins/*/check/Cargo.{toml,lock}`,
  `plugins/relock-checks.py` (delete), `xtask/src/kit_rev.rs` (delete), `xtask/src/main.rs`, workflow step.
- Do: R = cx kit head at landing; run `craft-ext pin R`; rebuild each plugin's wasm once
  (`craft-ext build`) and fix any SDK compile error (two additive SDK commits expected); CI step
  `craft-ext pin --check .`.
- Depends: P1, L4b. Accept: `craft-ext pin --check .` passes; `nextest -p effectcraft-plugin render` with the
  rebuilt fixtures; e2e app goldens (L1) unchanged.

**P3 — ln — launcher pin to R (FIX, S)**
- Goal: the launcher writes the store with the same kit EC reads.
- Base: launcher `kit-store2`. Files: `Cargo.toml`, `Cargo.lock`, CI workflow step.
- Depends: P1. Lands in the same coordinator step as P2. Accept: `craft-ext pin --check <ec> <launcher>`;
  launcher `nextest plugins`.

### Extraction (behaviour-preserving)

**X1 — cx — `Lifecycle<A: AppAdapter>` (REF, L: ~600 lines moved plus ported tests)**
- Goal: the store-reconcile/start/stop state machine lives in the kit with one `PluginStatus` per plugin.
- Files (new): `crates/plugin-host/src/lifecycle.rs`, `crates/plugin-host/src/lifecycle/migrate.rs`,
  `crates/plugin-host/tests/it/lifecycle.rs`; edit `crates/plugin-host/src/{lib.rs,app.rs}`,
  `crates/plugin-host/Cargo.toml` (add `url`).
- Source to move: store2's `manage.rs:24-75` (`Loaded`), `:77-128` (info types), `:131-476` (`Inner`), `:489-510`,
  `:511-800` (store-facing methods), `:825-946` (migration, using L4a), `:1108-1170` store-facing commands; and
  tests `:1173-1634` that do not need `Session` (most of them: migration, store change, revocation, catalogue,
  native unavailable, report URL), rewritten against the probe bundle.
- Signatures: §2.2. Depends: L4b landed (moves the fixed code), K2 (typed app version in `AppId`).
- Accept: the ported tests, same names, pass under `nextest -p craft-plugin-host lifecycle`; a test
  `a_second_lifecycle_in_one_process_is_independent`.

**X2 — ec — EC adopts `Lifecycle` (REF, M)**
- Goal: `manage.rs` keeps only EC wiring (`Engine` adapter, `Session` refresh, session-facing commands).
- Files: `crates/plugin/src/{manage.rs,effects.rs,data_only.rs,lib.rs}`, `crates/plugin/tests/it/*.rs` (paths only).
- Keep `plugins()` as a thin `OnceLock<Arc<Lifecycle<Engine>>>` here; refresh uses `Changed`.
- Depends: X1. Accept: `nextest -p effectcraft-plugin` filters `trust`, `gate`, `panels`, `render`, `data_only`
  unchanged; `manage.rs` under 450 lines.

**X2b — ec — drop the global and the per-call lookup (FIX, S)**
- Goal: tests and a second session own their plugins; `Bound::check` uses `loaded.stopped`.
- Files: `crates/plugin/src/{manage.rs,panels.rs,gate.rs,effects.rs}`, `crates/ui-egui/src/app/*` call sites,
  `crates/engine` none. Depends: X2, X4.
- Accept: `bound_check_takes_no_lock` (holds the lifecycle mutex in the test thread and expects `check` to return),
  `two_installs_in_one_process_both_load`.

**X3 — cx — `forward`: AppQueue, Bound, Lanes (REF, M)**
- Goal: the job queue, workers and merge rules are kit code shared by every app.
- Files (new): `crates/plugin-host/src/forward.rs`, `crates/plugin-host/tests/it/forward.rs`; edit `lib.rs`.
- Source: `panels.rs:20-56,103-141,373-470,761-830`. Signatures: §2.3, except that X3 ships today's unbounded
  `run_now(session, project, call)`; X3b replaces it with the bounded `run_blocking`.
- Depends: X1 (`Loaded`). Accept: `forward` tests ported from `panels.rs` unit tests: overlay replace, drag merge
  by edit, tool-move merge, backlog trims motion only, stale request dropped; each with channels, no sleeps.

**X3b — cx — bounded `run_blocking` (FIX, S)**
- Goal: headless `plugin.run`/`plugin.press` return on deadline, project close or plugin stop.
- Files: `crates/plugin-host/src/forward.rs`, its test. Depends: X3.
- Accept: `run_blocking_returns_at_its_deadline`, `run_blocking_returns_when_the_project_closes`.

**X4 — ec — panels.rs on kit `forward` (REF, M)**
- Files: `crates/plugin/src/panels.rs`, `crates/plugin/src/gate.rs` (Remote only). Depends: X3, X2.
- Accept: `nextest -p effectcraft-plugin panels` and `-p effectcraft-ui-egui plugin` unchanged; `panels.rs`
  under 550 lines.

**X5a — cx — typed `GpuProgram` in the kit (REF, S)**
- Files: `crates/plugin-host/src/kernels/gpu.rs` (+ new `kernels/program.rs`), `kernels/tests.rs`, `lib.rs`.
- Source: ec `effects/src/dynamic.rs:32-106`, `plugin/src/effects.rs:614-718`. Signature: §2.4.
- Depends: none in cx (K1 does not touch `kernels/`). Accept: `program_from_layout_matches_lowering`
  (pass/slot table for a fused plan with a temp), `a_missing_cache_key_names_the_key`,
  `sources_without_reads_other_frames_are_refused`.

**X5b — cx — `craft-plugin-wgpu` crate (REF, L)**
- Goal: plugin GPU execution (guarded compute, draws, host kernels) is a kit crate.
- Files (new): `crates/plugin-wgpu/**`, root `Cargo.toml` (member is by glob; add `wgpu`, `naga` to
  workspace deps). Source: ec `gpu/src/{guard.rs,plugin_draw.rs}`, `fx_plugin.rs:12-225` minus EC compositing,
  `context.rs:1615-1730` plugin caches, `PLUGIN_PRELUDE`, `shaders/plugin_kernels.wgsl`.
- Depends: X5a; ec L2 landed (gpumeasure counters are the `Counted` events). Accept: crate tests on a headless
  device that skip with a printed reason when no adapter exists: `loop_cap_declines`,
  `draw_pass_matches_cpu_within_1_255` for the probe GPU plan, `warm_builds_no_shader_on_second_frame`.

**X5c — ec — EC GPU path on `craft-plugin-wgpu` (REF, M)**
- Files: `crates/gpu/src/{fx_plugin.rs,context.rs,lib.rs}`, delete `guard.rs`, `plugin_draw.rs`,
  `shaders/plugin_kernels.wgsl`; `crates/effects/src/dynamic.rs` (drop Gpu* types); `crates/plugin/src/effects.rs`
  (`planned` → `GpuProgram::from_layout`). Depends: X5b, X2.
- Accept: `nextest -p effectcraft-plugin gpu` (41 tests) and `-p effectcraft-gpu plugin` unchanged;
  gpu_bench counters equal to baseline.

**V1 — cx+ec — value mapping into the kit (REF, M)**
- Goal: `saved_to_wire`, `wire_to_saved`, `migrate`, `wire_params`, `preset_values` are kit functions over
  `ParamValues`; EC keeps `declare` and the `Placed` impl.
- Files cx: `crates/plugin-host/src/values.rs` (new), `app.rs`; ec: `crates/plugin/src/effects.rs`.
  Do the cx half first, then EC in the same unit with a `--config patch`. Depends: X2 (to avoid `effects.rs`
  conflicts with X5c, run V1 after X5c or in sequence with it).
- API: `pub fn wire_params<V: ParamValues>(spec: &EffectSpec, values: &impl Fn(&str) -> Option<V::Value>, place: &V) -> BTreeMap<String, Wire>` and
  `pub fn migrate_values<V: ParamValues>(plugin: &Plugin, spec: &EffectSpec, from: u32, values: &mut BTreeMap<String, V::Value>) -> Result<(), String>`.
- Accept: `nextest -p effectcraft-plugin render presets migrate` unchanged; kit table test round-trips every
  `ParamKind`.

**G1 — cx+ec — `CommandPolicy` (REF, S)**
- Goal: the allow-list rules (families, write-needs, file-needs, batch steps) are kit data + one fn; EC keeps its
  tables and `SessionHost`.
- API: `pub struct CommandPolicy { pub document: &'static [&'static str], pub files: &'static [&'static str], pub refused: &'static [&'static str], pub read_only: &'static [&'static str] }`
  with `pub fn needs(&self, id: &str, params: &Value) -> Result<BTreeSet<Permission>, String>` and
  `pub fn census(&self, commands: &[&str]) -> Vec<(String, String)>`.
- Files cx: `crates/plugin-host/src/policy.rs` (new); ec: `crates/plugin/src/gate.rs`. Depends: none.
- Accept: EC `gate` census tests unchanged; kit table test per rule.

**M1 — cx — `craft_ext_manager::runner::Runner` (REF, S)**
- API:
  ```rust
  pub struct Runner { model: Model, backend: SharedBackend, generation: u64, done: Receiver<(u64, Outcome)>, jobs: Sender<(u64, Outcome)> }
  impl Runner {
      pub fn new(scope: Scope, backend: Box<dyn Backend + Send>) -> Runner;
      pub fn model(&mut self) -> &mut Model;
      pub fn restart(&mut self, scope: Scope, backend: Box<dyn Backend + Send>);
      pub fn drain(&mut self) -> Vec<Effect>;
      pub fn carry_out(&mut self, effects: Vec<Effect>, repaint: impl Fn() + Send + Clone + 'static) -> Vec<Effect>;
  }
  ```
  `carry_out` runs `Effect::Work` on a named thread with catch_unwind and returns the effects the app must handle
  (`PickFile`, `OpenSettings`, `RestartPlugin`, `Notice`).
- Files: `crates/ext-manager/src/{runner.rs,lib.rs}`, `tests/manager.rs`. **After K2 lands** (same crate).
- Accept: `a_stale_generation_outcome_is_dropped`, `a_panicking_job_finishes_with_an_error`.

**M2 — ec + M3 — ln — adopt `Runner` (REF, S each)**
- ec files: `crates/ui-egui/src/panels/plugin_store.rs`; ln files: `crates/ui-egui/src/plugins.rs`.
  Depends: M1 and P2/P3 (rev containing M1, or `--config patch`). Accept: existing `plugin_store` kittests and
  launcher `plugins` tests unchanged.

### Toolchain

**T1 — cx — craft-ext `render`, `bench`, `dev`, and a library entry (REF+port, M)**
- Files: `crates/cli/src/{lib.rs,main.rs,render.rs,dev.rs}`, `crates/cli/Cargo.toml` (`[lib]`),
  `crates/cli/tests/it/main.rs`. Source: ec `xtask/src/plugin/look.rs`, `dev.rs` with their tests.
  Conflict: `main.rs` with P1 (both add a match arm); run P1 first or merge trivially.
- Accept: ported tests `render_writes_a_png_for_the_probe`, `render_compare_reports_the_worst_pixel`,
  `dev_tells_how_to_start_the_app_when_nobody_listens` (message names the app-neutral `--control PORT`).

**T2 — ec — delete the duplicate toolchain (REF, S)**
- Files: delete `xtask/src/plugin/{new,check,look,dev}.rs`, `xtask/src/kit_rev.rs`; `xtask/src/plugin/mod.rs`
  becomes the forwarder in §2.5; `xtask/Cargo.toml` adds `craft-ext-cli` at R; scripts calling
  `xtask plugin render` keep working. Depends: T1, P2.
- Accept: `plugins/e2e.sh` goldens through `cargo xtask plugin render --compare` unchanged; xtask under 200 lines.

**T3 — cx+ec — guides into the kit (docs, S)**
- Files cx: `docs/authors/{sdk.md,reference.md,toolchain.md}`; ec: `docs/plugin-sdk.md`,
  `docs/plugin-reference.md` become pointers. `craft-ext new` writes `rev = "<its own rev>"` (from
  `env!("CRAFT_EXT_REV")` set in `build.rs` from `git rev-parse`, falling back to the crate version).
  Depends: T1. Accept: cli test `new_pins_the_sdk_rev`.

### Patch size (ec)

**U1 — restore deleted upstream files (REF, S)**
- Files: the 32 paths from `git diff --diff-filter=D --name-only upstream/main HEAD` (excluding
  `notify-services.yml`); root `Cargo.toml` `exclude` only if `helper-host` fails `check`.
- Accept: that diff command prints nothing; `bin/cargo check -p effectcraft-host`; no `mod` names a restored file
  (`git grep -n "mod wasm\|mod library" crates/plugin crates/engine` empty).

**U2 — ui-egui shared files to one-line dispatches (REF, M)**
- Files: `crates/ui-egui/src/app/frame.rs`, `panel.rs`, `dock_ui.rs`, `menus/invoke.rs`, `menus/shortcuts.rs`,
  `native_menu.rs`, new `crates/ui-egui/src/plugin_frame.rs`. Conflict risk with D-UI units in the same files;
  schedule after D-UI's units in `app/frame.rs` or before them, never in parallel.
- Accept: `nextest -p effectcraft-ui-egui plugin` unchanged; `git diff --stat upstream/main HEAD -- <those files>`
  shows ≤ 3 changed lines per call site.

**U3 — effect controls rows dispatch (REF, S)**
- Files: `crates/ui-egui/src/panels/effect_controls/rows.rs`, new `effect_controls/plugin_rows.rs`.
  Conflicts with store2 (`rows.rs` +16) — after P2.
- Accept: `nextest -p effectcraft-ui-egui effect_controls`.

**H1 — cx — minimal second host proves the size (REF test, M)**
- Goal: a test app in cx shows a second adapter is ~1,500-2,000 lines.
- Files: `crates/plugin-host/tests/mini_host/**` (a toy document: one layer, `prop.set`, an undo list), using
  `Lifecycle`, `forward`, `values`, `policy`. Depends: X1, X3, V1(cx half), G1(cx half).
- Accept: `mini_host_renders_the_probe_effect`, `mini_host_panel_click_edits_once_and_undoes`, and a test that
  counts non-blank lines of `tests/mini_host/src` and fails above 2,000.

### File conflicts and parallel lanes

| Can run now in parallel | Notes |
|---|---|
| L1 (ec prooffix), L2 (ec gpumeasure), P1 (cx cli), X5a (cx kernels), G1 cx half (new `policy.rs`), U1 (ec restore) | disjoint files |
| After K1: L3 | `plugin-host/src/plugin.rs` |
| After K2: L4a, M1 | `ext-store`, `ext-manager` |
| After L4a+K2: L4b → P2 (+P3 same land) | `manage.rs`, all Cargo.toml/lock |
| After L4b: X1 → X2, X3 → X4, X3b, X2b | X1/X3 both edit `plugin-host/src/lib.rs` (exports only, trivial) |
| After L2 + X5a: X5b → X5c | X5c and V1 both edit `plugin/src/effects.rs`: sequence them |
| After P1: T1 → T2 (after P2), T3 | T1 and P1 share `cli/src/main.rs` |
| U2, U3 | after P2; U2 serialised with D-UI's `ui-egui/app` units |

Conflicts to watch: `Cargo.lock` (every ec unit; the coordinator relocks at land), `crates/plugin-host/src/lib.rs`
(X1, X3, X5a, V1, G1: one-line `pub mod`/`pub use` additions), `crates/plugin/src/effects.rs` (X2, X5c, V1),
`manage.rs` (L4b, X1 source, X2, X2b).

---

## 4. Landing order

1. **Now**: L1 → land ec `kit-prooffix`; L2 → land ec `kit-gpumeasure` (no cx dependency; both still on the old
   pin, fine). Delete `kit-staged` and empty `kit-caps` (cx) after confirming no unique commits
   (`git log origin/kit..kit-staged` reviewed by the coordinator).
2. **cx**: K1 lands → L3 (caps2) lands; K2 (compat + store) lands; L4a lands; P1 lands. K3 lands when its bench
   meets the target, independently.
3. **One coordinated step**: R = cx kit head. ec branch = store2 + L4b + P2 (+ L1 goldens rerun); launcher P3;
   `craft-ext pin --check ec launcher` must pass; then land both. This is the only step where EC and the launcher
   must move together, because R reads only `store.json` and migrates the shared store.
4. **Extraction**: X1/X3/X5a/G1/M1/T1 in cx in parallel; their ec adoptions follow, each with `--config patch` to the
   cx branch, and each ec adoption bumps the pin to the cx head it was tested against (`craft-ext pin <sha>`).
5. **Patch size**: U1 any time; U2/U3 after step 3.

Every pin bump after step 3 is `craft-ext pin <sha>` + `--check` in the same commit; a branch pin can no longer land.

## 5. Open product decisions

1. Restoring upstream's dead `helper-host` and Plug-in Library files trades a few hundred dead lines in the fork for
   no modify/delete conflicts. Recommended yes; owner confirms dead upstream code in the fork is acceptable.
2. Reference plugins on the cx rev means their wasm fixtures are rebuilt once (byte changes, same pixels checked
   by goldens). Recommended yes.
3. Whether the kit's GPU binding layout (`craft-plugin-wgpu` prelude) becomes a documented, versioned SDK contract
   now (recommended: yes, versioned with `craft_plugin::API`).
