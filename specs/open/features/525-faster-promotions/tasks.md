# Tasks - feature 525, a promotion loses little time to a failure that no change caused

Each task is a file of its own in `tasks/`, which holds its title, its waits and its plan section. T01 (a failed test is run again) and T02 (what
takes seconds runs first) come first and wait on nothing; T06, the measurement, can run beside them. `plan.md` says which task carries which
requirement, and what waits on what.

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
