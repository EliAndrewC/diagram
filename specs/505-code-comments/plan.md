# Implementation Plan: the comments in the Rust code, gone through file by file

**Date**: 2026-12-22 | **Spec**: `spec.md` (the standard, S1 to S16, is there and is not repeated here)

## Summary

T01, the trial, is handed in. T02, the GM's answer, came on 2026-12-22: go on with the rest, no rule changed. The rest is phase 2, in batches
of one builder each. T03 to T11 are its first wave: three batches each of about 220, 440 and 660 kB of files, a row each in
`batch-files.tsv`. What they cost sizes the others, which a later pass packs and files (D8). No code changes, so every batch is built in a
light tree.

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
a queue line.

### D2 A batch: what its builder does

1. Reads, in the spec of 505, "The standard" and FR-002, FR-003, FR-006, FR-009 and FR-010 as they stand at the start; and D3, D4 and D7 here
   (`make plan-section F=505 HEADING=D3`). The rest of the spec and `request.md` are not needed. `trial-examples.md` shows the standard applied.
2. Lists its files: its row's last column, given to `git ls-files --`, the `.rs` files of what that prints. The row's folders are whole, so a
   file added to one since is in the batch; a file gone is not.
3. Counts FR-010's lines and the markers with T01's two searches, unchanged (`batches/T01.md`).
4. Reads each file whole and keeps, rewrites or removes each comment, a file at a time; writes each reason that leaves the code where S14
   says. A process decision is opened only where a reason is about to leave the code for it, or a comment's claim rests on it.
5. Runs `make builder-checks`, which compiles nothing for a change of comments alone. Its reading of the change, and the light tree's
   hand-in after it, refuse a `.rs` file whose code differs once its comments are taken out (SC-004).
6. Has the batch read (D3), mends or answers each finding, counts again, writes its record (D4) and hands in.
7. Too large: a builder past about 230,000 tokens of context (GUESS: what is left holds steps 5 and 6) with files still unread finishes the
   file in hand and goes on to step 5 with what it has done. That much is handed in, and its box ticked. Its record is the handoff: it
   lists the files done and the files left, by path. The builder files no task for those left; the later packing takes them up (D8).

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

### D5 A crate too large for one batch

It is several batches, each landing by itself (FR-007 as amended). Until this amendment a split crate's parts were held off `staging` and landed
as one commit. If a batch is as small as T01's figures say (D6), most crates are several batches, and one crate's would be held off
`staging` for hours while other work changes the same files.

### D6 The size of a batch, from T01

T01's builder ended at 272,362 tokens of context, on 84.7 kB of files with 38.3 kB of comments (measured 2026-12-22 (the context after each call in
its transcript, the bytes of the files at the commit before it), as is the table's second column).

| what | tokens | in a batch |
|---|---:|---|
| the start: rules, brief, spec, request | 55,000 | about 45,000, without what D2 leaves out |
| reading the files | 36,000 | 0.43 a byte of file |
| finding the reasons, rewriting, mending | 91,000 | 2.4 a byte of comment in T01; 1.7 taken for a batch, GUESS |
| checks, reader, record, hand-in | 46,000 | about 26,000, without the guard's refusals and a merge conflict |
| the examples, the plan block and its review | 34,000 | none: the examples are done, and one block serves every batch |

- The 1.7 is T01's 2.4 lowered by how much more history its comments held: 35% of its comment lines were counted by FR-010's search, against 25% in
  the session's sample (observed 2026-12-22, method: `batches/T01.md`'s and `request.md`'s figures divided).
- By those two rates a builder within the 300,000 tokens at which it is stopped takes some 220 kB of files, where the first plan took 600 kB, and
  phase 2 would be some 176 batches where the first plan had 85 (observed 2026-12-22, method: every file packed at 210,000 tokens a batch).
- They rest on one run, which also wrote the examples. So the first wave measures them: at 220 kB they say a builder ends near its stop, and at 440
  and 660 kB that it is stopped before the end. If they are too high, the larger batches show how much one builder can hold; if they
  are right, those hand in what they did and list what is left (D2, step 7).

### D7 What is noticed on the way

A possible bug (FR-009) is filed with `make task-add` in the open follow-ups feature, not here, and named in the batch's record.

### D8 The batches and their filing

- Now: nine batches, T03 to T11, in one filing with this plan. They hold 332 files and 11,100 comment lines of phase 2's 3,740 files and 111,176
  lines (observed 2026-12-22, method: on commit d26e7ba93c, the lines whose first characters are `//`). Phase 2 covers every `.rs` file `git ls-files`
  lists, less T01's four and those under `docs/records/measurements/` (FR-001).
- The rest: once all nine are handed in, a later pass amends D6 with their figures, packs every file no record names as done, and files those
  batches. The files a first batch left are among them. No file is in two batches; a crate that fits is one batch, one too large is several, small
  ones share.
- Their order: the crates of `rust/guard/`, then the gate's for the lane and the landing, then the others, and `rust/parked/` last (FR-007).
- Where the ids of this feature do not suffice, the later pass files the others in its successor.
- The last batch the later pass files closes FR-001 and SC-006: it reads what no record names, a file added or moved meanwhile among them.

## The tasks

### T02 The GM's answer to the trial

- **Approach**: the coordinating session's own. The GM, 2026-12-22, about 2:35 PM Eastern: "If the comments trial is finished and seems to read
  well, then go ahead and just proceed with the rest of the rollout. I don't need to do any further review myself." The session read
  the examples and judged that they read well; no rule changed. The size of a batch is measured by a first wave (D6), and the
  box is ticked once this amendment is reviewed.

### T02 Approach (checklist part A)

1. **The goal, in the world.** The work the GM asked for goes on, by the standard he let stand.
2. **The constraints.** FR-005.
3. **Where each comes from.** G: his words of 2026-12-22, above.
4. **Do they describe the world here?** Yes: the trial is on `staging`.
5. **The order.** Before the first wave is filed.
6. **The exits.** (e) conform as the rules stand.
7. **The search smell.** None.
8. **The budget.** One filing.
9. **Done, measured.** His words are in `request.md`, this amendment is reviewed, and the first wave is filed.
10. **Before moving a constant.** N/A.
11. **Before fitting things into room.** N/A.

### T02 Filing checklist (in place of the plan review)

1. **Every figure the line names.** None is asked for; the size of a batch is measured by the first wave (D6).
2. **The population and the share sampled.** No figures: the session read `trial-examples.md` through its ninth example.
3. **What it must run before.** Every phase 2 task was to wait for it; it waited for T01.
4. **What is left and where filed.** Nothing left.

### T03, T04, T05, T06, T07, T08, T09, T10, T11 Approach (checklist part A)

One block for the nine batches of the first wave: they differ only in their files, a row each in `batch-files.tsv`.

1. **The goal, in the world.** Someone who opens a file of the batch reads why its code is as it is, and nothing of how it came to be.
2. **The constraints.** The spec's standard, S1 to S16, and its marker table; FR-002 (comments alone), FR-003, FR-006 (the reader), FR-009 and FR-010.
3. **Where each comes from.** G: the GM's words of 2026-12-22 that the spec quotes, and "just proceed with the rest of the rollout". O: each
   point the spec marks CHOICE, and the three sizes of a batch (D6).
4. **Do they describe the world here?** The trial says so: its reader's findings were mended and no rule had to change.
5. **The order.** D2's. No batch waits on another; the scheduler does not hand out two of one crate at once.
6. **The exits.** (e) conform as the rules stand. A batch too large for its builder: D2, step 7. Red: what failed recorded and the task
   set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: each comment is read once and kept, rewritten or removed.
8. **The budget.** One landing a batch.
9. **Done, measured.** Its record in `batches/`: every file of its row named as read or as left (D2, step 7), the figures D4 asks, the count before
   and after with the rule that allows each line left, the markers unchanged, the reader's findings answered; and `make builder-checks`, which reads the change as comments alone.
10. **Before moving a constant.** N/A: no code changes.
11. **Before fitting things into room.** N/A.

What a batch notices goes into its record (D7), never into this block: one block serves every batch, and a change to it would owe them all a
new review.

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

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 4 items (whole-file bound, build halves' bugs, T02's tick, unnamed files), applied.
- 2026-12-22, round 2: CHANGES REQUIRED, 2 items (crates to a successor, row 85's title), applied.
- 2026-12-22, round 3: CHANGES REQUIRED, 2 items (successor's titles, added batches before parked), applied.
- 2026-12-22, round 4: CHANGES REQUIRED, 1 item (parts added to parked), applied.
- 2026-12-22, round 5: FAITHFUL.
- 2026-12-22, round 6: not held. The round arbiter accepted the first wave as it stood at 58edb2473f and asked for T12 (`arbiter.jsonl`).
