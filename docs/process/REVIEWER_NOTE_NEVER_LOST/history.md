## Each item of the notes is counted until it is answered (2026-12-07, 479 T02, 479 T03)

- **Weighed**: what one item is, a section or a quoted passage; and how a count that should only fall meets notes that keep arriving
  (479 D3, 479 D5, 479 D6; the GM's request, `specs/479-process-idents/request.md`, "The GM's request").
- **Taken**: `every_item_ledgered`, `coverage_lost_with_reason` and `row_never_removed`. What an item is, and that a passage may be split,
  are the session's ruling (479 D3); the comparison item by item is the plan's (479 D6), and when a split loses coverage is
  spec-fidelity's ruling there. Answers RN-096 with `every_item_ledgered`.
- **Rejected**: whole sections as items, which would hide uncovered concerns.
- **Rejected**: a bare count that only falls, which would refuse every new note.
- **Rejected**: a covered passage split into uncovered parts with no reason, which loses coverage with nothing on record.
- **Reopens**: a concern of the notes found with no row.

## The filing asks too (2026-12-07, 479 T03)

- **Weighed**: the check at the push alone, or at the session's filing as well (479 D5).
- **Taken**: both, `asked_at_filing`.
- **Rejected**: the push alone, which the session's filings do not pass before `develop`.
- **Reopens**: the session's filings gain a gate of their own.

## New notes go to one file (2026-12-07, 479 T01)

- **Weighed**: a rule that notes are written in one file, or a search that reports any mention of the reviewer with no row (479 D5).
- **Taken**: the rule, `one_place_for_notes`, as the simpler of the two.
- **Rejected**: the search: most of its hits are pointers, which a tool cannot tell from a concern.
- **Reopens**: a note for the reviewer found written elsewhere.

## An agent reads the coverage when asked (2026-12-07, 479 T04)

- **Weighed**: an agent of its own, or `quote-check` or `impl-drift` in its place (479 D7).
- **Taken**: its own, `coverage_judged_when_asked`, on Opus at high effort (a GUESS) and 8 items a bundle (a GUESS).
- **Rejected**: the two agents that stood: their verdicts and what they read are different.
- **Reopens**: of its first 30 rulings, fewer than 1 in 10 acted on, or over half of those finding a lack dismissed (both GUESSES).

## The filing judges the commit `staging` takes (2026-12-12, 477 T415)

- **Weighed**: the check asked of the merged commit, or of the one left once held directories are taken out.
- **Taken**: the one left, in `asked_at_filing`, a note that points into a held directory waiting with it.
- **Rejected**: the merged commit: a note passed there and then pointed at nothing on `staging`, and two batches were refused for it.
- **Reopens**: a batch refused for a note that its filing passed.

## A part that the merge would alter is refused at the filing (2026-12-21, 501 T26)

- **Weighed**: whether each part of the notes comes back unchanged from the merge by item (477 T443) asked by a unit test that reads the
  live notes, or by the filing that changes the part.
- **Taken**: the filing, in `asked_at_filing`, of each part it changes.
- **Rejected**: the unit test: it went red at promotion (check-3483 and check-3484), not at the filing that made the fault, and a unit
  test reads no live data (RN-225).
- **Reopens**: unexplained: 501 T26 names none.

## A change to what a note points at is asked too (2026-12-23, 501 T32)

- **Weighed**: the filing asking only where the notes or the ledger change, or also where a file they point at does.
- **Taken**: both, in `asked_at_filing`, reporting only what the filing itself brings.
- **Rejected**: the notes and the ledger alone: a filing could then bring a refusal that stops every later batch.
- **Reopens**: a batch refused for a note that its filing passed.

## An ident of its own (2026-12-25, 528 T78)

- **Weighed**: `CONCERN_FITS_EXISTING_IDENT`, `CONCERN_NEEDS_OWN_IDENT`, `DECISION_RECORDED_WHERE_MADE`, or an ident for the notes that wait.
- **Rejected**: `CONCERN_FITS_EXISTING_IDENT` and `CONCERN_NEEDS_OWN_IDENT`: they say which decision takes a concern, once someone places
  it; how it is kept until then could change without weighing them again.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: it holds a decision already made, and a note is not one yet.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-38-00Z/` - over 79 commits of the ledger 184 rows became 263, none was removed and no status changed, so every item
    is still `UNCOVERED`.
- **Reopens**: a rule of how the notes are kept found in the code that this card does not hold.

## Measurement units are named in a bundle (2026-12-08, 484 T18; placed by S88)

- **Weighed**: an ident's measurement units given whole, cut at a number of bytes, or named alone; and, once named, whether the agent may
  open one (484 T18, commit e55b60ee7c; the fix-up of lane-310, commit ead2144280).
- **Taken**: named alone and not opened, `measurement_units_named`. 484 T18 let the agent read a unit that an item turned on; the fix-up
  took that out, so that the bundle and the agent's own file say the same.
- **Rejected**: whole: two units of `BUILDER_CONTEXT_CAP` were 274,776 bytes of one bundle (commit e55b60ee7c).
- **Rejected**: a cap in bytes, which would cut a unit in the middle of its figures.
- **Reopens**: a ruling found wrong because a unit's figures, absent from the decision and `measurements.jsonl`, would have changed it.

## An item's words end with its part of the notes (2026-12-26, S1197)

- **Weighed**: a part's `#` title counted as a heading that ends an item's words, or each part read apart from the others.
- **Taken**: the title counted, under `coverage_judged_when_asked`, whose words do not change. The parts are joined into one text, and only
  `##` and `###` ended an item, so the last item of a part took the next part's title and opening text for its own
  (`an_items_words_end_with_its_part`). That opening text now goes to the part's own first item.
- **Rejected**: each part read apart: a section that runs on into the next part would lose the heading its items are shown under.
- **Reopens**: a bundled item whose words hold text of another item's part.

## The marks leave the checked-in ledger (2026-12-27, 530 T09)

- **Weighed**: a further attempt after 479 T02, 479 T03 and 479 T18, not enough because other: to mark a note, or to record a
  ruling on it, took a checked-in change, and in twenty days not one of 264 notes was marked and no ruling was recorded. The marks
  kept in `coverage.jsonl`, as `status` and `returns`, or in a store that every tree shares and nobody checks in (530 plan D1 to D4; the GM's request, `F530/request.md`, 3:09 PM).
- **Taken**: the store, `marks_in_shared_store`, with seven states in place of three. `every_item_ledgered` and `row_never_removed` now
  hold the list of notes alone, and `coverage_judged_when_asked` reads the marks and records its rulings beside them.
- **Taken**: the rulings out of the files the session keeps, where 479 T18 had put `coverage-rulings.jsonl`: no such file is made now.
- **Taken**: fixed words for a pointer, `pointer_names_the_note`.
- **Rejected**: the marks in the ledger: each one would be a checked-in change to a file that says nothing about the maps.
- **Rejected**: `coverage_lost_with_reason`, taken out with the statuses it compared. Its reason lives on as the `WHY=` of a mark that
  leaves `full` or `unmeasured`. No row had ever been covered, so it had never refused anything.
- **Rejected**: splitting an item that is answered in part. Its mark now says what is left, so the note stays one row.
- **Rejected**: counting every `RN-` number as a pointer: most only mention a note.
- **Reopens**: a mark lost, or a note found marked `full` that nothing answers.

## The generated list of citations is named in a bundle (2026-12-27, 530 T22)

- **Weighed**: a further attempt after 484 T18, not enough because the rule was too loose: it left out the measurement units alone. A
  decision's `refs.json` given whole, or named alone as those units are.
- **Taken**: named alone, in `measurement_units_named`. It lists the files that cite the decision, and says nothing of what was decided.
- **Rejected**: whole: two of them were 33,542 of the 218,587 bytes of a bundle of four notes (530 T09's report, 2026-12-27).
- **Reopens**: a ruling found wrong because the agent did not see which files cite a decision.

## A name nobody gave reads as empty (2026-12-27, 530 T23)

- **Weighed**: a further attempt after 530 T09, not enough because a plain bug: make sets `AS=as` itself and the Makefile set `STATE`, so
  `make note-mark` refused 8 marks of 8, and `UNDO=` and `TAKE=` were given a state nobody named. Mended in that one recipe, or for
  every name.
- **Taken**: for every name, serving `marks_in_shared_store`: the Makefile drops what make sets for itself, its own variable is
  `STATE_WRITE`, and `tests/hooks/test-makefile-layout.sh` fails on any argument whose name is set when nobody gave it.
- **Rejected**: an empty `AS=` on each command, or another name for the one argument: `make plan-verdict` and `make arbiter-ruled` read
  `AS` too.
- **Reopens**: a recipe handed a value nobody gave.

## The question lists say which notes they answer (2026-12-27, 530 T14)

- **Weighed**: a further attempt after 530 T09, not enough because other: it fixed a pointer's words and wrote none, so the lists for a
  measurement, a review and a speed-up named the notes they came from and not those they answer.
- **Taken**: `pointer_names_the_note` served on those three lists. Each question was read against its note first, and RN-044 is pointed at
  by question 11 of `measurements.md`, not by question 8 as the sort had it.
- **Rejected**: every note on a **From** line made a pointer: many of them gave a question its case and are not answered by it.
- **Reopens**: a pointer on one of these lists found at a question that does not answer its note.

## A pointer moved into a part of the history is read (2026-12-27, 530 T24)

- **Weighed**: a first attempt at a bug 530 T09 brought with it: `make note-marks` read each decision's `history.md` alone, so a pointer
  whose entry was rolled over into `history/<nn>.md` was listed as a missing half.
- **Taken**: the parts are read as the `history.md` they came from, serving `pointer_names_the_note`. A pointer no mark matches is named by
  the file it stands in. On the notes of that day the lines on RN-047 and RN-106 lost the decision that does answer them, and no other line
  moved.
- **Rejected**: keeping an entry that holds a pointer in `history.md` when its older neighbors are rolled over: the parts are the history too.
- **Reopens**: a pointer that stands in a decision's history listed as missing.

## The lists for the lane, a move and task handling say it too (2026-12-27, 530 T16)

- **Weighed**: a further attempt after 530 T14, not enough because other: it wrote the pointers of three lists, and these three were left
  to this batch.
- **Taken**: `pointer_names_the_note` served on them, each question read against its note first. RN-239 is pointed at by question 1 of
  `task-handling.md` as well as 8, since the second way he wants taken out is asked there.
- **Rejected**: question 7 of `task-handling.md` for RN-067, as the sort had it: the note gave that question its case, eight tasks at once
  in one part of the code, and asks how filed work is counted, which question 10 answers.
- **Reopens**: a pointer on one of these lists found at a question that does not answer its note.

## Guides and an agent's file say it too (2026-12-27, 530 T17)

- **Weighed**: a further attempt after 530 T14 and T16, not enough because other: they held the lists, and these six files are neither a list
  nor a decision, so their readers saw no note.
- **Taken**: `pointer_names_the_note` served: the words stand at the end of the paragraph that answers the note, and in the decision's entry
  where a rule was made for it.
- **Rejected**: the pointer in the decision's entry alone: two of the seven notes are met by a guide's words, with no rule.
- **Reopens**: a pointer in one of these files found at a paragraph that does not answer its note.

## The first wave of the coverage check, and what became of it (2026-12-27, 530 T20)

- **Weighed**: a further attempt after 530 T14, 530 T16, 530 T17, not enough because other: each pointed at what answers a note, and nobody
  had read the rest of its words against that. The first use of `coverage_judged_when_asked` on every note marked as addressed did: 136 notes in 17 bundles, 54 ruled `CAPTURED`,
  82 `PARTIAL` and none `MISSED`. Each `PARTIAL` mended, or its mark put back to `partly` with what is left.
- **Taken**: eight mended whole and nine in part, by a few words in a standing question, a card or a history or by a pointer; the 74 not
  mended whole are marked `partly`. A mended note was
  judged again by the builder that mended it, against its words, and its mark says so: the store holds no new ruling of the agent for it.
  Five new pointers serve `pointer_names_the_note`.
- **Rejected**: a task for each note left: what is real work is proposed by subject, and what is small or overtaken stays in its mark.
- **Reopens**: a note mended here that a later wave rules `PARTIAL` on the words this one took as mended.

## The last look: marks that waited on finished work (2026-12-27, 530 T21)

- **Weighed**: a further attempt after 530 T14, 530 T16, 530 T17, 530 T20, not enough because other: they worked the notes of their own batches
  and those marked as addressed, and nobody went back to the notes marked `waits` once what they waited on had landed. Thirteen did.
- **Taken**: those thirteen marked `partly` with what is left, and pointers written by `pointer_names_the_note` where they had none. Where
  two of the changes of 530 said the same thing, one is taken out and its pointer moved.
- **Rejected**: a check that names a `waits` whose task is closed, built here: this work holds no code. It is S2171.
- **Reopens**: a note marked as waiting on work that has landed.

## The command names a wait whose work is closed (2026-12-27, S2171)

- **Weighed**: a further attempt after 530 T21, not enough because nothing enforced the rule: it marked again by hand the 13 notes of 53 that
  waited on finished work, and the next task to close would have left its notes waiting as before.
- **Taken**: `make note-marks` lists each note that waits on a task or a feature which is closed, and each whose work is not found, serving
  `pointer_names_the_note`. A feature's requirement counts as closed with its feature. On the marks as they stood before 530 T21 it names
  the same 13, and on those of the day none.
- **Rejected**: marking such a note again by itself: whether the finished work answers the note wants reading, and all 13 were answered only in
  part.
- **Reopens**: a note found waiting on finished work that the list does not name, or that it named at two looks running.

## The last ten notes judged, twice (2026-12-27, 530 T26)

- **Weighed**: a further attempt after 530 T20, 530 T21, not enough because other: each marked notes again after the wave, and a builder launches
  no agent to judge them. The ten marked again since the wave went to the agent by `coverage_judged_when_asked`, and by chance twice, as the bundles were written twice.
- **Taken**: the two runs agree on 8 of the 10 notes, and on RN-123 and RN-255 the stricter ruling stands. The four with something left are
  marked `partly`; most of RN-125 is mended by a clause in question 7 of `task-handling.md`.
- **Rejected**: a rule that has whoever lowers a count say what the failure avoided would have cost, and when the count goes up again (RN-254,
  RN-255): the GM asked for neither, and both stay in the marks.
- **Reopens**: a run of the agent on the same marks that differs from the one before on more than 2 notes in 10 (a GUESS).
