A filing that only adds files - a new feature, a new task - goes onto `develop` at once, not at the next promotion

It covers every filing `make file-staged` puts on `staging`, while the setting `start-base` is `develop`.

- `new_files_laid_at_once`: a filing is laid onto `develop` as a commit of its own, with no run of the promotion's checks, where every file
  it changes is new and is a new open task's own file, a feature's or a standalone one's, or stands in the directory of a feature that
  neither `develop` nor `staging` held. Any other filing waits whole for the promotion: a change of a spec, a plan, a request or a task that
  stands, a tick, a task filed as a line, a row of the review ledger. A process decision's `refs.json`, written beside the filing by its
  door, holds nothing back: `develop` gets one written from its own tree. Two filings made at the same moment both go on: one that finds
  `develop` moved is laid on the tip that stands, up to four times.
- `own_change_alone`: only the filing's files are laid. A line a hand-in wrote on `staging` stays off `develop` until it is promoted
  with its code. `staging` takes the laid commit before `develop` moves, so `staging` always holds `develop`.
- `waits_where_it_would_break`: a filing of new files still waits where `develop` does not hold the task's feature at the same path; where a
  feature is new and `specs/` has another layout there than on `staging`; where `develop` holds a file of that path, or the task's id on a
  line; where the task is finished as it is filed; where the landing would refuse `develop` for it; or where `staging` lacks `develop`'s tip
  or cannot take the laid commit.
- `green_promoted_over_filings`: a snapshot of `staging` that ran green is promoted although changes of the record alone moved `develop`
  while it ran: the two are merged, `staging` takes the merge and `develop` moves onto it. The record of the work is any file under `specs/`
  or `docs/process/audits/`, and the coordinator's other own files (the review ledger). A `develop` moved by anything else is left alone
  and said. Where the merge conflicts, the green is kept, the conflict named, and the promotion tried again once `develop` moves.

Nothing is refused, so there is no escape: a filing that waits is on `staging` already, its reply says why it waits, and the next
promotion brings it. To have a new task on `develop` at once, file it apart from any change of a file that stands.
