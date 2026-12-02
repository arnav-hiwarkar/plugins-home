# History

| When | What |
|---|---|
| 2026-11-12 to 11-21 | First plugin platform beta (`*-plugin-beta` repos, craft-extensions `plugin-beta`: ext-runtime, ext-host, aehost, pshost). Too big; replaced. |
| 11-22 to 11-26 | Craft Plugin Kit, small and sandboxed, inside craft-libs (`pluginkit`, `pk/libs-*`) and EffectCraft (`effectcraft-pluginkit`, `pk/*`). Plugin UI programmes 1 and 2. |
| 11-27 | Kit moved into craft-extensions (`kit`). EffectCraft rejoined with upstream main and the dock UI. Helper process, immutable store, manager, launcher tab, author CLI, measurement. |
| 11-28 morning | Paused. Status written. Four studies of runtime, capabilities, distribution and the adapter. |
| 11-28 day | Parallel run on the Mac (`run-1128`): four designs, 17 units landed in the kit, catalogue re-signed (serial 3), re-sign tool moved to Rust. |
| 11-28 evening | Owner stopped the run: too many parallel units, EffectCraft not yet using the new kit. |
| 11-28 night | New home: `plugins-*` repos on GitHub and Forgejo, old repos labelled OLD, this workspace and its rules. Owner decision: purge every other plugin system; ours is the only one. |
| 11-29 to 11-30 | Run-1129: kit API 3, EffectCraft adapter and 13 packaged plugins, CI run gate (Tier 1-3); 39 units on the board, none proven in the app; stopped 11-30 11:03 IST. |
| 12-01 | Run-1129 retrospective (multi-agent panel, two rounds, five tests): https://claude.ai/artifact/Bsou4wLjg68nNzZZvWqaTi |
| 12-02 | Workspace rebuilt at `~/Projects/artCraft/plugins` on the Mac and archbox: agent setup, committed memory, Rust `ws` tool and guard hooks (ADR 0001). |
