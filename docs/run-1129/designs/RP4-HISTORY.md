# RP4-HISTORY: param history when a param has an expression (RP-4)

**Problem.** `Cx::param_history()` lets a simulation key its checkpoints. It must change whenever any value the
effect's params can take at any time may change, and stay put otherwise. EffectCraft answers it in
`render/src/fx_host.rs` `param_history` (about line 206) as a hash of the effect group's `Debug` text, or `None` when
any param has an expression. With `None`, Ember and every sim plugin re-simulate from frame 0 on every frame.

**Decision.** With an expression, the history is `hash(group Debug, comp_content_key(effects, project, comp))`, where
`comp` is the comp holding the layer.
- `disk_cache::comp_content_key` is already the expression-aware content key the disk cache trusts:
  - It covers every layer of the comps an expression can reach, and their markers.
  - It covers the comps and footage named by literal names, or the whole project when a name is computed.
  - Since REG step 4 it takes the registry.
  - It does not depend on time, which is what a history needs.
- Without an expression, today's hash stays. Existing checkpoints keep their keys.
- The key is conservative: any edit the comp's expressions could see invalidates the checkpoints. That is correct, and far cheaper than `None`.
- **Known limit**, written in the doc comment: a footage file replaced on disk under the same path does not change the key. `comp_content_key` reads no files, and frame entries check their own files. An expression reading footage pixels (`sampleImage`) can therefore keep a stale checkpoint until any edit. Accept it this run.

**Cost.** `comp_content_key` hashes the reached items, so compute it once per comp per `Renderer`: a
`Mutex<HashMap<ItemId, u128>>` field on `Renderer`. A `Renderer` draws one immutable project snapshot, so the memo
never goes stale. Hash only for effects that declare `Read::ParamHistory`. The kit sends `history` only then: check
`host_params_at` in `crates/plugin/src/effects.rs`, and if it calls `param_history()` unconditionally, gate it on the
spec's reads in step 2.

**Kit.** No code. The doc comment of `Cx::param_history` (plugin-sdk `effect.rs:270`) gains the rule: "changes
whenever any value the params can take at any time may change; `None` only when the app cannot tell".

**Steps.**
1. **render (M).** Owns `render/src/fx_host.rs` (`param_history`) and the memo field on `Renderer` (`render/src/lib.rs`). Base: `run/ecadapt-reg` at step 4 or later, for the registry argument. It does not touch `pipeline.rs` (REG step 6 owns `:185`).
   Tests in the render crate:
   - `an_expression_param_keeps_one_history_across_frames`: two times give the same `Some`.
   - `editing_a_layer_the_expression_reads_changes_the_history`.
   - `editing_a_comp_the_expression_cannot_reach_keeps_the_history`.
   - `a_param_without_expressions_keeps_its_history` (the old value).
   - Gate: effectcraft-render.
2. **plugin (M), after S-ECADAPT step 5 and REG step 5.** Owns a new `crates/plugin/tests/it/history.rs` and, if needed, the `host_params_at` gate in `effects.rs`.
   - Test: `ember_with_an_expression_resumes_from_its_checkpoint`. Render frames 47 then 48 of Ember with a wiggle on Birth Rate; the `ck/<hash>` layer data written at 47 is the key read at 48, so frame 48 makes no new checkpoint from frame 0.
   - Gate: effectcraft-plugin.
3. **The in-app proof** "particles with expressions" stays owed for the next run (no windowed app this run).
