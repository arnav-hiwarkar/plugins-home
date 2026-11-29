id / size / lane type: DOC-TEXT / M / feature    deps: N-CATe, QW-PRESETVALUES, S-ECADAPT-REG
repo(s) and base: ec, origin/plugins
goal: a plugin reads, sets and keys a text layer's source text through the document API
design: ../designs/P1-ENTRIES.md (EffectCraft gap, DOC-TEXT)
owns: crates/engine/src/docs.rs (text reads and schema), crates/engine/src/docs/edit.rs (text props),
  crates/engine/src/tests/docs.rs
reads: docs.rs around the layer prop reads (`fn property`); docs/edit.rs `set` and `create`; the engine command
  `layer.newText` and the existing text-set command; kit plugin-sdk motion.rs layer kind
tests: `a_text_layers_source_text_round_trips_get_after_set`, `keyed_source_text_reads_back_at_each_key`
packages: effectcraft-engine    filter: test(docs)
done when: both tests pass, `Set` on `text` is one undo step, and `doc_check` accepts the edit against the schema
not in scope: text styling props, animators, kit code, plugins
