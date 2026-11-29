id / size / lane type: PE-DATA / M / feature    deps: DOC-TEXT
repo(s) and base: ec, origin/plugins
goal: a new `data` plugin draws a bar chart from a CSV file param and makes one comp per CSV row (entries 98, 93)
design: ../designs/P1-ENTRIES.md (row PE-DATA)
owns: plugins/data/** (new, with its own README.md)
reads: plugins/organiser (deep duplicate); kit plugin-sdk wire.rs `Param::file`, `Cx::file`, `Read::File`; kit
  plugin-host tests/it/motion_reads.rs (`a_file_param_is_read_at_render_and_keyed_by_its_digest`); DOC-TEXT's `text`
tests: `a_bar_chart_draws_one_bar_per_csv_row` (a bad row is an effect error, not a panic),
  `templater_makes_one_comp_per_csv_row_with_its_text_and_footage_in_one_undo_step`
packages: effectcraft-plugin    filter: test(every_reference_plugin)
done when: both tests pass with `cargo nextest run --manifest-path plugins/data/Cargo.toml` and the reference test
  loads the plugin
not in scope: chart styling beyond bars, spreadsheet formats, plugins/README.md, kit or app code
