A landing writes no tracked file onto main: its records reach main through `staging`, in a hand-in or as a filing

It covers what `make land` writes, from its first pass to its push, a lane batch's and a hand landing's alike. Its ticks are
`TASK_TICK_BRANCH.landing_ticks_nothing`'s, and who owes a ledger row is `CHECK_PASS_OWES_LEDGER_ROW`'s. `make land-tooling` is another
route, and commits its own ledger rows. Logs in the git common directory are no tracked files.

- `push_adds_nothing`: the landing makes no commit of its own on the tree it pushes. Its push carries the work it was given alone.
- `compared_file_by_hand_in`: a generated file that a check compares is written again by the hand-in whose work moves its input, in that
  hand-in's one commit: the make-targets page, each touched ident's `refs.json`, the claims index's rows of a unit that moved. A filing
  and `make tick` write the touched `refs.json` too.
- `rest_filed_to_staging`: what only the landing can write is committed in a scratch tree at `staging`'s tip, goes onto `staging` by the
  filing's own steps, and reaches main with the next batch. It is the claims carries and known drifts the landing records, what its gate or
  cohort regenerates under `pool/`, and the ledger rows of a task whose hand-in wrote none. At a hand-in's first pass, the carries and
  the drifts stay in the tree for its commit, and no ledger row is filed.
- `landing_tree_put_back`: the landing's own tree is put back to its HEAD for each record written there, whether or not the filing went
  through; the owed ledger rows are never written there. A filing that stops, or that holds a part back, is said with its reason and
  never as filed. An unfiled carry, drift or ledger row is then refused by its own check, and the next gate writes `pool/` again.
- `filed_claims_row_answers`: the claims gate reads `staging`'s carries and known drifts beside its own tree's, so a filed row counts at
  once. A carry counts only while its task stands open there. A filed ledger row is `CHECK_PASS_OWES_LEDGER_ROW.staging_row_counts`'s.

No escape opens any of these: they refuse nothing. Instead of a new record written at landing, write it in the hand-in, or file it.
