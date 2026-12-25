## Filed on `develop` at once (2026-12-05, 468 T192, 464 T144)

- **Weighed**: a filed task left on `staging` until the promotion; the brief reading the task's line from `staging` while its tree
  starts at `develop`; or the filing of the record put onto `develop` at once.
- **Rejected**: left until the promotion, as 468 T186 had made it: on 2026-11-30 briefs waited 10 to 25 minutes a filing, and about 40
  while `develop` was red. The GM called for a change of the process (`specs/464-develop-to-main-tier/request.md`).
- **Rejected**: the line read from `staging`: 464 T144 kept it as the fallback only, and gives no reason.
- **Taken**: `record_laid_at_once` and `own_change_alone`, with the promotion merging the filings in, the start of
  `green_promoted_over_filings`.
- **Reopens**: a filing of the record laid onto `develop` that turns a batch red.

## A line lost, a line doubled (2026-12-08, 477 T226, 477 T235)

- **Weighed**: the lay as git's text merge gives it, or a filing held back where the result is wrong; and a conflict in a feature's tasks
  or plan left to wait, or settled by the rules a hand-in is carried by.
- **Rejected**: the text merge alone: a filing that took a doubled task line out of `staging` took the one copy off `develop` as well.
- **Taken**: the ground of a task line `staging` still holds, in `waits_where_it_would_break`; the carry's rules for a conflict, before a filing is said to wait.
- **Reopens**: a task found on neither branch after a filing.

## A tick waits for what its check reads (2026-12-18, 489 T95)

- **Weighed**: a tick laid as any other line, or one that reaches `develop` together with the plan section and the review record the plan
  check reads, or not at all.
- **Rejected**: laid as any other line: 490 T59's tick reached `develop` without its plan section's change, and the landing refused the
  whole of batch lane-593 for it.
- **Taken**: the ground of a tick in `waits_where_it_would_break`.
- **Reopens**: a batch refused for a ticked task whose record or plan section `develop` lacks.

## A green kept over the filings (2026-12-18, 489 T99)

- **Weighed**: a green snapshot dropped where its merge with the filings does not go under `staging`, or `staging`'s own tree kept while it
  holds both sides, and the green kept where the merge truly conflicts.
- **Rejected**: dropping it: check-3178 was thrown away after 16.5 green minutes. All 20 such stops on record, replayed, promote under the
  other choice.
- **Taken**: `green_promoted_over_filings` as it stands. That no check runs the merged tree was accepted then.
- **Reopens**: a red on `develop` that only the merge of a green snapshot and a filing explains.

## An addition laid where the text conflicts (2026-12-20, 497 T45, RN-220)

- **Weighed**: a conflicting filing left to wait, or what it adds put into `develop`'s own copies.
- **Rejected**: left to wait: five filings of that night, each adding a task at the end of the same two files, waited for a promotion
  that was red for over an hour. The GM expected new features and new tasks to go straight onto `develop`
  (`specs/497-lane-builder-followups-6/request.md`).
- **Taken**: `conflict_laid_as_addition`. He thought another change of a feature probably has to go through `staging`; one that merges
  cleanly is still laid at once, as 468 T192 left it, until 498 T16 sends it through `staging`.
- **Reopens**: every task a file of its own (498 T16), which takes this rule's place.

## An ident of its own (2026-12-25, 528 T22)

- **Weighed**: which decision owns how a filing reaches `develop`, which cited none: `LANDING_TAKES_FINISHED_WORK`,
  `FILING_REPLAYED_NEVER_MERGED`, `COORDINATOR_ONLY_ORCHESTRATES`, or an ident of its own.
- **Rejected**: `LANDING_TAKES_FINISHED_WORK`: it says which work is fit to land, on whichever branch, and stands whether a filing goes to
  `develop` now or later. Its `filing_holds_back` is one ground among those of `waits_where_it_would_break`.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says how a filing's commits reach `staging`, which happens first and whatever follows.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says which files the session writes; the lay only reads that list.
- **Taken**: this ident, the promotion over filings among its rules, since it is what laying a filing at once costs; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-31-39Z/` - 2,151 filings laid onto `develop` from 2026-12-05 to 2026-12-25; of 496 replies kept that
    say a filing waits, 424 carried a path that is not the record, 59 conflicted and were no addition, and 13 had another ground.
- **Reopens**: a ground on which a filing waits found in the code that this card does not hold.

## New files alone, and every other change through `staging` (2026-12-25, 498 T16)

- **Weighed**: a filing laid at once by what it touches (the record of the work) with its additions put into `develop`'s own copies of the
  shared files, or by whether it only adds files, now that a task is a file of its own.
- **Rejected**: by what it touches: it needed a merge of text for tasks and plans that several writers change, and it laid a change of a
  standing feature unpromoted, which the GM thought has to go through `staging` (`F498/request.md`; F498 FR-014).
- **Rejected**: a wait where another filing wins the swap of `develop`: two sessions that file at once would then not both be there.
- **Rejected**: an exception for the review ledger and the audits, which belong to no feature: F498's plan D3 asks one question of all.
- **Taken**: `new_files_laid_at_once`, in place of `record_laid_at_once` and `conflict_laid_as_addition`, both gone with their code;
  `waits_where_it_would_break` with the grounds new files have, those of a tick, a line taken off and a closed feature gone. Accepted with it: of the
  696 filings laid at once from 2026-12-22 to 2026-12-25, only 47 added files alone (F498.T16's plan section); the rest would have waited.
- **Reopens**: work held up because a change of a standing task or plan is not yet on `develop`.
