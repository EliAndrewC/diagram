# Implementation Plan: the comments in the Rust code, gone through file by file

**Date**: 2026-12-22 | **Spec**: `spec.md` (the standard, S1 to S16, is there and is not repeated here)

## Summary

T01 rewrites the comments of four files as a trial. T02 is the GM's answer to it. The rest is phase 2: 85 batches, each one builder's,
listed in "The batches" below and filed as tasks once this plan is reviewed (D8). None can be handed out until T02 is ticked. No code
changes, so every task but T02, the session's own, is built in a light tree.

**The before-and-after examples for the GM are written to `specs/505-code-comments/trial-examples.md`** (D4).

## Rules Check

- **The historical grounding bookends**: N/A, no map changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, no map changes.

## Decisions

### D1 What holds phase 2 until the GM has answered

- Each phase 2 task's box line opens `(waits: T02 lands)`. The scheduler reads that clause for a task with no queue line
  (`rust/guard/shared/queue/src/builder_queue/readings.rs`) and adds it to a queue line's own waits
  (`rust/guard/shared/queue/src/builder_queue/lined.rs`), so it holds either way while T02's box is open.
- Its queue line says `waits=T02` too, which holds until T02's tick has reached `develop`, where a builder's tree starts
  (`rust/guard/shared/queue/src/builder_queue.rs`). The changed standard is then in that tree as well.
- T02's own queue line says `waits=T01,session`: `session` is never handed to a builder. The coordinating session ticks the box, by
  T02's section below.
- Not `waits=GM`: that ends as soon as the question is marked reviewed, whatever he answered, and holds nothing while no question is
  open (`rust/guard/shared/queue/src/builder_queue/gm.rs`). Not `make pool-hold`: it is kept outside git and ends when a tree is taken.
- While `spec.md`'s Status reads Draft, the scheduler offers no task of this feature that has no queue line
  (`rust/guard/shared/queue/src/builder_queue/unqueued.rs`). So T01 needs its queue line to start, and T02's is written before that
  Status is opened, or a builder could be handed T02.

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
for that one dispatch in each batch. CHOICE: no defined reader agent, which needs a compiled change first.

### D4 Where the records go

- `specs/505-code-comments/trial-examples.md`, by T01: for each of the four files a chosen set of comments, easy and hard, as they
  were and as they are; what was removed; and where each reason that left the code now stands (FR-005).
- `specs/505-code-comments/batches/T<nn>.md`, or `<feature>-T<nn>.md` there for a batch filed in a successor (T02, step 4), one for
  each task, T01 included: the files read; the count before and after, with each counted line left standing and the rule that allows
  it (FR-010); the marker counts before and after; the reader's report and the answer to each finding. T01's also holds the search every later batch counts with, written out as one command.

### D5 A crate too large for one batch

FR-007 has the parts of a split crate land together. Each part is a task. Every part but the last is
queued as a `build-half`, whose hand-in is kept off `staging` until a closing half takes it
(`rust/gate/crates/land_hand_in/src/hand_in/staged.rs`). The last is queued as the `closing-half` of all the crate's parts: its tree
starts with the others' work applied, its builder does the last part, and the crate lands as one commit. The other parts name
separate files, so they can be built side by side. Here `build-half` means only that: a part's one handoff is its D4 record.

The last part is every file of the crate that no other part's record names as read. So a file added meanwhile, or left unread, is still read.

### D6 The batches

Counted 2026-12-22 on commit e1f6020b2e, method: over the `.rs` files `git ls-files` lists, less `docs/records/measurements/`, the bytes
of each file and of its lines whose first characters are `//`, each file placed in the nearest directory above it that holds a
`Cargo.toml` (`rust/parked/` as one). It finds 111,237 comment lines, 10.8 MB of 39.1 MB, in 3,729 files: T01 has four, the 85 batches the rest.

- A batch has two bounds, both GUESSES: 180 kB of comments, which its builder rewrites, and 600 kB of whole files, which it reads, since
  S11 and FR-009 ask whether each comment matches its code. At about 4 bytes a token, itself a GUESS, 600 kB is 150,000 tokens, half of
  the 300,000 at which a builder is stopped.
- A crate over either bound is split, 26 with `rust/parked/`; smaller ones share a batch with crates near them.
- T02 corrects both bounds from what T01's builder used, before anything of phase 2 starts (its step 4).
- `rust/parked/` is last: its two tasks wait on every other batch by their box lines.
- The queue lines name their files, so the queue hands no batch out while a builder holds a task on the same files, nor the reverse.

### D7 What is noticed on the way

A possible bug (FR-009) is filed with `make task-add` in the open follow-ups feature, not here, and named in the batch's record. CHOICE:
this feature's own ids are nearly all taken (D8). A part queued as a `build-half`, 34 of the 85 batches, is refused that command
(`rust/gate/crates/task_add/src/task_add/held.rs`): it puts the bug in its report as `NOT filed: <line>` and in its batch record, and the
coordinating session files it.

### D8 Filing the batches

`make task-add` in a paperwork tree puts each box onto `staging` and `develop` at once (477 T542), so the batches are filed once this plan
is FAITHFUL, not before. CHOICE. Each row is one task, `KIND=docs/tooling`, its title `(waits: T02 lands) the comments of <the row, its
paths in full> made to follow spec 505's standard as it then stands (plan D2)`; the two of `rust/parked/` open
`(waits: T02-T<the last other batch> land)`, and row 85's ends "and, last, every `.rs` file no batch record names read or filed (plan,
'The batches', row 85)".

A feature may hold 99 ids, withdrawn ones counted (`rust/gate/crates/task_add/src/task_add/cap.rs`). T01, T02 and the batches take 87. The
12 left are for T02's correction, a task for the trial's files where a rule changes, and any batch row 85 adds.

`make queue-add` runs only in the coordinator's tree, so the lines are the coordinating session's:

- T01, at once: `make queue-add F=505 T=T01 KIND=fix FILES="<its four files>"`.
- T02, at once: `make queue-add F=505 T=T02 KIND=fix WAITS="T01 session"`.

The batches' lines are written between T02's steps 4 and 5, since a line's tasks and kind cannot be changed once it stands. Until
then each batch's box line holds it (D1).

- a row that is no part: `KIND=fix FILES="<its paths>" WAITS=T02`.
- a part but the last: `KIND=build-half FILES="<its paths>" WAITS=T02`.
- a crate's last part: `T=<all the crate's parts> KIND=closing-half CRATE=<the crate> WAITS=T02` (D5).

## The batches

Files, kB of comments and kB of whole files, by D6's count; each path is under `rust/`, but for `tests/fixtures/`. `1/3` is
part 1 of 3, and `the rest` every other file of the crate.

| | what it reads | files | comments | whole |
|---|---|---:|---:|---:|
| 1 | guard/shared/base, 1/2: src/builder_pool.rs, src/layout, src/session, src/testkit, src/tool.rs, src/wait | 16 | 80 | 262 |
| 2 | guard/shared/base, 2/2: the rest | 70 | 149 | 468 |
| 3 | guard/shared/queue, 1/3: src/builder_queue/policy/tests, src/builder_queue/repairs | 41 | 155 | 499 |
| 4 | guard/shared/queue, 2/3: src/builder_queue.rs, src/builder_queue/policy.rs, src/builder_queue/readings, src/builder_queue/tests, src/handout | 30 | 138 | 367 |
| 5 | guard/shared/queue, 3/3: the rest | 45 | 179 | 418 |
| 6 | guard/shared/lane, 1/2: src/lane_log, src/lane_wake | 30 | 147 | 360 |
| 7 | guard/shared/lane, 2/2: the rest | 49 | 165 | 428 |
| 8 | guard/shared/records, 1/2: src/features/archive | 21 | 77 | 248 |
| 9 | guard/shared/records, 2/2: the rest | 33 | 112 | 409 |
| 10 | guard/shared/tree_walk, 1/2: src/tree/program, src/tree/tests | 18 | 89 | 302 |
| 11 | guard/shared/tree_walk, 2/2: the rest | 30 | 121 | 362 |
| 12 | guard/shared/event_log, guard/shared/hooks (less T01's house_style_hooks.rs) | 45 | 172 | 537 |
| 13 | guard/shared/set_down, guard/src | 38 | 128 | 465 |
| 14 | guard/shared/check_rounds | 32 | 94 | 450 |
| 15 | guard/session, 1/3: src/guards/builder_confine_hooks, src/guards/pool_idle_hooks | 37 | 139 | 383 |
| 16 | guard/session, 2/3: src/guards/coordinator_hooks, src/guards/escalation_hooks | 39 | 140 | 477 |
| 17 | guard/session, 3/3: the rest | 35 | 123 | 477 |
| 18 | guard/command_rules, 1/2: src/guards/context_cap_hooks, src/guards/gate_write_hooks | 15 | 91 | 277 |
| 19 | guard/command_rules, 2/2: the rest | 29 | 121 | 446 |
| 20 | guard/tree_rules | 52 | 92 | 428 |
| 21 | guard/run_state | 41 | 131 | 588 |
| 22 | guard/upkeep | 44 | 172 | 546 |
| 23 | gate/crates/lane, 1/2: src/segment | 31 | 83 | 255 |
| 24 | gate/crates/lane, 2/2: the rest | 61 | 114 | 478 |
| 25 | gate/crates/lane_batch, 1/2: src/fixup_carry, src/run/fixup, src/run/stream, src/run/unowned | 50 | 179 | 506 |
| 26 | gate/crates/lane_batch, 2/2: the rest | 65 | 169 | 479 |
| 27 | gate/crates/lane_dispatch, 1/2: src/dispatch/run, src/moot | 53 | 140 | 493 |
| 28 | gate/crates/lane_dispatch, 2/2: the rest | 39 | 159 | 526 |
| 29 | gate/crates/lane_snapshot, 1/2: src/run/snapshot/red, src/run/tests | 37 | 103 | 352 |
| 30 | gate/crates/lane_snapshot, 2/2: the rest | 40 | 117 | 326 |
| 31 | gate/crates/lane_tier | 58 | 165 | 541 |
| 32 | gate/crates/lane_watch (less T01's wake.rs), gate/crates/wait_reply | 47 | 145 | 543 |
| 33 | gate/crates/lane_runner, gate/crates/pool | 51 | 149 | 512 |
| 34 | gate/crates/lane_base, gate/crates/land_base, gate/crates/land, gate/crates/ci | 96 | 159 | 495 |
| 35 | gate/crates/land_carry (less T01's follow.rs), 1/2: src/carry/tests, src/eject_revert | 35 | 86 | 356 |
| 36 | gate/crates/land_carry (less T01's follow.rs), 2/2: the rest | 59 | 150 | 430 |
| 37 | gate/crates/land_hand_in, 1/2: src/hand_in/tests | 34 | 61 | 317 |
| 38 | gate/crates/land_hand_in, 2/2: the rest | 66 | 164 | 433 |
| 39 | gate/crates/land_filing | 64 | 172 | 582 |
| 40 | gate/crates/land_run | 51 | 170 | 540 |
| 41 | gate/crates/task_tree, 1/2: src/builder_tree/layout, src/builder_tree/tests | 47 | 113 | 539 |
| 42 | gate/crates/task_tree, 2/2: the rest | 52 | 155 | 432 |
| 43 | gate/crates/task_brief, 1/2: src/builder_brief | 36 | 125 | 423 |
| 44 | gate/crates/task_brief, 2/2: the rest | 60 | 133 | 487 |
| 45 | gate/crates/task_tick, gate/crates/task_base | 59 | 142 | 513 |
| 46 | gate/crates/task_add, gate/crates/task | 65 | 141 | 514 |
| 47 | gate/crates/plan, 1/3: src/plan/bundle, src/plan/procedure | 27 | 99 | 383 |
| 48 | gate/crates/plan, 2/3: src/plan/lint, src/plan/status, src/plan/tests | 25 | 84 | 346 |
| 49 | gate/crates/plan, 3/3: the rest | 41 | 134 | 525 |
| 50 | gate/crates/reviews, 1/3: src/reviews/owed, src/reviews/prereq | 26 | 111 | 403 |
| 51 | gate/crates/reviews, 2/3: src/reviews/gm_review, src/reviews/ledger_passes | 29 | 100 | 404 |
| 52 | gate/crates/reviews, 3/3: the rest | 35 | 121 | 442 |
| 53 | gate/crates/owed | 40 | 107 | 494 |
| 54 | gate/crates/arbiter, gate/crates/uncited | 47 | 94 | 550 |
| 55 | gate/crates/process_checks, 1/2: src/checks/process_idents/tests, src/checks/process_self_assessment | 33 | 56 | 379 |
| 56 | gate/crates/process_checks, 2/2: the rest | 54 | 127 | 517 |
| 57 | gate/crates/checks, 1/2: src/checks/audit_register, src/checks/documents, src/checks/spec_lint | 28 | 72 | 297 |
| 58 | gate/crates/checks, 2/2: the rest | 45 | 73 | 401 |
| 59 | gate/crates/claims, 1/2: src/claims/commands, src/claims/ports, src/claims/process, src/claims/triage | 25 | 75 | 400 |
| 60 | gate/crates/claims, 2/2: the rest | 54 | 123 | 542 |
| 61 | gate/crates/research, 1/2: src/record | 44 | 64 | 371 |
| 62 | gate/crates/research, 2/2: the rest | 46 | 68 | 409 |
| 63 | gate/crates/bundle, gate/crates/author, gate/crates/downloads | 39 | 81 | 542 |
| 64 | gate/crates/record, gate/crates/archive | 49 | 100 | 585 |
| 65 | gate/crates/pages, gate/crates/tree, browser | 59 | 143 | 584 |
| 66 | gate/crates/registry, gate/crates/cohort, gate/crates/semantic, embed | 69 | 116 | 569 |
| 67 | gate/crates/rustc, 1/3: src/rustc/kept, src/rustc/lint, src/rustc/slot, src/rustc/tests/prewarm.rs | 30 | 177 | 422 |
| 68 | gate/crates/rustc, 2/3: src/rustc.rs, src/rustc/alive, src/rustc/changed.rs, src/rustc/cover, src/rustc/fn_length, src/rustc/phase.rs, src/rustc/prewarm, src/rustc/run.rs, src/rustc/runlock.rs, src/rustc/stale.rs, src/rustc/tests.rs, src/rustc/tests/alive.rs, src/rustc/tests/alone.rs, src/rustc/tests/alone_units.rs, src/rustc/tests/cover.rs, src/rustc/tests/fmtfile.rs, src/rustc/tests/kept.rs, src/rustc/tests/lint.rs, src/rustc/tests/lint_fix.rs, src/rustc/tests/reach.rs, src/rustc/tests/readers.rs, src/rustc/tests/slot.rs, src/rustc/under_load | 34 | 178 | 570 |
| 69 | gate/crates/rustc, 3/3: the rest, and tests/fixtures/rust/fixture/src/lib.rs | 83 | 145 | 571 |
| 70 | gate/crates/measure_time, 1/3: src/measure/sampler, src/measure/where_time | 40 | 160 | 541 |
| 71 | gate/crates/measure_time, 2/3: src/measure/feature_report, src/measure/task_time/book, src/measure/task_time/progress, src/measure/usage_log | 52 | 140 | 578 |
| 72 | gate/crates/measure_time, 3/3: the rest | 64 | 143 | 557 |
| 73 | gate/crates/measure_session | 60 | 119 | 586 |
| 74 | gate/crates/measure_lane (less T01's leftover.rs) | 46 | 116 | 581 |
| 75 | gate/crates/measure, gate/crates/diffrun | 46 | 108 | 528 |
| 76 | gate/crates/trials | 36 | 90 | 589 |
| 77 | gate/crates/core, gate/src, the crates of gate/programs | 98 | 118 | 479 |
| 78 | mode_a, 1/3: src/audit/shared, src/caption_place/index.rs, src/caption_place/search, src/compound/layout.rs, src/diagnostics, src/labels, src/page/held, src/parse, src/raster | 39 | 179 | 595 |
| 79 | mode_a, 2/3: src/audit/armory, src/audit/checks, src/audit/mapmatch, src/audit/program_rules.rs, src/audit/sun.rs, src/caption_place/captions.rs, src/caption_place/tests, src/census, src/compound/emit.rs, src/compound/gen_tests_seat.rs, src/compound/parts.rs, src/place, src/sheet, src/size_table, src/types | 37 | 179 | 544 |
| 80 | mode_a, 3/3: the rest | 59 | 179 | 597 |
| 81 | phases, 1/3: src/driver | 15 | 115 | 300 |
| 82 | phases, 2/3: src/field/build.rs, src/field/dry, src/field/polder, src/seat | 12 | 133 | 274 |
| 83 | phases, 3/3: the rest | 33 | 159 | 366 |
| 84 | parked, 1/2: src/homesteads/fixtures.rs, src/homesteads/rows.rs, src/law, src/ways | 32 | 126 | 398 |
| 85 | parked, 2/2: the rest | 48 | 167 | 569 |

**Row 85, the last to run, also closes FR-001 and SC-006.** The rows were counted at one commit, and files are added and moved while
the batches run. Its builder compares `git ls-files '*.rs'`, less `docs/records/measurements/`, with the files the records in `batches/`
name as read. It reads each file no record names, or, where they are more than its context holds, files them as a further batch.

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
  4. It corrects D6's two bounds from T01's transcript: the tokens each kB of whole file took to read, and each kB of comments to
     rewrite. Where a bound falls, the rows over it are split again. A task keeps its id with a smaller share, and only an added part
     takes a new one, of those left (D8). Each batch so added, here or in a successor, joins the queue waits of both `rust/parked/`
     tasks, as `T<n>` or `<feature>:T<n>`, so that they stay last: their box lines name only the batches first filed. Once the ids
     left are used up and do not suffice, whole crates go to a
     successor feature, all of it before step 5's tick:
     - the session claims the successor (`make claim`) and records it on a `**Successors**:` line of `spec.md`, through the spec's review;
     - it withdraws those crates' boxes here and files all their parts there with `make task-add`, by D8's title without the
       `(waits: T02 lands)` clause, saying "(505's plan D2)" and ending "its record at
       `specs/505-code-comments/batches/<feature>-T<nn>.md`", so that none is written over a record of 505's and row 85 reads them all;
     - it gives each a queue line by D8's forms, but with `WAITS="505:T02"`, since a bare T02 is the successor's own task. No other hold
       covers them, so the successor's Status stays Draft until every line is written.
  5. It ticks this task once he has said to go on and, where he changed a rule, the changed spec is FAITHFUL and step 3's task has
     landed. Nothing else ticks it (D1).

### T02 Filing checklist (in place of the plan review)

1. **Every figure the line names.** None is asked for; the two bounds of D6 are confirmed or corrected.
2. **The population and the share sampled.** No figures: the GM reads the examples chosen from T01's four files.
3. **What it must run before.** Every phase 2 task waits for it; it waits for T01.
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 4 items (whole-file bound, a build half's bugs, T02's tick, unnamed files), applied.
- 2026-12-22, round 2: CHANGES REQUIRED, 2 items (crates sent to a successor, row 85's title), applied.
- 2026-12-22, round 3: CHANGES REQUIRED, 2 items (a successor's titles and records, added batches before parked), applied.
