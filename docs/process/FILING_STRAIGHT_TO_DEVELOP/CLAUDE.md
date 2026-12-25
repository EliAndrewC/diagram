A filing that changes only the record of the work goes onto `develop` at once, not at the next promotion

It covers every filing `make file-staged` puts on `staging`, while the setting `start-base` is `develop`. The record of the work is any
file under `specs/` or `docs/process/audits/`, and the coordinator's other own files (the review ledger).

- `record_laid_at_once`: where every path the filing changed is the record, its change is laid onto `develop`'s tip as a commit of its
  own, with no run of the promotion's checks. A filing that carries one other path waits whole for the promotion. A process decision's
  `refs.json`, written beside the filing by its door, holds nothing back: `develop` gets one written from its own tree.
- `own_change_alone`: only the filing's change is laid. A line a hand-in wrote on `staging` stays off `develop` until it is promoted
  with its code. `staging` takes the laid commit before `develop` moves, so `staging` always holds `develop`.
- `conflict_laid_as_addition`: a filing that conflicts on `develop` is laid there all the same where it only adds: tasks, their plan
  sections, queue lines, or words at the end of a request. A conflicting one that changes or takes away what stands waits; one that
  merges cleanly is laid today whatever it changes.
- `waits_where_it_would_break`: a filing of the record alone still waits where it closes or reopens a feature; would put one task id on
  two lines of `develop`, or take off a task line `staging` holds; ticks a task whose review record or plan section is on `staging`
  alone; would make the landing refuse `develop`; or where `staging` lacks `develop`'s tip, cannot take the laid commit, or another
  writer moved `develop` meanwhile.
- `green_promoted_over_filings`: a snapshot of `staging` that ran green is promoted although filings of the record moved `develop` while
  it ran: the two are merged, `staging` takes the merge and `develop` moves onto it. A `develop` moved by anything else is left alone
  and said. Where the merge conflicts, the green is kept, the conflict named, and the promotion tried again once `develop` moves.

Nothing is refused, so there is no escape: a filing that waits is on `staging` already, its reply says why it waits, and the next
promotion brings it. To have its tasks on `develop` sooner, file what only adds apart from what changes or carries another path.
