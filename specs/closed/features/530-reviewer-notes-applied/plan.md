# Plan - feature 530: what the process reviewer's notes ask for, applied

**Date**: 2026-12-25 | **Spec**: `spec.md`, as changed in its review's round 1

Every "GUESS" below is this plan's own figure, not measured.

## Decisions

### D1 - The store

- **Where**: `/diagram/.git/l7r-note-marks/marks.jsonl`, its lock `marks.lock` beside it. A command takes the lock, writes one whole line at
  the end, and lets it go. Nothing is ever rewritten.
- **A mark's line**, D2's form too: `note`, `state`, `evidence` (a list), `by` (task or session), `utc`, and what its state needs:

  | `state` | needs |
  |---|---|
  | `full` | `evidence` |
  | `unmeasured` | `evidence`; `figure`, or `figure: "none known"` |
  | `partly` | `evidence`, `left`; `as` and `touches` where the rest can be done now |
  | `not-begun` | `as` (`rule`, `text`, `question`, `list`, `tool`) and `touches` (the files) where it can be done now, else `why` not |
  | `waits` | `on`: `reviewer`, `GM: <the question>`, `F529 FR-007`, `F528.T12` or `S123` |
  | `overtaken` | `by_note` or the file, and `quote`, his later words |
  | `no-ask` | `why`: a record, a figure or a correction of what; `carried_by`, the note that holds its concern, where there is one |

- **Evidence** is `<IDENT>.<rule>`, a list's question (`checks.md#5`), a file, or a commit. The command refuses one it cannot find.
- **Commands**: `make note-mark NOTE=RN-233 STATE=... EVIDENCE=... ` sets one. `UNDO=RN-233 WHY=...` writes the mark before the last again. A
  note leaving `full` or `unmeasured` needs `WHY=`. `TAKE="<files>"` takes in batch files, oldest line first: a file with one bad line is
  refused whole, and a line no newer than its note's last mark is passed over and said, so taking a file twice adds nothing.
  `make note-marks` prints the counts, the lists and FR-004's mismatches; `NOTE=RN-233` prints one note's history.

### D2 - The sort's batch files

One line a note, in D1's form, in `/diagram/.git/l7r-handoffs/530-sort/<task>.jsonl`: a builder may write by hand in that folder of the shared
directory and not in the store's, and no sweep takes a folder of that name.

### D3 - The pointer

The words `Answers RN-233 with <rule>` in a bullet of the decision's `history.md`, in the entry that made the rule; in a question list, `Answers
RN-233` on the question's **From** line. The many `RN-` numbers that stand there today only mention a note, so the command counts this form alone.

### D4 - What stood before

- `coverage.jsonl` keeps `id`, `source` and `anchor`; one commit takes `status` and `returns` out of all rows.
- `check process-coverage` loses its status, split and lost-coverage rules (`ledger.rs`, `ratchet.rs`) and keeps the rest, at the push and in
  `make file-staged`. `check process-idents` stops reading the ledger's `by`.
- `make coverage-bundle` takes the notes marked `full` or `unmeasured`, or `IDS=`, with their evidence: a decision's folder, a list or a tool's
  file whole, a commit's message and file list. `make coverage-checked` adds each ruling to the store as a line of `kind: ruling`; no
  `coverage-rulings.jsonl` is made, and the guards that name it stop. The agent's `SPLIT` and `CONCERN` lines give way to one `LEFT` line.
- `REVIEWER_NOTE_NEVER_LOST` is rewritten to match, with rules for the marks and for the pointer.

### D5 - How a sorter works

- **Newest rules**: before placing a note, look for its subject in the headings of the later notes (`grep '^## '` over the parts:
  8 KB, observed 2026-12-25, method: that `grep` piped to `wc -c`).
- **Done already?** Look in the 244 decisions' summaries (`jq -r .summary docs/process/*/ident.json`: 25 KB, observed 2026-12-25, method:
  that `jq` piped to `wc`) and the question lists, then open the rule or tool that seems to answer. In doubt between two of
  these states, take the lesser.
- **528's**: its `findings/*.jsonl` give the `<IDENT>.<rule>` each finding became. Such a note is addressed, that rule its evidence; an open task
  of 528 makes it `waits`. **529's**: `waits`, on the requirement of its spec that holds the note.
- **What answers it?** Where a note raises a concern and names no form, the sorter picks the smallest that meets it: a word changed before a
  rule, a question before a list. A change that answers no note is not placed.
- **`no-ask`** is for a note with no concern of its own, such as a set of "before" figures. In doubt, it has one.

### D6 - The apply batches

Notes that name a file in common in `touches`, or are linked through a third, go in one batch, so no file is in two. Small groups are put
together up to about 8 notes (GUESS). A missing pointer goes with the batch that holds its file; the files that need nothing else make batches
of about 30 (GUESS). A builder marks its notes with D1's command as it hands in.

## The overhaul's questions

**Design**, answered here:

1. *All of them, and the cost?* All 264 are sorted; only what can be done now is applied. The sort is about 680,000 tokens read and 200,000
   written (GUESS, below). The applying is priced on the example page, from the example's own cost and the sort's count.
2. *What is a fault, and when do the trials stop?* A fault counts if it lies in the procedure (a wrong place from the sort, a pointer that does
   not work, two batches on one file, a brief that misleads) or would meet every batch. One in a single note's change does not. Proposed: the
   trials stop after three batches in a row with no fault that counts. This stands on the example page for him to agree to.

**Reference change**, answered when T10 and T11 are done:

3. *His yes?* T10's page, `example.md`. His words and their date are written here.
   He said yes on 2026-12-25, 4:01 PM ET: `request.md`, "yes to the ten examples".
4. *The tools over every piece?* T11 runs them in a throwaway copy before the first trial: each file in `touches` exists, and
   `check process-idents` passes with a pointer written in each `history.md` that will get one.
   T11, observed 2026-12-25, method: T11's own check: every file named exists, and the check finds nothing new with 538 pointers written in 98 files. One fault: `BUILDER_SCHEDULING_POLICY/history.md`
   passes the size limit with its pointers; T18 rolls its oldest entries over first. The marks' commands did not stand yet (T09), so they are untried.

**Trials**: the first apply batches after his yes, one at a time. Answered here after each:

5. *Run as the rollout will be?* Yes, by design: they are its own batches, in the same trees. The first three differ in kind: a decision, a
   question list, pointers alone.
   Observed 2026-12-27, method: the batches' reports (`l7r-reports/530-T<n>.md` of the shared git directory): the same trees and the same kind of
   builder, yes. One at a time, no: T19 was handed out beside T16. T17 then waited on T16, and T18 on T17.
6. *Each fault fixed at its cause?* One line a fault, and the next batch waits until the fix is where it will be used.
   Observed 2026-12-27, method: the faults each report counts. Not every one, and some batches began before a fix had landed:
   - `make note-mark` refused every mark (T13): fixed, T23.
   - A pointer in `history/<nn>.md` was read as missing (T15, T19): fixed, T24.
   - A file the sort missed, the reviewer's twin (T17): fixed, T25.
   - Two notes sorted as plain text that bear on a rule (T17): treated as a rule in that batch; the sort was not gone over again.
   - No `rule:` or the wrong checklist in the brief (T13, T14), no Approach block (T15, T16, T19): put in the task files or the notes, each met
     again before that was done.
   - Wrong places from the sort (T13, T14, T15, T16, T18, T19): each builder left them out or moved them. The sort itself was never mended.
7. *Cheaper and milder?* A table here, a line a trial: minutes, tokens, notes, faults.
   Observed 2026-12-27, method: minutes, review tokens, notes and faults from each batch's report; the task's tokens from
   `make task-time-turns-and-tokens SINCE=2026-12-27T15:00:00Z`. Whether these hold the review's was not checked, so the two are not added.

   | batch | minutes, brief to hand-in | review tokens | the task's tokens, millions | notes | faults that count |
   |---|---|---|---|---|---|
   | T13 | 13 | 228,712 | 11.09 | 8 | 3 |
   | T14 | 10.7 | 226,988 | 7.16 | 5 | 2 |
   | T15 | 8 | 75,675 | 5.98 | 74, pointers alone | 3 |
   | T19 | 5.6 | 85,604 | 3.73 | 59, pointers alone | 3, each met before in T15 |
   | T16 | 14.5 | 263,931 | 7.84 | 6 | 2, one met before in T15 |
   | T17 | 12.5 | 330,387 | 8.88 | 7 | 2 |
   | T18 | about 4 | 69,141 | 3.94 | 97 pointers, its notes not counted | 1, met before in T15 and T19 |

   Cheaper only among the batches of pointers alone (T15, T19, T18). Those that change words (T13, T14, T16, T17) did not get cheaper. Milder a
   little: 3 faults in the first, 1 in the last.
8. *Rule met, and his go?* When question 2's rule is met he is told, and the rest wait for his go, unless he gave it with his yes.
   Observed 2026-12-27, method: the table above: the rule was NOT met, so the terms of his yes were not kept. No batch was free of faults that
   count, T19 ran beside T16, and all seven ran with no go of his asked for between them. No reason for it is on record. No batch is left to hold.
   He is to be told this, with the faults under question 6, and that nobody looked for more notes sorted wrongly as plain text. The coordinator's
   desk wrote on 2026-12-27 that its report tells him. No record that he has been told, and no answer of his, was seen by T26: his answer is
   awaited, and the coordinating session writes it here with its date.

**Rollout**:

9. *What stops it?* A fault that counts stops every batch not yet begun. At most the batches then running are redone.
10. *Is the old form gone?* `make note-marks`: no note without a mark, none that can be done now without a task, no mismatch. No tool reads a
    `status` in `coverage.jsonl`.
    T21, observed 2026-12-27, method: `make note-marks`, and `git grep` of the tools that open `coverage.jsonl`: yes. Of 264 notes none is without a
    mark and none is `not-begun`, and no half is missing (6 were). No row of `coverage.jsonl` holds a `status`, and no tool reads one. 13 of the
    53 `waits` stood on finished work and are `partly` now. Of the 63 marked addressed, 53 have a `CAPTURED` ruling on their mark as it
    stands. The other 10 were mended or marked again after the wave.
    T26, observed 2026-12-27, method: the agent's rulings in the store of marks: the 10 were judged twice, by two agents each time. Both runs rule 6
    `CAPTURED` and 2 `PARTIAL` (RN-125, RN-254), and differ on 2 (RN-123, RN-255), where the stricter ruling is taken. Those 4 are marked
    `partly` with what is left, so each of the 59 notes still marked addressed has its `CAPTURED` ruling (SC-004).

## The sort's batches

Sizes: the notes and his words behind their pointers (F503's rulings, requests), or the passage where a note stands elsewhere. Observed
2026-12-25, method: a script over the ledger, the notes and the pointed files; five passages it could not find are left out.

| task | notes | count | KB |
|---|---|---|---|
| T01 | RN-241 to 264, the newest, whose word rules | 24 | 77 |
| T02 | RN-001 to 032, the oldest | 32 | 109 |
| T03 | RN-033 to 065 | 33 | 89 |
| T04 | RN-066 to 101 | 36 | 99 |
| T05 | RN-102 to 141, all outside the notes' files | 40 | 107 |
| T06 | RN-142 to 185, all outside the notes' files | 44 | 102 |
| T07 | RN-186 to 215 | 30 | 100 |
| T08 | RN-216 to 240 | 25 | 86 |

**What a batch should take** (GUESS): 85,000 tokens read (24,000 of notes; 14,000 of summaries, headings and this feature's files; 47,000 of
evidence, two decisions and a few greps a note) and 25,000 written (800 a note, thinking included). That is 3 minutes of writing and about 5
for some 60 calls, since a builder's one call may print 8,000 bytes of files: **8 to 12 minutes** before the hand-in (GUESS).

They run at once, as places come free; T01 goes first. Its hand-in gives its minutes, tokens and calls beside this. **If it takes over twice
the time, or passes 170,000 tokens in context, each batch not yet begun is halved** (both bars GUESS), the second half a task of its own.
If the time went on evidence, D5 is changed first. Batches under way finish as they are.

## Tasks

| task | what | waits on |
|---|---|---|
| T01 to T08 | the sort, a batch each | nothing |
| T09 | the store, its commands and D4 (FR-002 to FR-005) | nothing |
| T10 | the example and its page (FR-006) | T01, T02 |
| T11 | the apply batches, the check's waves and the last look, filed (FR-007 to FR-009) | T01 to T08 |

T10 draws on two batches alone: the newest notes and the oldest should hold every kind between them (GUESS). A kind they lack is taken from any
other batch that is done, or the page says it is missing.

What T11 files: each apply batch waits on T09 and on his yes, by a hold; the check waits on the apply batches; the last look on the check.
