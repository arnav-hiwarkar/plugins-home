id / size / lane type: PE-TAO / M / normal    deps: none (P1-STROKE landed)
repo(s) and base: ec, origin/plugins
goal: the Stroke plugin draws an extruded stroke along the mask, seen through the comp camera (entry 4)
design: ../designs/P1-ENTRIES.md (row PE-TAO)
owns: plugins/stroke/**
reads: plugins/stroke/src/{lib,path,raster,tests}.rs; plugins/ember/src/draw.rs (comp camera use); kit plugin-sdk
  `Read::Scene` and `Cx` scene; kit plugin-host testing.rs `Render::scene`
tests: `an_extruded_stroke_follows_the_mask_under_the_comp_camera` (a turned camera moves the lit pixels as the
  projection says; with extrusion off the old frame is byte-identical)
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: the new test and the two P1-STROKE tests pass with `--manifest-path plugins/stroke/Cargo.toml`, and the
  default extrusion leaves saved projects' output unchanged
not in scope: GPU path, kit code, plugins/README.md, a tests/frames folder
