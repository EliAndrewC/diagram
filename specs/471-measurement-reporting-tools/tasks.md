# Tasks - feature 471, the measurement and reporting tools: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 15 boxes, task-time, task-progress, sampler-report and their accounting, renumbered T01 to T15 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 471 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `471 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T11 (462 T511) (451 T511) make task-time books a hand carry to the tree's holder at the run's start (rust/gate/crates/measure/src/measure/task_time/tiers.rs carries(), the last take at or before t0): since 451 T394's dispatch-first order a tree is released at make builder-done and handed to the next task before its carry, so a make carry FROM=<tree> run after that handout is booked to the NEXT task's table, and a make carry COMMIT=<sha> with no FROM is booked to no carry at all (its task's own table then ends at its landing's start, 'no carry found'); read the carried task from the pool log's done row whose commit the carry names, or the done ref (found by 451 T510's builder, 2026-11-27; 72 main-session make carry calls in the 2026-11-27T02:00Z to 14:29Z window)
      research: rendering
- [ ] T16 the plain make events-refile (no BY_BUILDER) would misfile current lines: run DRY on 2026-12-01 over the clone's 49 logs it moves 7,018 lines, 5,977 by the fallback (467 -> 461 2,577, 468 -> 461 1,556, 462 -> 451 617), lines the writer since 451 T161 and T529 filed by their own words; rust/gate/crates/measure/src/measure/event_log/refile.rs's fallback and task-id rules should take only lines written before 451 T26/T56 (a time bound) or refuse a wet run that moves lines newer than them
      research: rendering
- [ ] T17 make task-time reads a session's make carry overlapping ANY gate in flight as held behind it (471 T02, rust/gate/crates/measure/src/measure/task_time/book/gates.rs held_carry): a run keeps no exit code (where_time/columns.rs Run), and a lane run's gate holds the lane's tree, not the clone a session carries into (tree/src/lock.rs), so a clone carry beside a lane gate is booked to that batch though nothing held it - keep a Bash run's failure (PostToolUseFailure) on Run and tie a gate to its tree's clone, then book only a refused carry or one in the gate's own tree
      research: rendering
- [ ] T19 run_cat (rust/gate/crates/measure/src/measure/task_time/book/cats.rs) books a compound 'make docs; make builder-checks' run's unphased remainder as 'record builds and docs', not tests: bucket_of('builder-checks') is 'other', so PRECEDENCE picks docs, and the builder-checks branch (tests) is never reached; found by 471 T06 - its progress fixture with makes [docs, builder-checks] moved the open run's 30 s remainder from the tests row to docs (2026-12-02, make rust-test ONLY=measure::task_time::progress). Rank builder-checks/crate-checks as tests when any target is
      research: rendering
- [ ] T21 a background run that died with no notice is still booked open to the window's end in its minutes: where_time::columns::runs ends a run only at an enqueue row, BgEnd, queued_command or TaskStop, so make task-progress's block rows and make task-time book a dead shell's span to the window end; 471 T07 bounds only its listing (Scene::shell_in_flight, the session's latest Stop or SubagentStop with inflight) - give the booking the same bound (rust/gate/crates/measure/src/measure/where_time/columns.rs, task_time/progress.rs)
      research: rendering
- [ ] T23 make events-refile still leaves 803 lines after 471 T22 placed the own-number qualified ids (2026-12-02, DRY=1, now named by log and task on its left lines): ~110 lane repair ids (r104, r93, r87, r106, r107, r123) booked as tasks, and fallback-marked agent lines whose brief named a bare id of another feature (464's log: 462's T605 128, T621 34; 449's T203 126, T241 49; 474's T069 132) - a rule for each (a repair id to its repair entry's feature and task in l7r-lane/repairs.jsonl; a bare id that exactly one feature other than the log's has, within the brief's dispatch) or a make task-time line counting them unplaced; also: the fallback rule moves 127 lines of 471's log to 461 (471 -> 461 by the fallback) where a task this tree's tasks.md lacks but staging's has, e.g. T22, is read as 461's (rust/gate/crates/measure/src/measure/event_log/refile.rs)
      research: rendering
