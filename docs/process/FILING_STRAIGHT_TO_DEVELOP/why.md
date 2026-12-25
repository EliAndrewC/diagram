A builder's tree starts at `develop`, and a task whose line `develop` lacks is passed over when work is handed out. Left to the promotion,
a new task would wait for `staging` to run green, and a red `staging` makes that wait unbounded, for a file no check of code reads.

- `specs_alone_laid_at_once`: the line is drawn at `specs/` because no check that compiles reads it
  (`CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test`), so the promotion has nothing to say of such a filing that the filing's own checks
  have not. The GM: "when we file new tasks, that kicks off the compiler to run tests as part of the promotion? Surely that shouldn't be a
  thing that we do". On 2026-12-25 nine edited task files, check-3995, held the promotion's place for 3.9 minutes.
  - A changed line has two versions, `develop`'s and the filing's; where git merges them cleanly both stand, and where not, the merge on
    `staging` says which holds.
  - One file that must wait holds the whole filing back, not its part: a new task filed with it may rest on it.
  - The review ledger and the audits wait: documents outside `specs/` are read by tests.
  - A decision's `refs.json` is made from the whole tree, so only one written from `develop`'s own tree is right there.
  - With `start-base` at `origin` trees do not start at `develop`, so nothing is laid and nothing said.
- `move_laid_whole`: a close reads as every file of a folder taken away and added elsewhere, so judged file by file it always waited. On
  2026-12-25 27 features stood closed on `staging` and open on `develop`, and the GM asked "What's the hold-up with that?".
  - The folder goes whole because it has one right state: a part of it in each folder would be two features.
  - Code is the ground because a hand-in's words on `develop` without its code would say a thing is built that is not there. A commit with a
    review ledger row and no code says nothing of the kind: its part of the folder goes, the row waits.
  - A feature closes by handing its last open tasks to standalone ones. Without those files `develop` would have the tasks in neither place.
  - A row of the size baseline that names a file no longer there is a red of the next batch.
- `own_change_alone`: a hand-in's line belongs with its code: on `develop` alone it would say a thing is built that is not there.
  `staging` takes the commit first because the promotion moves `develop` along `staging`; a `develop` that `staging` lacked would stop it.
- `waits_where_it_would_break`: each ground that is about the filing and not the branches is a `develop` that would then be wrong, or would
  turn a later batch red.
  - One id on two lines is refused by the check of the next snapshot and of each landing, with a whole batch behind it.
  - A task laid where its feature does not stand would make a second directory of the feature. A new feature's path is right in one layout
    of `specs/` alone; a standalone task has one path in both, so it is not held.
  - The plan check judges a ticked task by its review record, which may be on `staging` alone, as the code it names may be, so a filing that
    finishes a task waits.
  - git can merge two copies of a `tasks.md` without a conflict and still lose a box or double it, so only an equal copy is taken.
  - What the landing would refuse is asked again of the commit laid, since `staging` may hold a review that `develop` lacks.
  - `staging` lacks `develop`'s tip only after a move of `develop` by hand; the merge would carry in work that is no filing's.
  - Where `staging` cannot take the laid commit, `develop` would hold what `staging` lacks, which stops the promotion (`own_change_alone`).
- `green_promoted_over_filings`: filings reach `develop` all day, so a promotion that gave way to each would throw away minutes of green
  checks for a change they do not read. The merged tree itself was run by no check; that is accepted because all it adds to the green one is
  the record. Why documents outside the record, a decision's own prose among them, are not read with it is unexplained, no source giving a
  reason. A move by code is no such case: that code has not been checked with the snapshot's. A green kept over a conflict may also be
  passed by the next snapshot, which holds the filings.
  - A snapshot taken before a feature moved holds the folder in its old place, often with the very edits the move carried; git reads the two
    as a conflict. The filing that moved it held the snapshot, so `develop`'s copy has all the snapshot's.
