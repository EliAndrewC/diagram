Several builders file tasks from trees of their own at the same time, and each tree lags what the others have filed. Two builders who
each took the next number of their own tree filed the same number twice, and the tasks had to be renumbered by hand.

- `one_filing_at_a_time`: a filing writes its text, runs the quick checks and may take its text out again. Two that overlapped lost both
  tasks, each putting back the files as it had first read them. The lock is per feature because ids are.
  - The 120 s, `LOCK_WAIT_S`, is a GUESS. It is meant to outlast two runs of the quick checks and the filing's own way onto `staging`, and
    still to refuse a holder that hangs. It falls short: a filing's whole call takes a median of 45.5 s and one in ten takes 106 s or
    more, so a filing behind others that are still working is refused too, 12 of them in the days measured.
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
