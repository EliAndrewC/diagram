# 505-code-comments - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-22 -->
### T01 The trial

- **Approach**: D2 on the files of FR-004, with D3's reader and both of D4's records. The hand-in is the end of it: showing the GM is
  T02. The filing checklist this section opened with is replaced by the block below, since `make decide` and the tick take a changed
  `.rs` file for code, comments alone or not.

### T01 Approach (checklist part A)

1. **The goal, in the world.** Someone who opens one of the trial's files reads why its code is as it is, and nothing of how it came to
   be; the GM can judge the standard on real files. No map changes.
2. **The constraints.** The spec's standard, S1 to S16, and its marker table; FR-002 (comments alone), FR-003, FR-006 (the reader),
   FR-009 and FR-010; D2, D3 and D4.
3. **Where each comes from.** G: S1 to S3, S5, S7 to S11 and S16 quote the GM's words of 2026-12-22 in `request.md`; S4, S6 and S12 are
   from the draft he was shown before he approved the filing. O: each point the spec marks CHOICE. No research claim is touched: no
   `Research:` line stands in these files.
4. **Do they describe the world here?** Yes, with one limit: comments that were dense and held little history came out no shorter,
   and the spec makes size no criterion.
5. **The order.** The count first, then the comments, then the reader, the mends, the count again and the records. T02 waits for it.
6. **The exits.** (e) conform as the rules stand. No rule was loosened; what the GM thinks of them is T02's to ask. Red: what
   failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: each comment is read once and kept, rewritten or removed.
8. **The budget.** One landing.
9. **Done, measured.** The count before and after, each line left with the rule that allows it, and the markers unchanged, in
   `batches/T01.md`; `make builder-checks`, which reads the change as comments alone; the reader's findings, every one mended. The
   GM's examples are in `trial-examples.md`.
10. **Before moving a constant.** N/A: no code changed.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** The findings mended are comments that said something untrue of their code, or lost a reason, or read
    unclearly: what a reader of the file sees.

**Found and left?**

- `docs/process/HOUSE_STYLE_CORRECTED/why.md` says the word table is a file of its own because the hook would correct a copy in its
  source; the hook passes over its own source. Not fixed here: it is no comment of this trial, and a process decision's page has its own
  review. Filed as 502 T42.
- The plan checklist takes a change of comments alone for code, where `make builder-checks` does not, so every batch of phase 2 owes a full
  block and a review. Not fixed here: it needs compiled code, which a light tree does not build. Filed as 502 T45.

**Performance work?** No.

**Decided by a measurement?** No.

<!-- plan-archive: archived 2026-12-22 -->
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

<!-- plan-archive: archived 2026-12-23 -->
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

