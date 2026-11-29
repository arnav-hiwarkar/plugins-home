id / size / lane type: PE-TEXT / M / normal    deps: DOC-TEXT
repo(s) and base: ec, origin/plugins
goal: a new `type-beats` plugin turns a sentence into one text layer per word, keyed on the beat, in one undo step
  (entry 84)
design: ../designs/P1-ENTRIES.md (row PE-TEXT)
owns: plugins/type-beats/** (new, with its own README.md)
reads: plugins/organiser (layout, pins); DOC-TEXT's `text` prop; kit motion.rs `new_layer`, `set_keys`;
  kit plugin-host testing/doc.rs (add the `text` prop to the test schema with `Schema::add_props`)
tests: `a_sentence_becomes_one_text_layer_per_word_keyed_on_the_beat` (word order, key times follow the tempo,
  one undo step); `doc_check::check_edit` accepts the edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the test passes with `cargo nextest run --manifest-path plugins/type-beats/Cargo.toml` and the reference
  test loads the plugin
not in scope: audio beat detection, text animators, plugins/README.md, kit or app code
