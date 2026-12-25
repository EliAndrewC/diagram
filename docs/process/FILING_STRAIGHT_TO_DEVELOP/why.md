A builder's tree starts at `develop`, and a task whose line `develop` lacks is passed over when work is handed out. Left to the promotion,
a new task would wait for `staging` to run green, and a red `staging` makes that wait unbounded, for a file no check of code reads.

- `new_files_laid_at_once`: the line is drawn at new files because no other writer changes them: laid at once they conflict with nothing,
  then or at the promotion. A changed line has two versions, and only the merge on `staging` can say which holds. The GM drew it there: a
  new feature or task is "entirely about new files", and a change of a feature that stands "probably does need to" go through `staging`.
  - A file that stands holds the whole filing back, not its part: a new task filed with a change of its feature may rest on that change.
  - The review ledger and the audits change no feature, and wait too: one question is asked of every filing, with no exception.
  - A decision's `refs.json` is made from the whole tree, so only one written from `develop`'s own tree is right there.
  - With `start-base` at `origin` trees do not start at `develop`, so nothing is laid and nothing said.
- `own_change_alone`: a hand-in's line belongs with its code: on `develop` alone it would say a thing is built that is not there.
  `staging` takes the commit first because the promotion moves `develop` along `staging`; a `develop` that `staging` lacked would stop it.
- `waits_where_it_would_break`: each ground that is about the filing and not the branches is a `develop` that would then be wrong, or would
  turn a later batch red.
  - One id on two lines is refused by the check of the next snapshot and of each landing, with a whole batch behind it.
  - A task laid where its feature does not stand would make a second directory of the feature. A new feature's path is right in one layout
    of `specs/` alone; a standalone task has one path in both, so it is not held.
  - The plan check judges a ticked task by its review record, which may be on `staging` alone, so a task finished as it is filed waits.
  - What the landing would refuse is asked again of the commit laid, since `staging` may hold a review that `develop` lacks.
  - `staging` lacks `develop`'s tip only after a move of `develop` by hand; the merge would carry in work that is no filing's.
  - Where `staging` cannot take the laid commit, `develop` would hold what `staging` lacks, which stops the promotion (`own_change_alone`).
- `green_promoted_over_filings`: filings reach `develop` all day, so a promotion that gave way to each would throw away minutes of green
  checks for a change they do not read. The merged tree itself was run by no check; that is accepted because all it adds to the green one is
  the record. Why documents outside the record, a decision's own prose among them, are not read with it is unexplained, no source giving a
  reason. A move by code is no such case: that code has not been checked with the snapshot's. A green kept over a conflict may also be
  passed by the next snapshot, which holds the filings.
