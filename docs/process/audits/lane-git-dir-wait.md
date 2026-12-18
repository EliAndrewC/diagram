---
kind: adopted
title: the seconds the lane asks git again for a tree's git dir before it says git could not answer
for: before the lane reads a tree's gate lock - the refused gate's wait (rust/gate/crates/lane_batch/src/run/gate_lock.rs, wait) and the wait on a killed runner's gate before the tree is brought (bring.rs, gate_left) - it asks git for the tree's git dir, and a failed git (no exit 0, or no path) is asked again for up to GIT_DIR_WAIT_S, never read as an empty path whose lock names no holder (462 T637)
measured: unmeasured
first-audit: the next month of the lane's log (l7r-lane/lane.jsonl) and its attempt logs - each stop or refusal naming "could not name its git dir", and, where the lane's events record it, how many asks a git dir took before git answered and the span they took
measurement: none yet of the knob. The need, 2026-12-01 (462 T637): the git dir was read from git's stdout whatever its exit, so a git that could not run under load gave an empty path, the lock read there named no holder, and a gate the lock refused while its holder lived stopped the runner as "no live gate holds it now" - 10 of 10 runs of the lock test with that one git call made to fail; spawns failing under load are measured in this crate by 462 T638
command: make rust-test CRATE=rust/gate/crates/lane_batch ONLY="gate_wait"
falsifier: a stop naming "could not name its git dir" where git answered on a manual retry within a minute after it (the wait too short), or a git dir answered only after more than 10 s of asking in a month (load the wait hides and a profile should see), or the asking showing up in a profile of the lane's work
threshold: any one of them in a month of the lane's batches (GUESS)
cost: none while git answers on the first ask (every case observed); otherwise up to 30 s of a detached runner's time, booked to no task, against a runner stopped and resumed by hand (minutes) or a tree brought under a live gate
last-audited: never
cadence-days: 30
covers: GIT_DIR_WAIT_S
---

462 T637 (`rust/gate/crates/lane_batch/src/run/gate_lock.rs`, `git_dir`). GIT_DIR_WAIT_S = 30 s is a GUESS: a git spawn that
fails under load answers on a later try, and a stopped runner costs a session's notice and a `make lane-start`, minutes, so thirty
seconds of asking is cheap beside it; the asks are spaced by `crate::runner::within`'s own poll. No record states the figure: it is
a knob to move, never a target to defend.

Decided and recorded, each with what was weighed:

- ASKED AGAIN, NOT READ AS NO HOLDER. An empty path read as "no live gate" stops the runner on a gate that may still live, and in
  `gate_left` would bring the tree under it - the wrong outcome either way; asking again costs nothing when git answers.
- STOPPED, NOT GUESSED, AT THE END. Git silent past the wait stops the runner saying whether a live gate holds the tree is not
  known - no change's red, nothing ejected - rather than reading the lock at a guessed path.

Entry written by 462 T637's repair (lane-67): push-checks' audit-register listed `GIT_DIR_WAIT_S` uncovered.
