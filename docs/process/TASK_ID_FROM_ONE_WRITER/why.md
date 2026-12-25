Several builders file tasks from trees of their own at the same time, and each tree lags what the others have filed, so a number read from
one tree alone may already be taken. `make claim` numbers features the same way, under a lock and a ledger of its own; no source says why
the two are kept apart.

- `one_filing_at_a_time`: a filing writes its text, runs the quick checks and may take its text out again. That puts the files back
  as it first read them, which would erase another filing's text written meanwhile. The lock is per feature because ids are; the
  standalone tasks are one series of ids, so they share one.
  - The 120 s, `LOCK_WAIT_S`, is a GUESS. It is meant to outlast two runs of the quick checks and the filing's own way onto `staging`, and
    still to refuse a holder that hangs. It falls short: a filing's whole call takes a median of 45.5 s and one in ten takes 106 s or
    more, so a filing behind others that are still working is refused too, 12 of them beside 152 filings made. These figures are of
    2026-12-21 to 2026-12-25, from the run `measurements/results/2026-12-25T07-30-00Z/`; a call's time is an upper bound on the lock's hold.
- `id_past_every_branch`: the coordinator's tree is not moved when a builder's work reaches `staging`, so it can lack an id that
  `staging` or `develop` holds, and the filing would stop there on a taken id. Nothing is fetched under the lock, so what another
  machine filed is not seen: the rule holds for one repository on one machine, as the builders' trees are.
  - A moved task's title quotes its old id. Counted, it would send the feature's numbers far past its own.
- `reserved_before_written`: what a tree has filed and not committed stands on no branch, so only a shared record shows it to the others.
  A folder in no git repository has no other tree, and keeps none.
- `unfiled_id_given_back`: a refused filing left nothing that could be referred to. A filed task may be named in commits and other
  tasks, so its number is never used again. Where the record cannot be rewritten the id is lost, which leaves a gap and no clash.
- `standing_id_refused`: this is the net under the count, for a task whose file name is its id. Why `main` is not asked here is
  unexplained, no source giving a reason; the count has already gone past its ids.
