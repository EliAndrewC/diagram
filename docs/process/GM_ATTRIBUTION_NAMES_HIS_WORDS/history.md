## A session's word for a ruling, or a record (2026-11-24, 451 T233)

- **Weighed**: a rule called the GM's on a session's say, against one that points at recorded words.
- **Taken**: `record_named` and `not_his_said`. The GM denied the rule on dry plots and asked for this; his words are in
  `specs/449-rust-codebase/request.md`, "2026-11-24, the GM never ruled that dry plots are rectangles", and
  `specs/451-time-retro-and-efficiency/request.md`, "2026-11-24: a ruling attributed to the GM names his recorded words (451 T233)".
- **Taken**: `baseline_shrinks`, for the comments already standing: the audit of 2026-11-24 found 74 of 180 with no recorded words behind
  them (451 T233's task line).
- **Rejected**: a search of the record for the comment's own words: a comment paraphrases, so the search would refuse most correct
  pointers.
- **Reopens**: a rule found under his name whose record does not hold it, past a review.

## Which files hold his words (2026-11-26, 451 T265)

- **Weighed**: any file that quotes him, against those that hold his words as he gave them.
- **Taken**: `second_hand_refused`, a feature's dated rulings files let in beside its request; and `disclaimer_passes`, the form
  given to rules with no record.
- **Taken**: `record_named` reads "a GM ruling" as it reads "the GM's ruling": a building document's "a GM ruling of 2026-09-20",
  which no record holds, had passed unread.
- **Rejected**: a bare "GM ruling" and "the GM rules" read too: the four comments they added named no ruling of his (451 T265's plan
  section, a replay of 2026-11-26).
- **Rejected**: 133's `tasks.md`, on which 451 T251's claim about a brook had leaned (the plan sections of 451 T251 and T265).
- **Reopens**: his words kept in a new kind of file.

## The rule in a check's header, or a decision (2026-12-22, 503 T42)

- **Weighed**: the rule left in the head of `gm_attributions.rs`, against a decision it cites.
- **Taken**: a decision: the GM wanted his rulings kept as process decisions, with their source, reasons and history, and no
  separate setup for them (`specs/503-top-level-tidy/request.md`, "2026-12-22, about 10:45 AM Eastern: docs/gm-rulings.md goes,
  its rulings process decisions"). No source gives a reason against the check's header itself.
- **Reopens**: 503 T63 and T91, which change the list of records.
- **Measurements**: the attributions still unbacked
  - `2026-12-22T22-18-38Z`: none; the baseline is empty

## A pointer by the feature's number (2026-12-23, 498 T09)

- **Weighed**: a pointer to a feature's file by its path alone, against its number too, since a path breaks when the feature moves and the
  push refuses a new one (498 FR-007).
- **Taken**: `record_named` takes `F498/request.md` as it takes the path; the record must still exist, and which files hold his words is
  unchanged.
- **Reopens**: 498 T12, which makes the paths written before into numbers.

## Where the GM's words stand (2026-12-07, 484 T06, 484 T53)

- **Weighed**: his words quoted wherever a rule of his is applied, or kept in one place and pointed at (his words:
  `specs/484-docs-dev-cleanup/request.md`, "On the inventory, and on his words in the docs (2026-12-07)").
- **Taken**: `words_kept_at_one_home`, the home a feature's request or, for a ruling no feature recorded, `docs/gm-rulings.md`.
- **Taken**: `note_pointer_followed`, for the 94 passages the reviewer's notes held, which both readers of the notes had read in place.
- **Reopens**: a reader of a document misled for want of the words it points to.

## A dated file for words no feature recorded (2026-12-22, 503 T25)

- **Weighed**: a new note's words entered in `docs/gm-rulings.md`, or in the feature then at work.
- **Taken**: a dated rulings file of that feature, in `words_kept_at_one_home`, since the GM ruled that `docs/gm-rulings.md` goes
  (`specs/503-top-level-tidy/request.md`, "2026-12-22, about 10:45 AM Eastern: docs/gm-rulings.md goes, its rulings process decisions").
- **Reopens**: 503 T73, which deletes the old file.

## The home of his words, in this decision (2026-12-25, 528 T79)

- **Weighed**: this ident, `GM_SOURCE_BLOCKS_UNEDITABLE`, `DECISION_FILES_HELD_TO_FORMAT`, `DOCS_IN_ONE_TREE_BY_KIND`, or an ident of
  its own.
- **Taken**: this ident, by the second question: the homes are the records `record_named` accepts, so moving one means weighing that
  list again, as 503 T63 and T91 do. No behavior changed.
- **Rejected**: `GM_SOURCE_BLOCKS_UNEDITABLE`: it keeps a block of his from being edited in whatever file it stands, and says
  nothing of how many files hold it.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it holds a decision's own files to their format, not the other documents.
- **Rejected**: `DOCS_IN_ONE_TREE_BY_KIND`: it places a document by its kind, whatever the document quotes.
- **Rejected**: an ident of its own, since this one fits.
- **Measurements**: what still quotes him, and the attributions still unbacked
  - `2026-12-25T06-39-31Z`: 98 quotations at most, in 66 files; the baseline still empty
- **Reopens**: a rule of where his words are kept found in the code or a document that this card does not hold.

## The long quotations made pointers (2026-12-25, 527 T79)

- **Weighed**: words that stood only in the document quoting them, left there or moved to a dated rulings file.
- **Taken**: moved, by `words_kept_at_one_home`, to the dated files that already hold such words. No behavior changed.
- **Taken**: three quotations of his stay in `docs/guidance/research/research-record-rules/part-1.md`, their wording being the rule: what a
  deviation is, what a map drawing convention is, and the form of a convention's note.
- **Measurements**: what the count still finds, and the attributions still unbacked
  - `2026-12-25T07-02-28Z`: 25 quotations in 17 files, 3 of them his; the baseline still empty
- **Reopens**: the count finding a long quotation of his beyond those three.

## The list of old attributions removed (2026-12-25, 503 T103)

- **Weighed**: the list `gm-attribution-baseline.jsonl` kept empty, or deleted with the code that read it.
- **Taken**: deleted, and `baseline_shrinks` with it. Every attribution it had listed is mended: it was empty at each run since
  2026-12-22, so `record_named` now refuses every one with no record.
- **Rejected**: the check's `--seed` and `--prune` kept, which only wrote the list.
- **Reopens**: `record_named` widened to wordings that many standing comments use, too many to mend at once.

## A part of a dated file (2026-12-26, 503 T64, S1709)

- **Weighed**: a pointer to `rulings-<YYYY-MM-DD>/part-<n>.md`, a day split for its size, accepted; or each day kept in one file.
- **Taken**: accepted by `record_named`, as a part of a `request.md` already is. The check had refused two pointers of the research pages
  that lead to his words.
- **Rejected**: one file a day, which the size limit on documents refuses.
- **Rejected**: any file of that folder accepted, since a session's notes there would pass as his words.
- **Reopens**: a split day whose parts are named in another way.

## The old rulings folder deleted (2026-12-26, 503 T73)

- **Weighed**: the old rulings file and its twelve parts still accepted by `record_named`, or deleted and refused.
- **Taken**: deleted, once his words in each of its 163 entries were found in their new place, and refused by `record_named`: a pointer to them would lead
  its reader to nothing. `words_kept_at_one_home` stands as it was, and `docs/CLAUDE.md` now says where a new ruling goes.
- **Rejected**: a page left at the old path naming the new places, which would be a second index of his rulings to keep.
- **Reopens**: a session that looks for a ruling of his and cannot find the dated file.
