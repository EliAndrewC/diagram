## One bar, in bytes, for every Markdown file (2026-12-07, 484 spec US4, FR-009; 484 request.md, "The size bar")

- **Weighed**: no bar on Markdown, since the only ones stood on Rust files and on research pages; a bar in bytes and lines; a bar in
  bytes alone. For the files already over it: split them all first, leave them out, or hold each to the size it had.
- **Rejected**: a count of lines, on the GM's question: the review ledger held 4.1 MB in 11,564 lines. Splitting them all first:
  663 of 5,801 tracked files were over the bar that day, 588 of them in `specs/`, outside that feature's scope, and the bar would have
  waited for them. Leaving them out: they would have gone on growing.
- **Taken**: `bar_refused`, `baseline_shrinks` and `appender_rolls`. The check was armed on 2026-12-08 with 619 rows (484 T08).
  Answers RN-011 with `bar_refused`. Answers RN-190 with `appender_rolls`.
- **Reopens**: the GM's word on the figure.

## A merge's overflow (2026-12-08, 484 T40; 2026-12-22, 500 T45)

- **Weighed**: moving the overflow into the next part at the merge, against letting the check pass it.
- **Rejected**: moving it at the merge: three merge paths write the ledger, and a git merge driver writes one file alone (the message of
  484 T40's commit, `865e804e0c`).
- **Taken**: `merge_passes_once`. 484 T40 held a part that the base lacks to the bar; 500 T45 let it through too.
- **Reopens**: a rolling part found past 40,000 bytes.

## Which bytes count (2026-12-22, 500 T45, 500 T45's plan section)

- **Weighed**: a citation comment's bytes left out of the count at every reader of the bar, against room made for them by splitting the
  file. Two agent files at their baseline rows could take no citation, and a conversion was refused at the hand-in for it (500 T33).
- **Rejected**: leaving them out: the GM had just named a split as the remedy (500 request.md, 2026-12-22), and an agent that loads the file
  reads those bytes too.
- **Taken**: every byte counts, as `bar_refused` has it; the two files were split.
- **Reopens**: a file refused for a citation's bytes that no split by topic brings within the bar. Set here, no source giving a trigger.

## The open files of a feature roll over (2026-12-09 to 2026-12-14, 477 T238, T294, T328, T330, T521; 487 T08)

- **Weighed**: waiting for a feature's tasks to close and be archived, against rolling its open files into parts; and a roll-over run by
  hand, against one the writers run.
- **Rejected**: waiting: every section of 477's plan was an open task's, and every batch of the lane failed on it (the heading of
  477 T238's plan section). By hand: the same plan then stood at 48,580 bytes and failed every batch again (477 T328's plan section).
- **Taken**: `units_moved_whole`, for the plan, the request, the tasks, a part grown past the bar by an edit, and the money tooltips'
  `backfill.md`, whose growth had refused every filing of its sessions (487 T08). The request and the tasks had stopped batches too (RN-190).
- **Taken**: the file kept to half the bar after a roll-over (`KEEP`) and a part packed to half (`FILL`), 10,000 bytes each. Both are
  GUESSes (477 T238's plan section), and no other size is recorded as weighed. A request's parts, packed to the bar, came first (477
  T294). Answers RN-052 with `units_moved_whole`. Answers RN-190 with `units_moved_whole`.
- **Reopens**: a file read back from its parts that differs from the file as it stood; or, for the two sizes, a part that a filled section
  takes past the bar again and again (set here, no source giving a trigger).

## One writer rolls the plan and the tasks (2026-12-15, 477 T588)

- **Weighed**: each tree rolling the files it appends to, as 477 T328 and T330 had it, against one writer after the merge.
- **Rejected**: each tree: 12 of the 27 merges that stopped on 2026-12-15 were roll-overs and archive moves made on both sides (477 T577).
- **Taken**: `one_writer_rolls`, for the plan and the tasks alone (477 T588's plan section). Answers RN-052 with `one_writer_rolls`.
  Answers RN-190 with `one_writer_rolls`.
- **Reopens**: two sides' parts of one number met again in a merge.

## An ident of its own (2026-12-24, 524 T26)

- **Weighed**: which decision owns the bar and which owns the roll-over: `FILE_LINE_CAP`, `RESEARCH_QUESTION_SIZE_CAPPED`,
  `PLAN_READ_BY_SECTION`, `LARGE_FILE_EDITED_BY_TOOL`, `LOG_ENTRY_IN_ITS_OWN_FILE`, or an ident of its own; and one ident or two.
- **Rejected**: `FILE_LINE_CAP`: its card leaves documents out, and its 1,000 lines can change without this figure being weighed again.
- **Rejected**: `RESEARCH_QUESTION_SIZE_CAPPED`: it counts a page's prose, and its figure was taken from the lengths of the questions.
- **Rejected**: `PLAN_READ_BY_SECTION`: it cuts finished records so that one task can be read alone, and takes this bar as given.
- **Rejected**: `LARGE_FILE_EDITED_BY_TOOL`: it says how a large file is edited, not how large it may be.
- **Rejected**: `LOG_ENTRY_IN_ITS_OWN_FILE`: it governs records of a run, each a file from the start, so nothing in them rolls over.
- **Rejected**: two idents: the roll-over exists to keep a file within the bar, so a change of the bar weighs both again.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Reopens**: a roll-over found that serves some other end than the bar.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T18-13-43Z/` - 609 of 11,834 tracked files stand over the bar and the baseline holds 601 rows, from 619. 13 files over
    it have no row, each a part of a rolling series: 12 of the review ledger and 1 archived plan part, the largest 26,281 bytes. None
    of the 660 parts of open plans, tasks, requests and the backfill is over it.

## A crate's row index rolls by topic (2026-12-13, 477 T423, T463)

- **Weighed**: `md-size`'s refusal as the only guard of an index split by hand, against a roll-over; and a roll-over by age, as the plan
  and the tasks have it, against one by topic. An index past the bar had taken 477 T151 out of batch lane-382 (477 T423).
- **Rejected**: by age: it scatters a topic's rows across parts that no "load this file when" line can name (477 T423's plan section).
- **Taken**: `row_index_rolled_by_topic`, at the hand-in (477 T423) and at the filing (477 T463).
  Answers RN-190 with `row_index_rolled_by_topic`.
- **Reopens**: an index or a part that no move brings within the bar.

## The ledger's overflow moved at the merge after all (2026-12-22, 500 T97)

- **Weighed**: `merge_passes_once` alone, as 484 T40 left it, against moving the rows at the merges that can. Two close-outs' rows, each
  part within the bar in its own tree, merged to 21,533 bytes; the next filing was refused, and the rows were moved by hand.
- **Rejected**: the pull's merge driver rolling over too, for the reason `why.md` gives under `ledger_rolled_at_merge`.
- **Taken**: `ledger_rolled_at_merge`, for the carry and the filing. `merge_passes_once` stays for the rest.
- **Reopens**: rows of the ledger moved between parts by hand again, once.

## Where three more behaviors belong (2026-12-25, 528 T63)

- **Weighed**: this decision and `CHECK_PASS_OWES_LEDGER_ROW`, for the index's roll-over, the ledger's and the part grown past the bar.
- **Taken**: this one, as weighed together: each exists to keep a file within the bar.
- **Rejected**: `CHECK_PASS_OWES_LEDGER_ROW`: it says which rows are owed and what they hold, not which file they stand in.
- **Reopens**: a roll-over changed for a reason other than the bar.

## 2026-12-25: a part over the bar moves with its feature (498 T40)

- **Weighed**: what a move of a feature to another folder of `specs/` owes for a part that was over the bar already, with no baseline row.
  On a scratch clone where `make specs-move` ran, two archived plan parts were refused, of 24,890 and 37,072 bytes, each unchanged, observed
  2026-12-25, method: `check md-size` against the commit before the move.
- **Taken**: `moved_part_not_grown`.
- **Rejected**: a baseline row for each. No row is ever added, and the next merge makes another such part.
- **Rejected**: the two parts split by hand. It mends those two alone, and each feature that closes can bring another.
- **Reopens**: a part that grew passed as moved.

## 2026-12-26: a feature's `tasks.md` rolls over no more (S1931)

- **Weighed**: `units_moved_whole` and `one_writer_rolls` named `tasks.md`, whose open tasks moved into parts under `tasks/`. Since the move
  of 2026-12-25 each task is a file of its own. The seven open features' `tasks.md` held 402 to 4,090 bytes, and no feature, open or closed,
  held a part, observed 2026-12-26, method: `wc -c` over them, and `git ls-files specs` for `tasks/<digit>*.md`.
- **Taken**: `tasks.md` out of both rules, so it is held to the bar as any other file is.
- **Rejected**: the roll-over left in place for a `tasks.md` that might grow again: nothing writes a task there (498 T36).
- **Reopens**: a tool that appends to `tasks.md`.

## 2026-12-26: the filing's check leaves the ledger to its roll-over (S1179)

- **Weighed**: a pages tree refused by its own filing. It and `staging` had each begun the ledger's parts 72 and 73, and two merges of
  `staging` into the tree joined them: 27,842 bytes, then 47,097, over the 40,000 let by once, observed 2026-12-26, method: `git show` of
  the parts at the tree's merges f044769a65 and e0861df940. The rows were moved by hand, which reopened 500 T97's entry.
- **Taken**: `ledger_rolled_at_merge`: the filing's check judges no part of the ledger, and the rows `staging` lacks move first.
- **Rejected**: a higher allowance in `merge_passes_once`: a third merge passes any figure, and the lane would let such a part by too.
- **Rejected**: the check moved after the merge for every file: a file no tool rolls would then be refused only once all was replayed.
- **Reopens**: rows of the ledger moved between parts by hand again, once.

## 2026-12-26: a roll-over that git refuses changes nothing (S1237)

- **Weighed**: for `units_moved_whole`, a `git add` that fails under a held index lock. Seven writers dropped the failure, so a filing could
  commit a list without the parts it names. Read in the code and never seen happen; each writer reported success under a held lock,
  observed 2026-12-26, method: its new test on the old code.
- **Taken**: the failure is returned, and the new parts are staged before the file that lists them is written, and removed where that fails.
- **Rejected**: the error alone. The next run would find the file within the bar already, and stage nothing.
- **Reopens**: a commit whose `plan.md`, `request.md` or `backfill.md` lists a part it lacks.

## 2026-12-26: a part cut by hand is read as a rolled one (S1266)

- **Weighed**: the plan's reader finding a decisions part by its name in the plan's head, against refusing a plan whose part stands outside
  the tool's own list.
- **Rejected**: the refusal: 13 plans were cut by hand by 2026-12-25, each with a link its reader follows, and a refusal would stop a session
  for the form of a link.
- **Taken**: `units_moved_whole` holds for both. Before it, feature 521's plan review was not shown its decisions (2026-12-23), and a later
  edit of them owed no review.
- **Reopens**: a decisions part that a plan's head does not name, found left out of a review.

## 2026-12-28: a decision's `history.md` rolled over by its writers (S2312)

- **Weighed**: a further attempt after 477 T238, T294, T328, T330, T521, T588, T423, T463, 487 T08, 500 T97 and S1179, not enough because the
  rule was too loose: each gave a writer to the file that had just stopped work, and left a history to its refusal. The first five and 487
  T08 rolled a feature's open files; T588 made their writer one; T423 and T463 rolled a crate's row index; 500 T97 and S1179 the ledger at
  its merge. A full history stopped at least 17 runs of `make builder-checks` from 2026-12-27T00:00Z to 12-28T06:45Z, each mended by the same
  edit, and 51 commits added a part in four days.
- **Taken**: `one_writer_rolls` holds for a history too. It keeps half the bar (a GUESS), so that the next entries do not roll it again. Its
  new parts are staged before it is cut, as S1237 has it for the others.
- **Rejected**: `make builder-checks` writing the parts in the builder's tree: two trees would name two parts alike, as the plan's did.
- **Reopens**: an entry lost or held twice after a roll-over; or two sides' parts of one number met in a merge.
- **Measurements**: `docs/process/DECISION_FILES_HELD_TO_FORMAT/measurements/2026-12-28/s2312-stops/`.

## 2026-12-28: a request's part written by hand is read too (S2001)

- **Weighed**: a further attempt after S1266, not enough because of a plain bug: it had the plan's reader find a part cut by hand and left
  the request's reader as it was. Every part under `request/` read whether or not `request.md` holds the tool's index, against the index
  written into that `request.md`.
- **Rejected**: the index written into 529's request alone: the next part written by hand would be dropped again, and nothing would say so.
- **Taken**: `units_moved_whole` holds for it: with no index, the parts follow the whole of `request.md`. Before it, all three rounds of
  529 T14's plan review (2026-12-26) looked for the GM's words of that day in the tree, since their bundle lacked them.
- **Reopens**: a review whose bundle lacks words of the GM's that stand under the feature's `request/`.
