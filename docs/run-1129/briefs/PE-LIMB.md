id / size / lane type: PE-LIMB / M / normal    deps: architect answer on shape-prop expressions
repo(s) and base: ec, origin/plugins
goal: a new `limb` plugin makes a bendable limb: a stroked shape path between two nulls, bent by an expression (entry 45)
design: ../designs/P1-ENTRIES.md (row PE-LIMB)
owns: plugins/limb/** (new, with its own README.md)
reads: plugins/organiser (layout, pins, api 3); kit plugin-sdk doc_core/motion.rs (SHAPE_PATH, SHAPE_STROKE,
  EXPRESSION); kit plugin-host testing/doc.rs; ec crates/engine/src/docs/edit.rs (expression owners)
tests: `a_limb_is_a_path_between_two_nulls_bent_by_an_expression` (two nulls, path, stroke, one expression, one
  undo step); `doc_check::check_edit` accepts the edit
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the test passes with `cargo nextest run --manifest-path plugins/limb/Cargo.toml` and the reference test
  loads the plugin
not in scope: plugins/README.md, kit or app code. Expressions sit on a layer or effect only: if the layer cannot
  name the shape path's prop from the protocol, stop and report to the architect
