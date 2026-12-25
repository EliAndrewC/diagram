## One filing at a time (2026-11-21, 451 T84)

- **Weighed**: filings left to run side by side, or one at a time under a lock for each feature.
- **Rejected**: side by side: with the quick checks already red and the second started 0.3 s after the first, both tasks were lost in 6
  rounds of 6, while each run said its own was filed (451 T84's plan section, in
  `specs/451-time-retro-and-efficiency/archive/plan-done/012-T78-T85.md`).
- **Taken**: `one_filing_at_a_time`.
- **Reopens**: a filing refused at the wait while the one it waited for was still working. It has happened (the 2026-12-25 entry).

## One writer of ids for all the trees (2026-11-25, 451 T255)

- **Weighed**: the next number read from the filing tree alone; or read under the shared lock from `main` too, with a record of the ids
  handed out.
- **Rejected**: the tree alone: two builders in two trees filed T247 twice, then T248 twice, and the tasks were renumbered by hand.
- **Taken**: `id_past_every_branch` over the tree, `main` and `origin/main`, `reserved_before_written` and `unfiled_id_given_back`.
- **Reopens**: a number given twice.

## The lane's branches counted (2026-12-12, 477 T393)

- **Weighed**: `main` and `origin/main` alone, or `staging` and `develop` beside them.
- **Rejected**: `main` alone: since 477 T355 a filing no longer moves the coordinator's tree to `staging`'s tip, and the old code, in
  the task's own test, gave T10 again where `staging` held T10 (commit b65acf639d).
- **Taken**: both branches, in `id_past_every_branch`.
- **Reopens**: a branch that tasks reach before any of these four.

## Tasks that are files, and standalone ones (2026-12-22, 498 D2, 498 T06)

- **Weighed**: whether the lock and the record still serve once a task is a file named by its id. 498 D2 names no other way to number one.
- **Taken**: both kept, since they already keep an id from being given twice, one of each for all the standalone tasks; the count reads
  the new files, open and closed, beside the old lines; and `standing_id_refused` added, for why.md's reason.
- **Reopens**: builders' trees on more than one machine.

## An ident of its own (2026-12-25, 528 T40)

- **Weighed**: `FEATURE_TASK_CAP`, `FILING_REPLAYED_NEVER_MERGED`, `COMMITS_TAKE_TURNS_IN_A_TREE`, `FEATURE_FILED_WITH_GM_APPROVAL`, or an
  ident of its own.
- **Rejected**: `FEATURE_TASK_CAP`: it counts the same ids, but how many tasks a feature may hold can change with no change to how one is
  numbered.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says how a filing already numbered reaches `staging`.
- **Rejected**: `COMMITS_TAKE_TURNS_IN_A_TREE`: its lock is one tree's, against two commits crossing; this one is all the trees'.
- **Rejected**: `FEATURE_FILED_WITH_GM_APPROVAL`: it says when a feature may be filed, not how a task is numbered.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-30-00Z/` - of 10,957 task lines on `develop`, one id stands on two lines of its feature,
    147 T10, filed before any of these rules; none of the 4,854 reservations is given twice. From 2026-12-21 to 2026-12-25, 12
    filings were refused at the lock's wait, beside 152 made, so the wait of `one_filing_at_a_time` is to be weighed again (527 T85).
- **Reopens**: a rule of the numbering found in the code that this card does not hold.

## The ids of tasks moved out count (2026-12-25, S1522)

- **Taken**: `id_past_every_branch` counts the ids the task map records as moved out: a task moved by itself leaves no file behind, and its
  old id, given to a new task, would lead every old reference to the wrong one.
- **Rejected**: leaving it to the reservations: they are one repository's file, and a task filed elsewhere or before them has none there.
- **Reopens**: an id given twice.
