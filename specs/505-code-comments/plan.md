# Implementation Plan: the comments in the Rust code, gone through file by file

**Date**: 2026-12-22 | **Spec**: `spec.md` (the standard, S1 to S16, is there and is not repeated here)

## Summary

T01 rewrites the comments of four files as a trial. T02 is the GM's answer to it. The rest is phase 2: 76 batches, each one builder's,
listed in "The batches" below and filed as tasks once this plan is reviewed (D8). None can be handed out until T02 is ticked. No code
changes, so every task but T02, the session's own, is built in a light tree.

**The before-and-after examples for the GM are written to `specs/505-code-comments/trial-examples.md`** (D4).

## Rules Check

- **The historical grounding bookends**: N/A, no map or claim about the world changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

### D1 What holds phase 2 until the GM has answered

- Each phase 2 task's box line opens `(waits: T02 lands)`. The scheduler reads that clause for a task with no queue line
  (`rust/guard/shared/queue/src/builder_queue/readings.rs`) and adds it to a queue line's own waits
  (`rust/guard/shared/queue/src/builder_queue/lined.rs`), so it holds either way while T02's box is open.
- Its queue line says `waits=T02` too, which holds until T02's tick has reached `develop`, where a builder's tree starts
  (`rust/guard/shared/queue/src/builder_queue.rs`). The changed standard is then in that tree as well.
- T02's own queue line says `waits=T01,session`: `session` is never handed to a builder. The coordinating session ticks the box when
  T02's section below is done, and not before.
- T01 waits on nothing.
- Not `waits=GM`: that ends as soon as the question is marked reviewed, whatever he answered, and holds nothing while no question is
  open (`rust/guard/shared/queue/src/builder_queue/gm.rs`). Not `make pool-hold`: it is kept outside git and ends when a tree is taken.
- While `spec.md`'s Status reads Draft, the scheduler offers no task of this feature that has no queue line
  (`rust/guard/shared/queue/src/builder_queue/unqueued.rs`). So T01 needs its queue line to start, and T02's is written before that
  Status is opened, or a builder could be handed T02 once T01 has landed.

### D2 A batch: what its builder does

1. Reads the standard in `spec.md` as it stands at the start, then its files: those its task line names. In a line, `src/x` is the
   file `src/x.rs` and everything under `src/x/`; `src/x.rs` is that file alone.
2. Counts FR-010's lines with the search T01 wrote down, unchanged (D4), and counts the markers of the spec's table.
3. Keeps, rewrites or removes each comment; writes each reason that leaves the code where S14 says.
4. Runs `make builder-checks`, which compiles nothing for a change of comments alone. Its reading of the change, and the light tree's
   hand-in after it, refuse a `.rs` file whose code differs once its comments are taken out (SC-004).
5. Has the batch read (D3), mends or answers each finding, counts again, writes its record (D4) and hands in.

### D3 The reader

FR-006's reader is dispatched by the batch's builder before the hand-in: read-only, given the change, the code and the spec's
standard, and asked for the three faults FR-006 names. `rust/guard/command_rules/src/guards/context_cap_hooks/split.rs` refuses a
builder any agent that is no defined check, unless its prompt states `SPLIT_OK="<reason>"`; its process decision keeps that for a
dispatch the session or the GM has asked of that builder. The session asked for this reader when it ordered this plan; the marker is
for that one dispatch in each batch and for no other. CHOICE: a defined reader agent of its own was not taken, since it needs a compiled change first and T01 is to start at once.

### D4 Where the records go

- `specs/505-code-comments/trial-examples.md`, by T01: for each of the four files a chosen set of comments, easy and hard, as they
  were and as they are; what was removed; and where each reason that left the code now stands (FR-005).
- `specs/505-code-comments/batches/T<nn>.md`, one for each task, T01 included: the files read; the count before and after, with each
  counted line left standing and the rule that allows it (FR-010); the marker counts before and after; the reader's report and the
  answer to each finding. T01's also holds the search every later batch counts with, written out as one command.

### D5 A crate too large for one batch

FR-007 has the parts of a split crate land together, and the queue already has a way. Each part is a task. Every part but the last is
queued as a `build-half`, whose hand-in is kept off `staging` until a closing half takes it
(`rust/gate/crates/land_hand_in/src/hand_in/staged.rs`). The last is queued as the `closing-half` of all the crate's parts: its tree
starts with the others' work applied, its builder does the last part, and the crate lands as one commit. The other parts name
separate files, so they can be built side by side. Here `build-half` means only that: a part writes no mechanism and no handoff
beyond its D4 record.

The last part is every file of the crate that no other part's record names as read. So a file added meanwhile, or left by a builder
that ran out of room, is still read.

### D6 The batches

Counted 2026-12-22 on commit 421d26c82c, method: over the `.rs` files `git ls-files` lists, less `docs/records/measurements/`, the lines
whose first characters are `//`, each file placed in the nearest directory above it that holds a `Cargo.toml` (`rust/parked/` as
one). It finds 111,222 comment lines, 10.8 MB, in 3,728 files: T01 has four, the 76 batches the rest.

- A batch holds at most about 180 kB of comments (GUESS; the largest is 183). A crate above that is split, 24 with `rust/parked/`;
  smaller ones share a batch with crates near them. T01's builder shows what a kB of comments costs in context, and T02 corrects the
  number, and the batches with it, before anything of phase 2 starts.
- `rust/parked/` is last: its two tasks wait on every other batch by their box lines.
- The queue lines name their files, so the queue hands no batch out while a builder holds a task on the same files, nor the reverse.

### D7 What is noticed on the way

A possible bug (FR-009) is filed with `make task-add` in the open follow-ups feature, not here, and named in the batch's record. CHOICE:
this feature holds 78 of the 100 tasks a feature may have.

### D8 Filing the batches

`make task-add` in a paperwork tree puts each box onto `staging` and `develop` at once (477 T542), so the batches are filed once this plan
is FAITHFUL, not before. CHOICE. Each row is one task, `KIND=docs/tooling`, its title `(waits: T02 lands) the comments of <the row> made
to follow spec 505's standard as it then stands (plan D2)`; the two of `rust/parked/` open `(waits: T02-T<the last other batch> land)`.

`make queue-add` runs only in the coordinator's tree, so the lines are the coordinating session's:

- T01, at once: `make queue-add F=505 T=T01 KIND=fix FILES="<its four files>"`.
- T02, at once: `make queue-add F=505 T=T02 KIND=fix WAITS="T01 session"`.
- a row that is no part: `KIND=fix FILES="<its paths>" WAITS=T02`.
- a part but the last: `KIND=build-half FILES="<its paths>" WAITS=T02`.
- a crate's last part: `T=<all the crate's parts> KIND=closing-half CRATE=<the crate> WAITS=T02` (D5).

## The batches

Files, and kB of comments, by D6's count.

| | what it reads | files | kB |
|---|---|---:|---:|
| 1 | rust/guard/shared/base, part 1 of 2: src/builder_pool.rs, src/layout, src/session, src/shape, src/tempdir, src/testkit, src/tool.rs, src/wait | 23 | 103 |
| 2 | rust/guard/shared/base, part 2 of 2: every other file of it | 63 | 125 |
| 3 | rust/guard/shared/queue, part 1 of 3: src/builder_queue/policy/tests, src/builder_queue/repairs | 41 | 155 |
| 4 | rust/guard/shared/queue, part 2 of 3: src/builder_queue.rs, src/builder_queue/facts, src/builder_queue/policy.rs, src/builder_queue/readings, src/builder_queue/tests, src/handout | 32 | 158 |
| 5 | rust/guard/shared/queue, part 3 of 3: every other file of it | 43 | 160 |
| 6 | rust/guard/shared/lane, part 1 of 2: src/lane_log, src/lane_wake | 30 | 147 |
| 7 | rust/guard/shared/lane, part 2 of 2: every other file of it | 49 | 165 |
| 8 | rust/guard/shared/records, part 1 of 2: src/features.rs, src/features/archive | 22 | 92 |
| 9 | rust/guard/shared/records, part 2 of 2: every other file of it | 32 | 96 |
| 10 | rust/guard/shared/tree_walk, part 1 of 2: src/tree/bind, src/tree/program, src/tree/tests | 20 | 104 |
| 11 | rust/guard/shared/tree_walk, part 2 of 2: every other file of it | 28 | 106 |
| 12 | rust/guard/shared/event_log, rust/guard/shared/set_down | 47 | 180 |
| 13 | rust/guard/shared/check_rounds, rust/guard/shared/hooks (less the trial's file) | 44 | 146 |
| 14 | rust/guard/session, part 1 of 3: src/guards/builder_confine_hooks, src/guards/pool_idle_hooks | 37 | 139 |
| 15 | rust/guard/session, part 2 of 3: src/guards/coordinator_hooks, src/guards/escalation_hooks | 39 | 140 |
| 16 | rust/guard/session, part 3 of 3: every other file of it | 35 | 123 |
| 17 | rust/guard/command_rules, part 1 of 2: src/guards/context_cap_hooks, src/guards/gate_write_hooks, src/guards/readme_hooks | 17 | 110 |
| 18 | rust/guard/command_rules, part 2 of 2: every other file of it | 27 | 103 |
| 19 | rust/guard/tree_rules, rust/guard/src | 76 | 160 |
| 20 | rust/guard/run_state | 41 | 131 |
| 21 | rust/guard/upkeep | 44 | 172 |
| 22 | rust/gate/crates/lane, part 1 of 2: src/hold, src/segment | 35 | 95 |
| 23 | rust/gate/crates/lane, part 2 of 2: every other file of it | 57 | 103 |
| 24 | rust/gate/crates/lane_batch, part 1 of 2: src/fixup_carry, src/run/attempt, src/run/fixup, src/run/unowned | 47 | 170 |
| 25 | rust/gate/crates/lane_batch, part 2 of 2: every other file of it | 68 | 178 |
| 26 | rust/gate/crates/lane_dispatch, part 1 of 2: src/dispatch/run, src/review | 56 | 148 |
| 27 | rust/gate/crates/lane_dispatch, part 2 of 2: every other file of it | 36 | 151 |
| 28 | rust/gate/crates/lane_snapshot, part 1 of 2: src/run/snapshot/red, src/run/tests | 37 | 103 |
| 29 | rust/gate/crates/lane_snapshot, part 2 of 2: every other file of it | 40 | 117 |
| 30 | rust/gate/crates/lane_tier | 58 | 165 |
| 31 | rust/gate/crates/lane_watch, rust/gate/crates/wait_reply (less the trial's file) | 46 | 144 |
| 32 | rust/gate/crates/lane_runner, rust/gate/crates/pool, rust/gate/crates/ci | 63 | 160 |
| 33 | rust/gate/crates/lane_base, rust/gate/crates/land_base, rust/gate/crates/land | 84 | 148 |
| 34 | rust/gate/crates/land_carry, part 1 of 2 (less the trial's file): src/carry/tests, src/eject_revert, src/take_main | 44 | 108 |
| 35 | rust/gate/crates/land_carry, part 2 of 2 (less the trial's file): every other file of it | 50 | 128 |
| 36 | rust/gate/crates/land_hand_in, part 1 of 2: src/hand_in.rs, src/hand_in/fixup, src/hand_in/tests | 41 | 105 |
| 37 | rust/gate/crates/land_hand_in, part 2 of 2: every other file of it | 59 | 120 |
| 38 | rust/gate/crates/land_filing | 64 | 172 |
| 39 | rust/gate/crates/land_run | 51 | 170 |
| 40 | rust/gate/crates/task_tree, part 1 of 2: src/builder_tree.rs, src/builder_tree/layout, src/builder_tree/tests | 48 | 133 |
| 41 | rust/gate/crates/task_tree, part 2 of 2: every other file of it | 51 | 135 |
| 42 | rust/gate/crates/task_brief, part 1 of 2: src/builder_brief | 36 | 125 |
| 43 | rust/gate/crates/task_brief, part 2 of 2: every other file of it | 60 | 133 |
| 44 | rust/gate/crates/task_tick, rust/gate/crates/task_base | 59 | 142 |
| 45 | rust/gate/crates/task_add, rust/gate/crates/task | 65 | 141 |
| 46 | rust/gate/crates/plan, part 1 of 2: src/plan/bundle, src/plan/lint, src/plan/procedure, src/plan/tests | 46 | 158 |
| 47 | rust/gate/crates/plan, part 2 of 2: every other file of it | 47 | 159 |
| 48 | rust/gate/crates/reviews, part 1 of 2: src/reviews/ledger_passes, src/reviews/owed | 39 | 160 |
| 49 | rust/gate/crates/reviews, part 2 of 2: every other file of it | 51 | 171 |
| 50 | rust/gate/crates/owed, rust/gate/crates/arbiter | 65 | 165 |
| 51 | rust/gate/crates/process_checks, part 1 of 2: src/checks/decision_quiz, src/checks/process_idents/tests, src/checks/process_self_assessment | 50 | 82 |
| 52 | rust/gate/crates/process_checks, part 2 of 2: every other file of it | 37 | 101 |
| 53 | rust/gate/crates/checks, rust/gate/crates/uncited | 95 | 181 |
| 54 | rust/gate/crates/claims, part 1 of 2: src/claims/carry, src/claims/commands, src/claims/index, src/claims/ports, src/claims/process, src/claims/triage | 32 | 99 |
| 55 | rust/gate/crates/claims, part 2 of 2: every other file of it | 47 | 99 |
| 56 | rust/gate/crates/research, rust/gate/crates/downloads, rust/gate/crates/semantic, rust/embed | 135 | 183 |
| 57 | rust/gate/crates/record, rust/gate/crates/archive, rust/gate/crates/bundle, rust/gate/crates/author | 77 | 165 |
| 58 | rust/gate/crates/pages, rust/gate/crates/tree, rust/gate/crates/registry, rust/browser | 77 | 179 |
| 59 | rust/gate/crates/rustc, part 1 of 3: src/rustc/lint, src/rustc/tests | 75 | 170 |
| 60 | rust/gate/crates/rustc, part 2 of 3: src/rustc/cover, src/rustc/kept, src/rustc/slot | 26 | 154 |
| 61 | rust/gate/crates/rustc, part 3 of 3: every other file of it, and tests/fixtures/rust/fixture/src/lib.rs | 46 | 174 |
| 62 | rust/gate/crates/measure_time, part 1 of 3: src/measure/task_time/progress, src/measure/usage_log, src/measure/where_time | 39 | 140 |
| 63 | rust/gate/crates/measure_time, part 2 of 3: src/measure/sampler, src/measure/task_time/book | 47 | 145 |
| 64 | rust/gate/crates/measure_time, part 3 of 3: every other file of it | 70 | 158 |
| 65 | rust/gate/crates/measure_session, rust/gate/crates/cohort | 77 | 164 |
| 66 | rust/gate/crates/measure_lane, rust/gate/crates/diffrun (less the trial's file) | 59 | 155 |
| 67 | rust/gate/crates/measure, rust/gate/crates/trials | 69 | 159 |
| 68 | rust/gate/crates/core, rust/gate/src, the crates of rust/gate/programs | 98 | 118 |
| 69 | rust/mode_a, part 1 of 3: src/audit, src/page, src/parse, src/types | 43 | 179 |
| 70 | rust/mode_a, part 2 of 3: src/compound, src/diagnostics, src/labels, src/py.rs, src/raster, src/sheet | 45 | 179 |
| 71 | rust/mode_a, part 3 of 3: every other file of it | 47 | 179 |
| 72 | rust/phases, part 1 of 3: src/driver, src/field/build.rs | 16 | 139 |
| 73 | rust/phases, part 2 of 3: src/field/dry, src/field/polder, src/seat, src/sink | 17 | 133 |
| 74 | rust/phases, part 3 of 3: every other file of it | 27 | 136 |
| 75 | rust/parked, part 1 of 2: src/homesteads/fixtures.rs, src/homesteads/place.rs, src/homesteads/rows.rs, src/law, src/ways | 33 | 139 |
| 76 | rust/parked, part 2 of 2: every other file of it | 47 | 153 |

## The tasks

### T01 The trial

- **Approach**: D2 on the four files of FR-004, with D3's reader and both of D4's files. The hand-in is the end of it: showing the
  GM is T02.

### T01 Filing checklist (in place of the plan review)

1. **Every figure the line names.** The count before and after for the four files, in `batches/T01.md`; the examples in `trial-examples.md`.
2. **The population and the share sampled.** Every comment of the four files is read; the examples are a chosen set of them.
3. **What it must run before.** T02 waits for it, and through T02 every other task; it waits for nothing.
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

### T02 The GM's answer to the trial

- **Approach**: the coordinating session's own, no builder's. In order:
  1. It shows the GM `trial-examples.md`, with the four files at hand.
  2. It writes his answer into `request.md`, in his words.
  3. A rule he changes is changed in `spec.md` first, through the spec's review; the trial's four files are then made to follow it, by a
     task filed for that.
  4. It reads how much context T01's builder used, and corrects the size of a batch (D6) if the number does not hold.
  5. It ticks this task once he has said to go on. The tick is what lets phase 2 start (D1), so nothing else ticks it.

### T02 Filing checklist (in place of the plan review)

1. **Every figure the line names.** None is asked for; the batch size of D6 is confirmed or corrected.
2. **The population and the share sampled.** No figures: the GM reads the examples chosen from T01's four files.
3. **What it must run before.** Every phase 2 task waits for it; it waits for T01.
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

