A filing of files under `specs/` alone, new or edited, goes onto `develop` at once, not at the next promotion

It covers every filing `make file-staged` puts on `staging`, while the setting `start-base` is `develop`.

- `specs_alone_laid_at_once`: a filing is laid onto `develop` as a commit of its own, with no run of the promotion's checks, where every
  file it adds or edits is under `specs/` and its edits merge cleanly with `develop`'s copies. A filing with any other file, one taken
  away, or one of the grounds below waits whole for the promotion. A process decision's
  `refs.json`, written beside the filing by its door, holds nothing back: `develop` gets one written from its own tree. A filing that finds
  `develop` moved by another is laid on the tip that stands, up to four times.
- `own_change_alone`: only the filing's files are laid. A line a hand-in wrote on `staging` stays off `develop` until it is promoted
  with its code. `staging` takes the laid commit before `develop` moves.
- `waits_where_it_would_break`: a filing of files under `specs/` alone still waits where:
  - it edits a file `develop` lacks, or a `tasks.md` that `develop` holds with other text;
  - `develop` does not hold the task's feature at the same path, or holds a file it adds, or the task's id on a line;
  - a feature is new and `specs/` has another layout on `develop` than on `staging`;
  - it finishes a task, in the task's own file or as a tick in a list;
  - a check that `LANDING_TAKES_FINISHED_WORK.filing_holds_back` lists would refuse `develop` for it;
  - `staging` lacks `develop`'s tip or cannot take the laid commit.
- `green_promoted_over_filings`: a snapshot of `staging` that ran green is promoted although changes of the record alone moved `develop`
  while it ran: the two are merged, `staging` takes the merge and `develop` moves onto it. The record is any file under `specs/` or
  `docs/process/audits/`, and the review ledger. Where the merge conflicts, the green is kept, the conflict named, and the promotion tried
  again once `develop` moves. Where anything else moved `develop`, the promotion stops and says so, and that green is not kept: the
  promotion, started again by the next filing or hand-in, checks a snapshot anew.

Nothing is refused, so there is no escape: a filing that waits is on `staging` already, its reply says why it waits, and the next
promotion brings it. To have a new task on `develop` at once, file it apart from what waits.
