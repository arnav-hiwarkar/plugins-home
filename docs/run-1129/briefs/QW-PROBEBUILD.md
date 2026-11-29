id / size / lane type: QW-PROBEBUILD / S / quick    deps: S-ECADAPT, S-ECADAPT-REG    (board Later: `aux` native flake)
repo(s) and base: ec, origin/plugins
goal: parallel tests never load a probe library another test process is rebuilding
design: none
owns: crates/plugin/tests/support/build_plugin.rs
reads: build_plugin.rs; tests/it/render.rs `native_probe`, `probe_native`; support/process_dir.rs (file lock use);
  support/native_helper.rs
tests: `two_builds_of_one_probe_return_private_copies` (two calls give files neither build rewrites);
  `an_effect_reads_the_depth_and_normal_of_a_3d_precomp_sandboxed_and_native` stays green
packages: effectcraft-plugin    filter: test(aux) | test(native)
done when: build and copy happen under one file lock and each process loads its own copy; the aux tests pass three
  times under load
not in scope: the helper staging, kit testing code, ember's harness
