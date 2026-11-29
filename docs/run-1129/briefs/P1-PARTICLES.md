# P1-PARTICLES: particle system v2 (extend Ember). Starts now. Lane Render (archbox).
PATH  `ec/plugins/ember` (extend; keep its saved params loading: add params, never rename). BASE ec `plugins` after the break.
KIT   `Read::Masks` + `Cx::masks()` (emit along a mask path), `Read::Scene` + `Cx::scene()`/`scene_at` (camera-aware 3D emitter and floor), `Read::ParamHistory` + `Cx::param_history()` (checkpoint key, already used), `seed`, `TimeCx`, `Data` checkpoints (existing `ck/` keys).
DO    Emitter kinds point | mask path | layer alpha; colour and size over life as gradients; wind and turbulence; floor bounce in scene space. Checkpoints stay keyed by `fixed_hash(history)`.
TEST  test host: `particles_from_a_mask_emitter_start_on_the_mask_path` (frame 1 of emission: every lit pixel within 2 px of the path), `a_jump_to_frame_48_renders_what_stepping_there_renders` (same seed and params), `a_camera_move_moves_the_floor_bounce` (`Render::scene`).
PROOF in app: Ember v2 emits along a mask under a moving camera; scrubbing back hits checkpoints. Blocked in app by RP-4 (host gives `param_history() = None` when a param has an expression, `ec effects.rs`): name it in the report, do not fix it here.
DEPS  none beyond the break. Touches only `plugins/ember/**`.
