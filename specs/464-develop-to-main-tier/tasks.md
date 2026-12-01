# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T177 the tier review of batch lane-50: the fix-up 05e00b3437's own finding f86 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - In `rust/gate/crates/rustc/src/rustc/tests/target_lock.rs`, the new test `a_wide_call_past_the_ceiling_says_so_and_takes_its_slot` has a doc line and a name saying the call "says so on stderr", but it only asserts `around(...).is_some()`. It runs slot.rs 384 for the coverage count, but it would still pass if the ceiling notice were deleted or reworded, so it does not check the behavior it names. Fix: hand the notice to the test and assert it contains "taking a build slot anyway". `target_first` writes it to stderr with `eprint!`, so one way is to call `wait_free` with a `say` closure that records the line, as the neighbouring test does, alongside the `around` call. The other way is to rename the test and reword its doc line so they claim only that the slot is taken.
      research: rendering
