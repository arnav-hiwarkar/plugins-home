# S-SPIKE: SIMD in wasmi, and replies to a parked guest

Throwaway code in `wt/spike` (never committed). Kit at `5045889`, rustc 1.97.1, release builds, Mac.
## What ran
- Plugin: copy of `crates/plugin-host/tests/probe` (identical `lib.rs`) on the kit SDK, `wasm32-unknown-unknown`.
  `probe-simd.wasm`: `+simd128,+bulk-memory,+nontrapping-fptoint` (the flags in `cli/src/build.rs`).
  `probe-nosimd.wasm`: the same without `+simd128`.
- Host: `wasmi` with `default-features = false, features = ["std","validate","stable","portable-dispatch"]`,
  versions 2.0.0 and 2.0.4 (`wasmi`, `wasmi_core`, `wasmi_ir` at the same version), with and without `simd`.
- Operator count (wasmparser 0.228): SIMD build 3353 SIMD operators of 65 kinds, other build 0.

## Q1 SIMD: one module per plugin
| module | wasmi features | 2.0.0 and 2.0.4 |
|---|---|---|
| simd | app set | refused at `Module::new` |
| simd | app set + `simd` | instantiates, describe and render ok |
| nosimd | app set, with or without `simd` | instantiates, describe and render ok |

Exact error: `unexpected SIMD opcode: 0xfd (at offset 0x1d16)`
(`Kind::Wasm(BinaryReaderError { kind: Custom, offset: 7446 })`).
Instantiated runs: `craft_plugin_abi() = 1`, 18 memory pages, describe reply 23331 bytes, invert render
256x256 with 0 of 262144 channel values differing from the expected bits.

Answer: **one module per plugin**, the `+simd128` one. Every wasmi app adds `"simd"` to its wasmi features.
No build change in the kit. Cost seen: the spike host binary grew about 1 MB (3.1 to 4.2 MB on 2.0.0).
Not measured: interpreter speed of SIMD against scalar, or any slowdown of scalar code with `simd` on.

## Q2 reply through a parked guest: re-entry works
`craft.host_call` linked to return `Err(wasmi::Error::host(Parked { request, request_len, bulk, bulk_len, out }))`,
entry through `call_resumable`, state `HostTrap`. While parked the host called the guest's
`craft_plugin_alloc`, wrote the bytes, wrote the four `out` words, and called `resume(store, &[])`.

- Command `read-user` (probe): three parked host calls. The 1 MiB bulk reply was placed while parked
  (memory grew 19 to 36 pages), the guest read it and sent identical bytes back in `write_file`: `Some(true)`.
- Same result on 2.0.0 and 2.0.4, SIMD module, fuel off and fuel on.
- A whole nested `craft_plugin_call` (describe, 23331 byte reply) while parked also worked, and the outer call
  then finished correctly. A nested call that itself makes a host call was not tested.
- wasmi did not refuse re-entry, so fallbacks (a) out buffer with retry and (b) length plus copy import were
  not built or tested. Neither is needed.

## Fuel trap found (host side, matters for slicing)
`consume_fuel(true)`, default lazy compilation, fuel slice 100, 1000 or 20000:
`call_resumable: ran out of fuel while calling a resumable function: required_fuel=64400`. The call dies
instead of parking as `OutOfFuel`. With `CompilationMode::Eager` the same slices finish correctly
(1445, 888 and 53 refills on 2.0.4). A slice of 1000000 worked in both modes.

## Recommended consequence for API 3
- `abi.rs`: **no change** for replies. Keep `host_call(ctx, request, request_len, bulk, bulk_len, out)` with no
  result and guest allocation through `craft_plugin_alloc`. One ABI serves wasmtime and wasmi, parked or not.
- Kit build: keep the current target features; no second artifact, no manifest field for a scalar module.
- wasmi hosts: enable `simd`.
- wasmi hosts that meter fuel and resume: use `CompilationMode::Eager` (load time cost not measured).
- While parked, the alloc call spends the same store fuel: read the remaining fuel, give alloc its own budget,
  then restore it. The spike simply reset the slice.
- If alloc traps or returns null while parked, drop the parked call and the instance (reasoned, not tested).
## Rerun
`cd wt/spike/out && ./host-simd-2.0.0 {load,render,park,park-fuel,park-nested} probe-simd.wasm`
(`SPIKE_SLICE=1000`, `SPIKE_EAGER=1`; `host-nosimdfeat-2.0.0` shows the refusal).
