# Plugin system work queue

The roadmap through `aad9ac5` is committed. The follow-up research pass was interrupted before its reviews were
written. The four reviews below are open. [STATUS](../STATUS.md) tracks implementation and branches.

## Four open reviews

| Review | Work to record |
|---|---|
| Existing app plugin systems | Review PhotoCraft, AniCraft, SoundCraft, VectorCraft, FigCraft, and upstream EffectCraft. Identify useful behavior, the host path that provides it, and the replacement proof. Check the remaining apps against the capability table in [D-SUITE](reference/designs/D-SUITE.md), including apps with extension points and no shipped plugin host. |
| Shared kit design | Turn the survey into decisions for the SDK, host, and adapter. Resolve which capabilities belong in the core or an opt-in profile, which data belongs in the app, and which code an adapter can reuse. Update D-SUITE and its owner decisions with source references and checks. |
| FilmCraft adoption | Trace clip effects, transitions, project edits, preview, and export through real callers. Write the adapter design and list the host changes, format behavior, and proofs for each stage. |
| EffectCraft completion | Compare upstream, the `plugins` branch, its kit pin, and the `wip/` branches. Identify the reusable parts, remaining gaps, and deletion targets. Attach each finding to an existing roadmap unit or bug, or add one with an in-app acceptance check. |

## What the app survey must preserve

Use the existing [capability inventory](reference/designs/D-SUITE.md#f1-every-app-and-its-plugin-surface) as the
starting point. For each capability, record the app and revision, the code path, the kit contract, the adapter
work, and the proof that must pass before deleting the old implementation.

| App | Behavior to trace |
|---|---|
| EffectCraft | Render and document automation, undo grouping, ScriptUI, panels, tools, and hooks. Compare against the fork and the current kit. |
| FilmCraft | Clip effects, transitions, timeline edits, audio, and export. Identify the app contracts that plugins need. |
| PhotoCraft | Web filters, selection and layer targeting, and live and destructive filter paths. |
| SoundCraft | Real-time audio, transport, latency, session state, and CLAP, VST3, and AU support. |
| AniCraft | Custom eases, frame scripts referenced by saved documents, instance filters, and export. |
| FigCraft | Web plugins, collaborative edits, live canvas widgets, and per-node data. |
| VectorCraft | Web workers, geometry effects, document extensions, importers, exporters, and `.jsx` automation. |
| DesignCraft | Layout reads, preflight, document commands, and print and PDF output. |
| LightCraft | Develop pipeline stages, photo metadata, and export. |
| MaterialCraft | Graph node registration, evaluation, and saved graph data. |
| TextureCraft | Texture channels, mesh maps, brush input, and layer effects. |

Keep loading, lifecycle, packaging, consent, capability checks, and author tooling in the kit. Design the SDK
around app-neutral contracts and profiles, with app schemas and engine bindings in adapters. Evaluate API 3,
DOC-CORE, capability negotiation, web execution, and real-time audio against the survey findings. Record the
owner decisions on scripting, saved plugin references, and third-party audio formats before removing those paths.
Use the [app adoption workflow](WORKFLOWS.md#3-the-app-adoption-workflow-d-suite-3) for each replacement.

## FilmCraft is the next adopter

The design review can start before the adapter. Start the adapter when the shared contracts and EffectCraft
conformance are ready.
Use FilmCraft's command dispatcher and undo, a stable plugin instance ID and project data, and the app's panel
and tool registration. Trace the static `EffectDef` registry into effect selection, persistence, preview, and
export before choosing how to add plugin definitions. Specify load, save, and recovery when a plugin is absent.

Use an unchanged EffectCraft glow binary to prove the raster profile across apps. Add the unchanged wipe when
the shared transition role and EffectCraft reference wipe land. The roadmap puts that role in Phase 3. Verify
both proofs through real editing, save and reopen, and export. Scope timeline document commands, audio, and
plugin import and export by profile. Real-time audio can follow the raster proof.

## Finish EffectCraft

Use [Phase 0](ROADMAP.md#2-phase-0-foundation-no-new-capability-everything-after-depends-on-it) for the pin and
foundation work. Review `wip/integrate` and `wip/correct` before starting fresh. Bring across lifecycle, panel
forwarding, GPU execution, load validation, cancellation, and the store API from the kit. Finish export hook
coverage, autosave identity, undo, and GPU decline handling. Port the 13 reference plugins and use one author
toolchain. Prove package install, app rendering, and plugin versus built-in performance. The live catalogue
install proof stays open while signing is deferred.

Use [the After Effects capability map](AE-PLUGINS.md), [the roadmap](ROADMAP.md), and [the bug register](BUGS.md)
for the remaining work. Check document edits, time and layer reads, masks, and render dependencies first. Then
work through performance, effect and transition roles, audio, import and export, UI, named outputs, GPU state,
text and geometry, simulation, and inference. Tie each capability to a proof plugin and an app workflow.

## Catalogue signing is deferred

The owner deferred re-signing and signing-key work. Continue keyless catalogue validation and package checks
independently. The current serial and expiry are in [STATUS](../STATUS.md#catalogue). The live catalogue release
check in [F0](ROADMAP.md#2-phase-0-foundation-no-new-capability-everything-after-depends-on-it) remains open.
