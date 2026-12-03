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

- [ ] T19 run_cat (rust/gate/crates/measure/src/measure/task_time/book/cats.rs) books a compound 'make docs; make builder-checks' run's unphased remainder as 'record builds and docs', not tests: bucket_of('builder-checks') is 'other', so PRECEDENCE picks docs, and the builder-checks branch (tests) is never reached; found by 471 T06 - its progress fixture with makes [docs, builder-checks] moved the open run's 30 s remainder from the tests row to docs (2026-12-02, make rust-test ONLY=measure::task_time::progress). Rank builder-checks/crate-checks as tests when any target is
      research: rendering
- [ ] T23 make events-refile still leaves 803 lines after 471 T22 placed the own-number qualified ids (2026-12-02, DRY=1, now named by log and task on its left lines): ~110 lane repair ids (r104, r93, r87, r106, r107, r123) booked as tasks, and fallback-marked agent lines whose brief named a bare id of another feature (464's log: 462's T605 128, T621 34; 449's T203 126, T241 49; 474's T069 132) - a rule for each (a repair id to its repair entry's feature and task in l7r-lane/repairs.jsonl; a bare id that exactly one feature other than the log's has, within the brief's dispatch) or a make task-time line counting them unplaced; also: the fallback rule moves 127 lines of 471's log to 461 (471 -> 461 by the fallback) where a task this tree's tasks.md lacks but staging's has, e.g. T22, is read as 461's (rust/gate/crates/measure/src/measure/event_log/refile.rs)
      research: rendering
- [x] T24 make events-refile's brief rule is still unbounded after 471 T16/T21 (c58d5ac9d7): a dry run moves 152 lines by it, 147 of them 451 to 452 - check those lines' dates against the writer's landing and bound the brief rule the same way if they were written after it Withdrawn 2026-12-03: already built by d7e6442346 (on main): today's DRY=1 refile moves 0 lines by the brief rule
      research: rendering
- [ ] T25 make events-refile still leaves 504 lines after 471 T23's repair and bare-id rules (2026-12-03, DRY=1 on /diagram/.git/l7r-events): T144 231 in _unassigned (briefs 'Carry out the T144 ledger ruling', 'Arbiter: T144 land ledger refusal' - 8 features have a T144, so no bare id places them), 475's log 111 (T48, T24, T79: bare ids of 11-39 features, some briefs naming another number after 451 T56's writer, which 471 T24 leaves), and 53 lines booked to the taking of main's repair ids r104, r106, r145, r170 whose entries name no feature (land/take_main.rs files feature empty) - a rule giving the taking of main's repairs an owner (464?) or a make task-time line counting them unplaced (rust/gate/crates/measure/src/measure/event_log/refile.rs, refile/by_repair.rs)
      research: rendering
