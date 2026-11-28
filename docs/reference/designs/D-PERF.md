# D-PERF: plugins as fast as built-ins, native as fast as wasm, a stable runtime

Designer: D-PERF (read-only study, 2026-11-28). Kit read at `wt/cx-runtime` (`a094990`), EffectCraft at
`seed/ec` (`5b4ce23ce`), native branch at `wt/cx-native` (`82e89dc`, kit already merged in).
Paths: `cx/` = `wt/cx-runtime/crates/`, `ec/` = `seed/ec/`. Nothing was built or run. Every number comes
from STATUS.md and study/runtime.md.

Other units already cover some of this work. This design does not repeat them; it only says how they
should be shaped:
- K1-runtime: atomic CPU render, cancel inside host kernels, one deadline per helper call.
- K3-native: shared memory, lanes, legacy serial libraries.
- E1-correct #5: GPU decline remembered per effect.
- E2-branches: lands gpumeasure (GPU counters) and prooffix (WGSL literal).

## 1. Findings

### F1. Simple effects run a guest pixel loop because the host has no small programmable kernel
- tint (`ec/plugins/cookbook/src/tint.rs:23`), spotlight (`handle.rs:21`), ramp (`generate/src/ramp.rs:25`) and
  curves (`curves/src/lib.rs:38`) all declare `Layout::pointwise()` with no plan. On CPU each band is copied into
  wasm memory and back (`cx/plugin-host/src/runtime/wasm.rs:175-203`). On GPU EffectCraft has no program for
  them, because `ec/crates/gpu/src/effects.rs:13-18` needs a plan. So it reads back, runs them on the CPU and
  uploads again (4.5-5.9 ms).
- posterize has WGSL, but its CPU path is a guest `pass` with no reach, so it runs as one band
  (`cx/plugin-host/src/plugin.rs:683`). Each pixel goes through `pass.src.at()` bounds checks
  (`ec/plugins/cookbook/src/kernel.rs:34-40`).
- The 21 host kernels (`cx/plugin-sdk/src/kernels.rs:25`) are fixed functions. Posterize, spotlight, ramp, edges
  and a beam core match none of them. Authors either loop in the guest or write WGSL by hand.
- **Root cause:** no host kernel lets an author describe arithmetic on a pixel and its position. The fusion
  (`kernels/fuse.rs`) and the shape-memoised WGSL generator (`kernels/gpu.rs:195-360`) are already built for
  pointwise ops. They have no general op to carry.

### F2. Copy counts between host and guest
| Path (`plugin.rs`) | Host copies | Into guest | Out of guest | Floor |
|---|---|---|---|---|
| Host-kernel plan (`run_passes`, :559) | 0 | 0 | 0 | 0 |
| Pointwise in place (:421-448, `Io::InPlace`) | 0 | band | band | 1 in + 1 out |
| Bands with halo, not separate (:490-494, `Io::Region`) | 0 | band+halo | band | 1+halo / 1 |
| Separate pointwise with ROI (:461-465, then `Io::Render{blank:false}`) | input→output | input **and** target | band | 1 in + 1 out |
| Guest plan pass (:701, `Io::Pass`) | 0 | src+aux windows | band | same |

- The wasm floor is one copy in and one copy out. Guest linear memory cannot alias host frames without a custom
  `MemoryCreator`, a lot of unsafe code and frames pinned inside guest memory. That is not worth it: the
  zero-copy path is a host kernel (F1).
- The separate pointwise path stages each pixel twice: the target is filled from the input
  (`plugin.rs:461-465`) and then both go into the guest (`runtime/pixels.rs:41-50`, `Target::Copy`). The SDK
  already handles an empty input by working in place (`plugin-sdk/src/effect.rs:344-357`). So sending only the
  target, with `FrameDesc.input = None`, is enough.

### F3. Wasm compile settings
- The kit's `craft-ext build` (`cx/cli/src/build.rs:42`) runs plain `cargo build --target wasm32-unknown-unknown`
  with no `-C target-feature=+simd128`. EffectCraft's xtask passes `simd128,bulk-memory,nontrapping-fptoint`
  (`ec/xtask/src/plugin/mod.rs:19`) and checks the result (`ec/xtask/src/plugin/check.rs:119,302`). So an author
  using the kit tool gets scalar code with no message. The engine side is fine: wasmtime enables SIMD by default
  and `relaxed_simd_deterministic` is set (`runtime/wasm.rs:45`).

### F4. Band sizing
- `bands = (rows/64).clamp(1, threads)` (`plugin.rs:418`, `:683`). A 1080p frame on 10 cores gives exactly one
  band per thread, so one slow band holds up the frame. Uneven work like spotlight (dark outside the light)
  makes this worse. Pointwise bands have no halo, so splitting them four times finer costs nothing but calls.
- For bands with reach, `even_rows.max(reach+1)` (:455) lets the halo be up to twice the band. A reach-32
  effect on short bands copies about 2x the pixels.

### F5. GPU eligibility and declines
- `GpuFx::gpu` uploads before the plugin is asked (`ec/crates/gpu/src/effects.rs:248`, `uploaded()`). If
  `fx_plugin::apply` then declines (`fx_plugin.rs:17,25,38,61`), the upload is wasted.
- `FxTarget::gpu` returns `bool` and drops the prefix it recorded (`effects.rs:249-262`). The pipeline then
  renders one effect on the CPU and retries the GPU from the next one (`ec/crates/render/src/pipeline.rs:1012-1023`).
  With a decline at position j of an n-effect run, steps 0..j are recorded j times and the frame crosses the bus
  about 2j times. The cost is O(j²).
- E1 #5 only stops the same effect being retried on later frames. It does not stop the replay or the
  speculative upload within a frame.

### F6. Uniform and flag traffic on the GPU
- Every dispatch calls `g.buffer_init(.., UNIFORM)` (`ec/crates/gpu/src/context.rs:2330`), creating a new
  buffer. The gpumeasure baseline shows 10 uniform buffers for 10 dispatches.
- Every raw-WGSL plugin effect copies its own loop flag (`fx_plugin.rs:64`, `context.rs:2240`).

### F7. Atomic render (K1 #1): the cheapest shape
- The only path that writes the caller's frame before every band has succeeded is the in-place pointwise branch
  (`plugin.rs:421-448`). Every other path renders into `frames::take` and swaps at the end (:524).
- The fix that adds no copy is to **delete** that branch. Pointwise renders then go through the general path
  with `Io::Region { skip: 0 }`, which has the same counts as `Io::InPlace` (1 in, 1 out, `Target::InInput`). It
  publishes only after `commit`, and the caller's `pixels` stay untouched on error or cancel. K1 should do
  exactly this rather than keep a backup copy of the input.

### F8. One deadline per call
- `budget(call)` is applied per exchange (`plugin.rs:776`). A render with more bands than threads, or a plan
  with many guest passes, gives every band and pass a fresh `limits.work`. A render can therefore run
  `bands x passes x 60 s`.
- K1 #6 fixes only the helper's queue, start and exchange.

### F9. Wasm memory
- Each guest may grow to 3 GiB (`wasm.rs:23`). The pool keeps up to `threads` guests per plugin
  (`runtime/mod.rs:300`), and each one keeps its largest pixel buffer (`wasm.rs:207-221`). Nothing caps the
  total across plugins. Ten plugins on ten threads at 4K could keep tens of GiB committed.

### F10. Cold start
- Compiled modules are cached and authenticated (`plugin-helper/src/wasm_cache.rs:33-55`): 100 ms cold,
  2.3 ms warm. The cold cost lands on the first render of each new version. Nothing compiles ahead of time.

### F11. Native helper (K3)
- The slowdown is in transport: about 234 MB per frame through socket buffers, with bands run one after another
  (study/runtime.md:27). It is not in the ABI.
- With sealed shared memory, the helper's floor is one copy in and one out, the same as wasm. So native can
  match wasm, and it is not needed for speed once F1 lands. Its only reason to exist is code that cannot target
  wasm (third-party C libraries).
- Recommendation: keep native as K3 builds it, with the two changes in §2.8. Drop it from the beta only if K3
  cannot reach 1.2x on Retro CRT.

## 2. Target design

### 2.1 One programmable host kernel: `HostKernel::Map`
This is the design that covers most effects. A Map is a small SSA program of vec4 ops, built in Rust with
operators and shipped inside the plan. There is no new language and no parser.
- **CPU:** the host interprets it one op at a time over a whole row, with registers stored as row-length
  `Vec<Pixel>`. The op dispatch is paid once per row, not per pixel. Each op is a plain slice map, which LLVM
  vectorises.
- **GPU:** each op becomes one WGSL `let` line. The shape key is the op list without constants, and constants
  go to the existing `data` buffer. Warm frames therefore build no shaders, as fused plans do today.
- **Fusion:** a Map with no `Sample` op is pointwise, so it fuses with Curves, Matrix and Blend through the
  existing `fuse.rs`.
- **Neighbourhoods:** `Sample` reads the source at an offset. This covers edges, sharpen and neon's edge field.
  A Map with `Sample` is not fused.

Data type (plugin-sdk `kernels.rs`, new `map.rs`):

```rust
pub const MAX_MAP_OPS: usize = 256;
pub const MAX_MAP_TABLES: usize = 8;

pub type Reg = u16;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Src,
    Aux,
    Pos,
    Const(u16),
    Add(Reg, Reg), Sub(Reg, Reg), Mul(Reg, Reg), Div(Reg, Reg),
    Min(Reg, Reg), Max(Reg, Reg), Pow(Reg, Reg), Step(Reg, Reg),
    Floor(Reg), Fract(Reg), Abs(Reg), Sqrt(Reg), Exp(Reg), Sin(Reg), Cos(Reg),
    Clamp(Reg, Reg, Reg),
    Mix(Reg, Reg, Reg),
    Dot3(Reg, Reg),
    Length2(Reg),
    Swizzle(Reg, [u8; 4]),
    Merge(Reg, Reg, u8),
    Lut(Reg, u16),
    Sample(Reg),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Map {
    pub code: Vec<Op>,
    #[serde(default)]
    pub consts: Vec<Pixel>,
    #[serde(default)]
    pub tables: Vec<Vec<Pixel>>,
}
```

These rules go in doc comments on `Op` (public SDK item, so doc comments are allowed):
- Register `k` is the result of `code[k]`. The output is the last register.
- `Src` is the source pixel and `Aux` the aux pixel.
- `Pos` is `[x+0.5, y+0.5, 0, 0]` in the plan frame's pixels.
- `Dot3` and `Length2` (of `.xy`) put their scalar in all four lanes.
- `Swizzle` lane codes: 0-3 pick a lane, 4 gives 0.0, 5 gives 1.0.
- `Merge(a, b, mask)` takes lane i from b when bit i of mask is set.
- `Lut(r, t)` samples table t at lane 0 of r, clamped to [0,1], with linear interpolation (the same rule as
  `pointwise::curve`).
- `Sample(r)` reads the source at `Pos + r.xy`, nearest, and gives transparent outside the image.

These rules are defined so CPU and GPU give the same result:
- `Div` gives 0 where the divisor is 0.
- `Sqrt` and `Pow` clamp their base to at least 0.
- `Step(e, x)` is 1 where `x >= e`.

Validation goes in `HostKernel::check`, at the boundary only. It requires:
- `code.len()` in `1..=MAX_MAP_OPS`;
- every `Reg` less than its own index;
- `Const` indices less than `consts.len()`;
- `Lut` table indices less than `tables.len()`, at most `MAX_MAP_TABLES` tables of `2..=MAX_CURVE_POINTS` entries;
- the swizzle lanes at most 5 and `Merge` masks at most 0xF;
- `Aux` only when the pass has an aux image.

`HostKernel::pointwise()` returns true for `Map` only when no `Sample` is present.

Author API (the builder, plugin-sdk `map.rs`). Handles are `Copy` and borrow a builder, so operators work
without `Rc`:

```rust
pub struct MapBuilder { code: RefCell<Vec<Op>>, consts: RefCell<Vec<Pixel>>, tables: RefCell<Vec<Vec<Pixel>>> }
#[derive(Clone, Copy)]
pub struct V<'a> { b: &'a MapBuilder, r: Reg }

impl Map {
    pub fn build(f: impl for<'a> FnOnce(&'a MapBuilder) -> V<'a>) -> Map;
}
impl MapBuilder {
    pub fn src(&self) -> V<'_>;
    pub fn aux(&self) -> V<'_>;
    pub fn pos(&self) -> V<'_>;
    pub fn splat(&self, v: f32) -> V<'_>;
    pub fn vec4(&self, v: Pixel) -> V<'_>;
    pub fn table(&self, entries: Vec<Pixel>) -> u16;
}
impl<'a> V<'a> {
    pub fn floor(self) -> V<'a>;  pub fn abs(self) -> V<'a>;  pub fn sqrt(self) -> V<'a>;
    pub fn clamp(self, lo: f32, hi: f32) -> V<'a>;
    pub fn mix(self, to: V<'a>, t: V<'a>) -> V<'a>;
    pub fn dot3(self, o: V<'a>) -> V<'a>;
    pub fn length2(self) -> V<'a>;
    pub fn rgb_with_alpha_of(self, a: V<'a>) -> V<'a>;
    pub fn splat_x(self) -> V<'a>;
    pub fn lut(self, table: u16) -> V<'a>;
    pub fn sample(self) -> V<'a>;
}
```

Implement `Add/Sub/Mul/Div` for `V op V`, `V op f32` and `f32 op V`; the `f32` side is pushed as a splat
constant. Then add `PlanPass::map(src, out, map: Map) -> PlanPass` (= `PlanPass::host(HostKernel::Map(map), ..)`).

Posterize, rewritten. The WGSL and the guest `pass` are deleted:

```rust
fn layout(&self, cx: &Cx) -> Layout {
    let levels = Settings::read(cx).levels as f32;
    let map = Map::build(|m| {
        let p = m.src();
        ((p * levels + 0.5).floor() / levels).rgb_with_alpha_of(p)
    });
    Layout::pointwise().passes(Plan::new().pass(PlanPass::map(PlanImage::Source, PlanImage::Output, map)))
}
```

Spotlight and ramp:

```rust
let spot = Map::build(|m| {
    let d = (m.pos() - m.vec4([cx_px, cy_px, 0.0, 0.0])).length2();
    m.src() * (1.0 - d / radius).clamp(0.0, 1.0)
});
let ramp = Map::build(|m| {
    let stops = m.table((0..256).map(|i| colors.sample(i as f64 / 255.0)).collect());
    let along = (m.pos() - m.vec4([x0, y0, 0.0, 0.0])).dot3(m.vec4([ax / len2, ay / len2, 0.0, 0.0]));
    along.lut(stops)
});
```

Host CPU evaluator (plugin-host `kernels/map.rs`, new):

```rust
pub(crate) fn row(map: &Map, src: Image, aux: Option<Image>, y: usize, regs: &mut Vec<Vec<Pixel>>, out: &mut [Pixel]);
```
- `regs` is per-thread scratch, allocated once through `each_row`'s `init`.
- Each op is one `for (o, (a, b)) in zip(...)` loop over the row.
- `Src` and `Aux` borrow the input row instead of copying it.
- `pointwise::row` gets a `HostKernel::Map` arm for fused use, and `kernels::run` gets one for `Sample` Maps,
  which read the full-frame `src` (CPU plans run on whole images).

GPU lowering (`kernels/gpu.rs`):
- Add `Form::Map(Vec<Op>)` to `Piece`.
- `source()` emits `let m{k}_{i} = ...;` for each op, with the constants read through `craft_data(at+..)` and
  the tables put after them in `data`.
- `Sample` becomes `texel(src, p + vec2<i32>(floor(r.xy)))`. A `Sample` Map is a single `GpuStep` with entry
  `craft_pointwise`; the same generated shader works with `inputs = 1`.
- Shape equality covers `Vec<Op>` (which is `Hash + Eq`), so a parameter change rebuilds nothing.

### 2.2 Reference plugins move onto plans
- tint → `Matrix` (diagonal gains).
- curves → `Curves` table from its `Luts`, if the semantics match: the host applies the curve to straight colour,
  plus an alpha curve (`pointwise.rs:132-138`). If curves' `Luts::pixel` differs, use a Map with `Lut`.
- posterize, spotlight, ramp → Map.
- edges → Map with four `Sample`s.
- neon → its existing GPU plan with `retro_blur` replaced by host `Blur`, declared with `.passes()` so the CPU
  runs the same coarse plan. This removes the repeated full-resolution edge pass
  (`ec/plugins/retro/src/neon.rs:131-161`). After that, emit and compose become Maps.
- beam → Map core (distance to segment: `clamp(dot)` and `length2`), host `Blur` for the glow, `Blend Add`.
  Anything that needs the beam's per-stroke distortion stays a guest pass behind it.

Dependency: these plugins pin `craft-libs-plugin-beta` 9b93c99 (STATUS/NEXT, and E2 #1). They must first be
re-pinned to the SDK that has `Map`. That is the open decision in §4.

### 2.3 Build flags
- `craft-ext build` adds `-C target-feature=+simd128,+bulk-memory,+nontrapping-fptoint` through
  `CARGO_ENCODED_RUSTFLAGS`. The value is built by appending to any inherited `CARGO_ENCODED_RUSTFLAGS` or
  `RUSTFLAGS`, joined with `\x1f`.
- `craft-ext check` fails if a built module's `target_features` custom section lacks `simd128`. Port the
  section reader from `ec/xtask/src/plugin/check.rs:290-310`.

### 2.4 Bands
One pure function replaces both band formulas:

```rust
pub(crate) fn band_rows(rows: usize, reach: Option<usize>, threads: usize) -> usize {
    let threads = threads.max(1);
    match reach {
        Some(0) => rows.div_ceil((rows / MIN_BAND_ROWS).clamp(1, 4 * threads)),
        Some(reach) => rows.div_ceil((rows / MIN_BAND_ROWS.max(8 * reach)).clamp(1, threads)).max(reach + 1),
        None => rows,
    }
}
```
- Pointwise bands go to up to four per thread. The guest pool stays at `threads`, so concurrency does not change.
- For reach bands, rows ≥ 8·reach whenever the frame allows, so the halo is at most 25 %.
- `copied_band_rows` keeps its staging budget for separate inputs. Its `bands` argument comes from this function.

### 2.5 One deadline per call
`Scope` carries `deadline: Instant`. It is computed once in `Plugin::render`, `run_passes` and `call` as
`Instant::now() + budget(call)` and passed to every exchange. `WasmGuest::call` takes `deadline: Instant`
instead of `budget: Duration` and sets epoch ticks from `deadline - now`. A helper call (after K1 #6) takes the
same `Instant`. Host-call pauses already extend `State.deadline` (`wasm.rs:246-253`), and that stays.

```rust
pub(crate) struct Scope<'a> { pub cancel: Option<Arc<AtomicBool>>, pub memo: Option<&'a Staged>, pub deadline: Instant }
```

### 2.6 Wasm memory: one budget for every guest
State machine per guest: `Fresh → Grown(bytes) → Pooled | Dropped`. Memory is committed only through the
limiter, so the counter is exact.

```rust
pub(crate) struct Budget { committed: AtomicUsize, retained: AtomicUsize, limit: usize, retain: usize }
pub(crate) static BUDGET: LazyLock<Budget> = LazyLock::new(Budget::from_system);

struct Limiter { own: StoreLimits, held: usize }
impl wasmtime::ResourceLimiter for Limiter {
    fn memory_growing(&mut self, current: usize, desired: usize, max: Option<usize>) -> wasmtime::Result<bool> {
        if !self.own.memory_growing(current, desired, max)? { return Ok(false); }
        let more = desired.saturating_sub(current);
        let ok = BUDGET.committed.fetch_update(SeqCst, SeqCst, |c| (c + more <= BUDGET.limit).then_some(c + more)).is_ok();
        if ok { self.held += more; }
        Ok(ok)
    }
    fn table_growing(&mut self, current: usize, desired: usize, max: Option<usize>) -> wasmtime::Result<bool> {
        self.own.table_growing(current, desired, max)
    }
}
impl Drop for Limiter { fn drop(&mut self) { BUDGET.committed.fetch_sub(self.held, SeqCst); } }
```
- `limit` is a quarter of physical memory and at least 2 GiB; `retain` is 512 MiB.
- When the pool takes a guest back (`runtime/mod.rs:299-303`), it keeps it only if
  `retained + guest.bytes() <= retain`. Otherwise it drops it. Dropping frees the memory, and making a new
  instance from the cached module costs microseconds.
- When a grow is refused, the plugin's allocator returns 0. `pixel_buffer` then fails with
  "the frame does not fit in the plugin memory budget" instead of the OS killing the app.

### 2.7 GPU: preflight, keep the prefix, one uniform arena
- `FxTarget::gpu(&mut self, steps: &[FxStep]) -> usize` (in `ec/crates/render/src/accel.rs` or wherever the
  trait lives). It records the longest prefix it can, keeps it as `Held::Gpu` and returns how many steps ran. It
  returns 0 without touching the buffer if the first step cannot run.
- The pipeline does `k += done`, and renders exactly one step on the CPU when `done == 0`.
- `fx_plugin::apply` splits into two functions:
  - `prepare(g: &GpuContext, registered: &Registered, ctx: &EffectCtx, grid: Grid) -> Result<Prepared, String>`
    does the plan, guard, `check`, `compute_pipelines` and `stage.prepare`. It needs no frame on the device.
  - `record(e: &mut Enc, prepared: Prepared, b: GBuf) -> Option<GBuf>`.
- `GpuFx::gpu` runs `prepare` for step 0 from the held buffer's grid, which is known in all three `Held`
  states, before it calls `uploaded()`.

```rust
fn gpu(&mut self, steps: &[FxStep]) -> usize {
    let Some(first) = steps.first() else { return 0 };
    let Ok(head) = preflight(self.e.g, first, self.grid()) else { return 0 };
    let Some(mut cur) = self.uploaded() else { return 0 };
    let mut done = 0;
    for (n, step) in steps.iter().enumerate() {
        let next = if n == 0 { record_prepared(self.e, step, head.take(), cur.clone()) } else { apply(self.e, step.spec.id, &step.ctx, cur.clone()) };
        let Some(next) = next.filter(|_| !self.e.take_missing()) else { break };
        cur = next;
        if let Some(l) = self.levels { cur.img = ops::quantize(self.e, &cur.img, l); }
        done = n + 1;
    }
    if done > 0 { self.held = Held::Gpu(cur); }
    done
}
```
- **Uniform arena:** `Enc` gets `uniforms: Uniforms`. `dispatch_ext` binds a 256-byte-aligned slice instead of
  creating a buffer.

```rust
struct Uniforms { chunks: Vec<wgpu::Buffer>, used: u64 }
impl Uniforms {
    const CHUNK: u64 = 64 << 10;
    fn push(&mut self, g: &GpuContext, bytes: &[u8]) -> (usize, u64, u64);
}
```
  - Writes go through `queue.write_buffer`, which runs before the next submit.
  - Offsets are never reused within one `Enc`, so a submit in the middle of a frame cannot overwrite a slice
    that is still in flight.
  - The alignment is `limits.min_uniform_buffer_offset_alignment`.
- **Loop flags:** `Enc` keeps one flag buffer with one u32 per plugin pass. `read_loop_flag` records the index,
  and there is a single copy at submit (`loop_check` reads them all).

### 2.8 Native (K3, with two reshapes)
1. **Fixed extent.**
   - Linux: `memfd_create(MFD_CLOEXEC|MFD_ALLOW_SEALING)`, `ftruncate`, then
     `F_ADD_SEALS(F_SEAL_SHRINK|F_SEAL_GROW|F_SEAL_SEAL)` before the fd is shared.
   - macOS: `shm_open`, one `ftruncate`, unlink. Darwin refuses to resize a POSIX shm object after its first
     `ftruncate`. K3 must prove this with a fixture test: a second `ftruncate` fails.
   - The size per lane is the call's need rounded up to 64 MiB, not 1 GiB. All lanes share a per-helper budget
     (default 1 GiB) and grow by remapping a new sealed region.
2. **Per-lane cancel without killing siblings.**
   - Each lane's region starts with a 64-byte header holding `cancel: AtomicU32` and `generation: AtomicU64`.
   - The native ABI's `cancelled()` callback reads the header word. The host sets it, then waits a grace of
     `CANCEL_GRACE = 100 ms` for the reply.
   - Only after the grace does it kill the helper. Sibling calls then fail as `Cancelled` if their own flag is
     set, otherwise as `Trap`, which counts as a crash.
   - The lifecycle is one `enum Life { Down, Starting(u64), Up(u64), Stopping(u64) }` under the state mutex.
     Every lease carries the generation it saw and can change `Life` only if the generation still matches. This
     fixes the stale `starting` flag.

Everything else in K3's brief stands.

## 3. Units

The first five give the most value: **P1, P2, P3, P4, P6**. Units that touch the same files must run in order;
they are marked ⚠.

### P1: Map kernel on the CPU (SDK type, builder, validation, host evaluator, fusion)
- Goal: authors describe pointwise and stencil arithmetic as a `Map` that runs in the host with no guest copy.
- Repo: cx.
- Files: `plugin-sdk/src/kernels.rs`, `plugin-sdk/src/map.rs` (new), `plugin-sdk/src/lib.rs` (export),
  `plugin-sdk/src/wire.rs` (`PlanPass::map` only), `plugin-host/src/kernels/{map.rs (new), mod.rs, pointwise.rs, fuse.rs, tests.rs}`.
- Depends on: nothing. In `kernels/mod.rs` it conflicts with K1 #2 (cancel inside kernels); rebase onto K1,
  the conflict is small.
- Accept:
  - `map_validation_refuses_forward_refs_bad_consts_tables_and_aux` (table-driven).
  - `a_posterize_map_matches_the_guest_posterize_on_a_nonuniform_frame` (relation: max channel difference ≤ 1e-6).
  - `a_map_without_sample_fuses_with_curves_and_matrix` (`steps()` returns one `Fused`).
  - `a_sample_map_reads_transparent_outside_the_frame`.
  - Bench: a `map-1080p` case in `examples/suite.rs` (posterize Map) with `pixels_to_plugin == 0`,
    `plugin_passes == 0`, and a median not above `pointwise-1080p`.
- Size: M. Follow §2.1.

### P2: Map lowered to WGSL
- Goal: every Map runs on the GPU from the same plan, and warm frames build no shaders.
- Repo: cx.
- Files: `plugin-host/src/kernels/gpu.rs`, `plugin-host/src/kernels/tests.rs` (gpu section).
- Depends on: P1 (the type).
- Accept:
  - `a_map_lowers_to_one_pointwise_step_and_a_param_change_builds_no_new_wgsl`
    (`wgsl_builds` is unchanged after a second `lower` with different consts).
  - `map_wgsl_defines_div_by_zero_and_negative_sqrt_like_the_cpu` (string relation: the generated source
    contains a `select` guard for every Div and Sqrt op).
  - EC side (in P3): the GPU-vs-CPU parity test of a Map plugin is within the existing 0.009 % budget.
- Size: M. Follow §2.1, GPU lowering.

### P3: Simple reference plugins on plans
- Goal: tint, curves, posterize, spotlight and ramp have no guest pixel loop and no hand-written WGSL; edges is
  a Sample Map.
- Repo: ec.
- Files: `plugins/cookbook/src/{tint,kernel,handle,edges}.rs`, `plugins/curves/src/lib.rs`,
  `plugins/generate/src/ramp.rs`, their goldens and tests, `plugins/*/Cargo.toml` pins.
- Depends on: P1, P2, and the re-pin decision (§4).
- Accept:
  - The existing plugin goldens stay within tolerance.
  - On CPU, each plugin's ratio to its built-in (EC `plugins/bench-app.sh`, the 6 cases only) is ≤ 1.2x.
  - In gpu_bench (from E2), each of the 6 has `plugin_passes > 0` and zero readbacks.
- Size: M. Follow the §2.1 examples.

### P4: Build with SIMD
- Goal: every plugin built with `craft-ext build` uses wasm SIMD, and `check` catches modules built without it.
- Repo: cx.
- Files: `cli/src/build.rs`, `cli/src/check.rs`, and the cli tests.
- Depends on: none.
- Accept:
  - `build_passes_simd128_and_keeps_inherited_rustflags` (unit test on the env builder).
  - `check_refuses_a_module_without_simd128` (port of `ec/xtask/src/plugin/check.rs` `wasm_features` and its test).
- Size: S. Follow §2.3.

### P5: Copy floor for separate pointwise renders
- Goal: each staged pixel enters the guest at most once.
- Repo: cx.
- Files: `plugin-host/src/plugin.rs` (render, separate pointwise branch), `plugin-host/src/runtime/pixels.rs`.
- Depends on: K1 (⚠ `plugin.rs`). The first unit of lane C. Tests go in `plugin-host/tests/it/main.rs`.
- Accept:
  - `a_separate_pointwise_render_stages_each_pixel_once`: `pixels_to_plugin == out_width*rows` for an ROI
    narrower than the frame (today it is 2x).
  - The existing ROI goldens are unchanged.
- Size: S. Send only the target and set `FrameDesc.input = None` when `pointwise && separate && !ignores`.

### P6: GPU preflight and kept prefix
- Goal: a CPU-held buffer is never uploaded for an effect that declines, and a late decline keeps the GPU work
  already recorded.
- Repo: ec.
- Files: `crates/render/src/pipeline.rs` (the GPU-run loop near :990-1023), the `FxTarget` trait file,
  `crates/render/src/tests.rs` (mock target), `crates/gpu/src/effects.rs` (`GpuFx::gpu`),
  `crates/gpu/src/fx_plugin.rs` (`prepare`/`record` split).
- Depends on: E1 #5 (⚠ `gpu/src/effects.rs`) and E2 (gpumeasure counters).
- Accept:
  - Mock-target test `a_decline_at_step_two_of_four_records_steps_zero_and_one_once` (count of GPU calls per
    step ≤ 1).
  - gpu_bench: a "GPU → two CPU-only plugins → GPU" case has one readback and one upload.
  - gpu_bench: a frame-dependent decline case has no rise in `uploads` over the all-CPU case.
- Size: M. Follow §2.7.

### P7: Band sizing
- Goal: bands balance across threads and halos stay bounded.
- Repo: cx.
- Files: `plugin-host/src/plugin.rs` (the band formulas at :418, :455, :683, and the `band_rows` fn with its test).
- Depends on: K1 (⚠ `plugin.rs`); runs after P5.
- Accept:
  - `band_rows_gives_at_least_threads_bands_and_bounds_the_halo` (relations: pointwise bands ≥ threads when
    rows ≥ 64·threads; staged rows ≤ 1.25·rows when rows ≥ 32·reach).
  - Bench: `neighbourhood-bands-1080p` `pixels_to_plugin` does not rise; its median is not above the baseline.
- Size: S. Follow §2.4.

### P8: One deadline per render
- Goal: a render or plan call finishes within one `limits.work`, however many bands or passes it has.
- Repo: cx.
- Files: `plugin-host/src/plugin.rs` (`Scope`, `answer`, `render`, `run_passes`), `plugin-host/src/runtime/{mod.rs, wasm.rs}`,
  `plugin-host/tests/probe/src/lib.rs` (a `spin` effect), `plugin-host/tests/it/main.rs`.
- Depends on: K1 (⚠ `plugin.rs` and `helper.rs` deadline types); after P7.
- Accept:
  - `a_render_whose_bands_together_pass_the_budget_fails_with_the_time_limit`. Probe effect `spin` burns
    `budget*0.4` per band; 4 bands on 1 thread give `Err(Trap(time limit))`, whereas today it is `Ok`.
- Size: S. Follow §2.5.

### P9: Wasm memory budget
- Goal: total wasm guest memory across plugins is capped, and the memory kept in pools is bounded.
- Repo: cx.
- Files: `plugin-host/src/runtime/{wasm.rs, mod.rs}`, `plugin-host/src/lib.rs` (`#[doc(hidden)] pub fn retained_guest_bytes()`).
- Depends on: none. ⚠ conflicts with P8 on `wasm.rs`, so run after P8, or before it and rebase.
- Accept:
  - `guests_of_many_bundles_retain_at_most_the_retain_budget` (8 bundles, large render then small;
    `retained_guest_bytes() <= retain`).
  - `a_grow_past_the_global_budget_fails_the_render_with_a_budget_error` (limit lowered through a
    `#[cfg(test)]` setter, so the app does not crash).
- Size: M. Follow §2.6.

### P10: Uniform arena and batched loop flags
- Goal: one uniform buffer per 256 dispatches and one loop-flag copy per encoder.
- Repo: ec.
- Files: `crates/gpu/src/context.rs` (`Enc`, `dispatch_ext`, `read_loop_flag`, `loop_check`), `crates/gpu/src/guard.rs`.
- Depends on: E2 (counters). ⚠ none with P6 if P6 keeps out of `context.rs`.
- Accept:
  - gpu_bench: `uniform_buffers` < `dispatches` in both scenarios (today they are equal).
  - The `loop_flag_copies` counter is ≤ 1 per encoder.
  - The loop-cap fallback test (an existing guard test) still passes.
- Size: M. Follow §2.7.

### P11: Neon and beam on host plans
- Goal: neon's CPU path follows its coarse GPU plan, and beam gets a GPU plan.
- Repo: ec.
- Files: `plugins/retro/src/{neon.rs, lib.rs, grid.rs}`, `plugins/plasma-beam/src/{lib.rs, render.rs}`, their tests.
- Depends on: P1 and P2 (Map, Sample), and the re-pin.
- Accept:
  - Neon CPU ratio ≤ 2x (from 9.2x) and beam GPU ratio ≤ 1.5x (from 2.7x) in `bench-app.sh` (2 cases).
  - The goldens are within tolerance, and gpu_bench shows `plugin_passes > 0` for beam.
- Size: M. Follow §2.2.

### P12: Precompile in the background
- Goal: the first render of a new plugin version never pays the compile.
- Repo: cx, with a small ec wiring change.
- Files: cx `plugin-host/src/runtime/wasm.rs` (`pub fn warm(bundle: &Bundle) -> Result<(), PluginError>` runs
  `wasm_cache::load` on the compile pool) and `plugin-host/src/lib.rs`; ec `crates/plugin/src/` (the load path
  calls `warm` on a background thread when a plugin is enabled or found at start).
- Depends on: none (⚠ `wasm.rs` with P8 and P9: a separate fn, so it rebases trivially).
- Accept: `a_warmed_bundle_loads_with_no_module_compile` (`module_compiles == 0` on `Plugin::load` after `warm`).
- Size: S.

```rust
pub fn warm(bundle: &Bundle) -> Result<(), PluginError> {
    let wasm = bundle.entry_path().map_err(|e| PluginError::Load(e.to_string()))?;
    WasmModule::load(&name_of(&std::fs::read(&wasm).map_err(|e| PluginError::Load(e.to_string()))?)?, &cache_dir(bundle), || {
        std::fs::read(&wasm).map_err(|e| e.to_string())
    })
    .map(drop)
}
```

### K3 reshapes (no new unit)
Send §2.8 to K3 as review input: sealed extent with the macOS fixture, the per-lane cancel word and grace, and
the `Life` state machine with generation-checked writes. Accept: K3's own checks, plus
`a_cancelled_lane_leaves_a_sibling_call_running` and `a_second_ftruncate_of_a_lane_region_fails`.

### Order and parallel lanes
- Lane A (cx kernels): P1 → P2.
- Lane B (cx cli): P4, parallel to everything.
- Lane C (cx runtime, after K1 lands): P5 → P7 → P8 → P9, all in `plugin.rs`/`wasm.rs`, so in sequence. P12 can
  run parallel to lane C.
- Lane D (ec GPU, after E1 and E2 land): P6 and P10 in parallel; their files do not overlap.
- Lane E (ec plugins, after P2 and the re-pin): P3 → P11.

Benches stay short: each relation names one bench case. Never run a full suite.

## 4. Open product decisions
1. **Re-pin the reference plugins** from `craft-libs-plugin-beta` 9b93c99 to the kit's `plugin-sdk` (or put
   `Map` into craft-libs first). P3 and P11 are blocked until this is decided. Recommendation: re-pin to the
   kit's SDK, which is where the host kernels live.
2. **Native in the beta:** keep it if K3 reaches ≤ 1.2x on Retro CRT. Otherwise turn native plugins off in the
   beta. Once Map exists, wasm with SIMD is the fast path for every reference plugin.
3. **Map op set:** the 27 ops above are enough for every reference plugin. Adding an op later is a minor SDK
   addition, because the shape key and validation are table-driven.
