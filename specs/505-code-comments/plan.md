# Implementation Plan: the comments in the Rust code, gone through file by file

**Date**: 2026-12-22 | **Spec**: `spec.md` (the standard, S1 to S16, is there and is not repeated here)

## Summary

T01, the trial, is handed in. T02, the GM's answer, came on 2026-12-22: go on with the rest, no rule changed. The rest is phase 2, in batches
of one builder each. T03 to T11 were its first wave, at three sizes; what they cost sized the rest (D6). The rest is 121 batches (observed
2026-12-23, method: the rows of the two batch lists): T13 to T99 here, a row each in `batch-files.tsv`, and T01 to T34 of 509, this
feature's successor at the task cap, a row each in its own list (D8). No code changes, so every batch is built in a light tree.

## Rules Check

- **The historical grounding bookends**: N/A, no map changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, no map changes.

## Decisions

### D1 What a batch waits for

Nothing. T02 is ticked before the batches are filed, and no batch needs another's work. A batch's box line names its crates, and the
scheduler holds a task back while a builder's tree is held for another on the same crate
(`rust/guard/shared/queue/src/builder_queue/policy/held.rs`). The first wave's nine are of different crates, none of them changed in a
builder's tree when they were chosen, so all nine can run at once. A crate's own batches, filed later, go out one after another. None needs
a queue line but one. 509's last batch, T34, waits for every other: its box line names 509's T01 to T33, and since a box line cannot name
another feature's task, a queue line in 509 names each open batch of 505, as `505:T<n>`. The coordinating session writes that line, with
`make queue-add` in its own tree, the one place it runs, before any batch of 509 is handed out.

### D2 A batch: what its builder does

1. Reads, in the spec of 505, "The standard" and FR-002, FR-003, FR-006, FR-009 and FR-010 as they stand at the start; and D3, D4 and D7 here
   (`make plan-section F=505 HEADING=D3`). The rest of the spec and `request.md` are not needed. `trial-examples.md` shows the standard applied.
2. Lists its files: its row's last column, given to `git ls-files --`, the `.rs` files of what that prints. The row's folders are whole, so a
   file added to one since is in the batch; a file gone is not.
3. Counts FR-010's lines and the markers with T01's two searches, unchanged (`batches/T01.md`).
4. Reads each source file whole. Of a test file - `tests.rs`, `testkit.rs`, a name that ends in `_tests.rs`, a file in a `tests/` folder - it
   reads every comment with the code that comment speaks of, and more of the file where the comment cannot be judged without it. Keeps, rewrites
   or removes each comment, a file at a time; writes each reason that leaves the code where S14 says. CHOICE: the spec asks that every comment be read,
   not every line of a test. T03, T07, T10 and T11 were done so, with the reader of D3 behind them, and D6 says what it saves. A process decision is opened only where a reason is about to leave the code for it, or a comment's claim rests on it.
5. Runs `make builder-checks`, which compiles nothing for a change of comments alone. Its reading of the change, and the light tree's
   hand-in after it, refuse a `.rs` file whose code differs once its comments are taken out (SC-004).
6. Has the batch read (D3), mends or answers each finding, counts again, writes its record (D4) and hands in.
7. Too large: a builder past about 230,000 tokens of context (GUESS: what is left holds steps 5 and 6) with files still unread finishes the
   file in hand and goes on to step 5 with what it has done. That much is handed in, and its box ticked. Its record is the handoff: it
   lists the files done and the files left, by path. The builder files no task for those left; 509's last batch takes them up (D8).

### D3 The reader

FR-006's reader is dispatched by the batch's builder before the hand-in: a read-only `general-purpose` agent, given the change as a diff, the
new files and the spec's standard, and asked for the three faults FR-006 names. The old files are not given whole: the diff holds every old
comment that changed, and T01's reader spent about 189,000 tokens on both versions of the trial's files (measured 2026-12-22 (the usage lines
of its transcript)). `rust/guard/command_rules/src/guards/context_cap_hooks/split.rs` refuses a builder any agent that is no defined check, unless its
prompt states `SPLIT_OK="<reason>"`; its process decision keeps that for a dispatch the session or the GM has asked of that builder. The
session asked for this reader when it ordered this plan; the marker is for that one dispatch in each batch, and what else the prompt must hold
is at the end of `batches/T01.md`. CHOICE: no defined reader agent, which needs a compiled change first.

### D4 Where the records go

`batches/T<nn>.md` in the batch's own feature, one for each task: every file read, by path; the count before and after, with each counted line
left standing and the rule that allows it (FR-010); the marker counts before and after; each reason that left the code and where it stands;
the reader's findings and the answer to each; what was noticed and where it was filed (D7).

A batch of the first wave opens its record with the figures the rest are packed from:

- the builder's context when the record is written, as `make task-progress` gives it, and once its files were all read and rewritten;
- the bytes of the files done and of their comments, before the change, and the comment bytes after it;
- the comment lines before and after;
- the files left, with their bytes, or that none is left.

A later batch owes only the last of these figures, and says which test files it read by their comments (D2, step 4).

### D5 A crate too large for one batch

It is several batches, each landing by itself (FR-007 as amended). Until this amendment a split crate's parts were held off `staging` and landed
as one commit. If a batch is as small as T01's figures say (D6), most crates are several batches, and one crate's would be held off
`staging` for hours while other work changes the same files.

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
### D6 The size of a batch, from the first wave

This replaces the D6 that rested on T01 alone (`plan-done.md`). Its method is the same, the context after each call in a builder's transcript
against the bytes of its files, over nine batches in place of one.

| batch | kB of source files done | kB of test files done | tests read | context, files all rewritten | context, first hand-in |
|---|---:|---:|---|---:|---:|
| T03 | 136 | 114 | by comment | 207,000 | 270,000 |
| T04 | 131 | 80 | whole | 191,000 | 240,000 |
| T05 | 121 | 87 | whole | 212,000 | 258,000 |
| T06 | 190 | 212 | whole | 297,000 | a second builder |
| T07 | 236 | 176 | by comment | 226,000 | 279,000 |
| T08 | 219 | 212 | whole | 318,000 | a second builder |
| T09, in part | 356 | 3 | whole | 269,000 | 313,000 |
| T10, in part | 276 | 186 | by comment | 265,000 | 293,000 |
| T11, in part | 302 | 66 | by comment | 244,000 | 285,000 |

(Measured 2026-12-23 (the usage lines of the builders' transcripts at the first `make builder-checks` after the edits and at the first
`make builder-done`; the bytes of the files at 6a048de728).)

- **The rate.** The least-squares line through the nine is 110,000 tokens and 450 more for each kB, a test file read by its comments counted at 0.3
  of its size; no batch lies more than 20,000 from it (measured 2026-12-23 (the fit, the 0.3 the best of steps of 0.05)).
- **The size: 220 kB, a test file counted at 0.3**, and at most 450 kB in all. By the line such a builder has all its files rewritten at
  209,000 tokens and, as far off as the worst of the nine, at 229,000, inside the 230,000 of D2, step 7 (observed 2026-12-23, method: the line at 220). The
  seven that reached a hand-in in one builder spent 28,000 to 63,000 more on the way to it (observed 2026-12-23, method: the table's last two
  columns), so the worst case ends at 292,000, under the 300,000 at which a builder is stopped. 450 kB is GUESS: just under the most one builder finished, T10's.
- **What it comes to.** 121 batches, so 121 builder runs where each batch takes one, against 179 at the same rate with every test file read
  whole (observed 2026-12-23, method: the same packing run both ways).

### D7 What is noticed on the way

A possible bug (FR-009) is filed with `make task-add` in the open follow-ups feature, not here, and named in the batch's record.

### D8 The batches and their filing

- Now: nine batches, T03 to T11, in one filing with this plan. They hold 332 files and 11,100 comment lines of phase 2's 3,740 files and 111,176
  lines (observed 2026-12-22, method: on commit d26e7ba93c, the lines whose first characters are `//`). Phase 2 covers every `.rs` file `git ls-files`
  lists, less T01's four and those under `docs/records/measurements/` (FR-001).
- The rest, by T12: 121 batches over the 3,466 files no record named as done, 103,543 comment lines (observed 2026-12-23, method: `git ls-files` at
  7be5211830, less the files the ten records name as done; T03's and T09's records read in their trees, not yet landed). What T09, T10 and T11 left
  is among them. A script put each file in one batch and found none in two, each row read back through `git ls-files --`.
- How they are packed: a crate at a time, its files in the order of their folders, each batch filled to D6's size. No file is split. A crate that
  fits is in one batch. CHOICE: the last piece of a crate that does not fit shares a batch with other crates' last pieces or with small crates, since
  that makes fewer batches and gives no crate more of them.
- Their order: first the crates with no changed `.rs` file in a builder's tree when they were packed (`/diagram/.worktrees/b*`, by `git status`), since a comment
  changed in a file another task is editing costs that task a merge; then the rest. Within each: the crates of `rust/guard/`, then the
  gate's for the lane and the landing, then the others. `rust/parked/` is last (FR-007).
- This feature holds 99 tasks at most, so T13 to T99 are its share and the other 34 are T01 to T34 of 509, its successor (observed
  2026-12-23, method: the rows of each list). This plan and the spec of 505 bind those too; their records stand in 509's own `batches/`.
- 509 T34 is the last. It waits for every other batch of both features (D1), reads its own row and then what no record names, a file added, moved or left meanwhile among
  them, and closes FR-001 and SC-006. What is left beyond D6's size it files as further batches of 509, the last of those then closing the two.

## The tasks

<!-- plan-archive: T02 to T11 moved to plan-done.md, 2026-12-23 (feature 375 FR-044) -->
### T12 The rest packed and filed

- **Approach**: the coordinating session's own, D8's later pass. D6's two rates are set again from the nine records; then the files are packed, a
  crate at a time in D8's order, each file no record names as done in one batch; the plan and the batch list are amended, reviewed, and the
  batches filed in one filing.

### T12 Approach (checklist part A)

1. **The goal, in the world.** Every Rust file of the repository is read by a batch, not only the first wave's.
2. **The constraints.** FR-001, FR-007 and SC-006.
3. **Where each comes from.** G: "literally all of it, just going file by file". O: the size of a batch.
4. **Do they describe the world here?** The nine records say what a batch costs.
5. **The order.** After T03 to T11 are handed in, since their figures and the files they left are its input.
6. **The exits.** (e) conform as the rules stand. Ids that do not suffice: the successor (D8).
7. **The search smell.** None: one packing by the measured rates.
8. **The budget.** One filing.
9. **Done, measured.** Every `.rs` file FR-001 covers is named as done in a record or stands in one row of the batch list, by a command that
   compares the two with `git ls-files`.
10. **Before moving a constant.** N/A: no code changes.
11. **Before fitting things into room.** N/A.

### T12 Filing checklist (in place of the plan review)

1. **Every figure the line names.** None but the nine tasks it waits for.
2. **The population and the share sampled.** No figures of its own.
3. **What it must run before.** Nothing stands behind it yet: it files what comes after.
4. **What is left and where filed.** Nothing is left once its batches are filed.

### T13 repair r709 (snapshot check-3854 red in rust/guard/shared/tree_walk test, develop red there alone)

- **Approach**: `the_walk_judges_a_python_program_a_read_or_a_write` (`rust/guard/shared/tree_walk/src/tree/tests.rs`, last changed by T13, comments
  alone; the case itself is 451 T31's, 565aff20cf) failed on `python3 -c 'print(1)' && cat p.py | python3 -u`: "read" where "shell" was expected.
  **The cause**: the case means a file that is missing, but the test walks with the real `/tmp` as the shell's directory, and the walk
  rightly reads the file a `cat p.py` names. A session's scratch script stood at `/tmp/p.py` from 2026-12-24 07:38 (a program that
  only reads), so the walk judged it a read. No code of develop or staging is at fault, and the walk is unchanged.
  **The fix**: the test's commands are walked from its own mirror's main directory, a temporary directory that holds no `p.py`; both
  assertions stay as they are.
  **Every other site**: observed 2026-12-24, method: each `/tmp` directory in that file read with its command. The one other relative file
  named there is `python3 x.py`, in the same test, moved too; the others walk git verbs, a `touch` and a
  `python3 -c 'x'`, which read no file by a relative name. The stdin cases further down the file already walk from their mirror.

### T13 Approach (checklist part A)

1. **The goal, in the world.** The crate's tests give one answer whatever stands in `/tmp`, so no session's scratch file reddens develop.
2. **The constraints.** The two assertions and the walk's behavior stay.
3. **Where each comes from.** O: the gate's output (`check-3854.log`, `check-3854-develop.log`) and the file found at `/tmp/p.py`.
4. **Do they describe the world here?** Yes: the file was read where it stood, and its text is a program that only reads.
5. **The order.** At once: the promotion to develop waits on it.
6. **The exits.** Green: the crate's tests pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared/tree_walk"` green.
10. **Before moving a constant.** N/A.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** It breaks a check: the correctness tier's test of this crate, on develop and staging alike.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T13 to T99 moved to plan-done.md, 2026-12-23 (feature 375 FR-044) -->
## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 4 items (whole-file bound, build halves' bugs, T02's tick, unnamed files), applied.
- 2026-12-22, round 2: CHANGES REQUIRED, 2 items (crates to a successor, row 85's title), applied.
- 2026-12-22, round 3: CHANGES REQUIRED, 2 items (successor's titles, added batches before parked), applied.
- 2026-12-22, round 4: CHANGES REQUIRED, 1 item (parts added to parked), applied.
- 2026-12-22, round 5: FAITHFUL.
- 2026-12-22, round 6: not held. The round arbiter accepted the first wave as it stood at 58edb2473f and asked for T12 (`arbiter.jsonl`).
- 2026-12-23, the packing amendment (T12), round 1: CHANGES REQUIRED, 1 item (the last batch's wait on this feature's batches), applied; round 2: FAITHFUL.
