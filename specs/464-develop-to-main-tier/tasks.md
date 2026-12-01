# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T178 the tier review of batch lane-71: the fix-up 91071c6410's own finding f115 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - T37's new "(waits: the GM's answer to plan Q1, ...)" is not a wait the tooling reads. `set_down_hooks.rs`'s `waits()` holds a `(waits: ...)` clause only in the `LANDS` forms ("T88 lands", "a full day after T02-T21 land"); any other text "is no wait". Its GM hold, `asks_the_gm`, reads an `owed`/`kept` `question` row in `specs/463-develop-branch-layout/gm-review.jsonl` naming the task, and 463 has no such file at 91071c6410. So the scheduling policy and the set-down hook can still name T37 as a task to start. Only the line's own prose holds back the push. Fix: file Q1 as a `question` row in 463's GM-review queue whose text names T37 (as 449 T252's does), so T37 is held until he answers.
      research: rendering
