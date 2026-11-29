# QW-CURVESPRUNE (RP-6 rest): Curves drops state of instances it no longer sees
REPO ec. BASE ec `plugins` after the break lands (Curves is on API 3 there through DOC-P). archbox, `-j 2`.
FILES `plugins/curves/src/lib.rs:26` (`controls: Mutex<HashMap<u64, ControlState>>`, never pruned): keep at most 256 instance states, dropping the least recently used (a `last_used: u64` tick per entry, bumped on each call). Only `plugins/curves/**`.
TEST `curves_keeps_at_most_256_instance_states` (touch 300 instance ids through the controls path, map holds 256, and the most recently used id kept its state).
GATE plugin crate `curves` (its own workspace): check, clippy, fmt, nextest.
