A page-session queue files its own tree onto `staging` when its last session ends, and nobody files that tree under it

A page-session queue is the headless sessions one `make page-session` starts, one after another, in a pages tree (`pages`, `pages2`
and so on). The sessions commit their own work; these rules say how those commits reach `staging`.

- `queue_files_at_end`: once the queue's last session has ended, a queue stopped early included, its runner files the tree's HEAD onto
  `staging`. It commits nothing but the runner's own review-ledger rows: what a session left uncommitted is named and stays. A queue
  whose runner fails files nothing.
- `current_build_at_end`: that filing, and the step before it that answers the round arbiter's rulings, run on the tools' build that
  stands then, not on the one the queue started with.
- `outcome_in_last_line`: the run log ends `ALL DONE`, or `ALL DONE - ` and what did not go through: `NOT ARCHIVED: ` for a source the
  queue's pages cite and the archive holds no copy of, `NOT FILED: ` for the filing, each with the first 200 characters (a GUESS) of
  what was said, `; ` between them. The queue ends and files either way. For a source: `make archive URL=<u>`, with
  `FILE=<the file the session downloaded>` where the site refuses.
- `synced_for_next_queue`: a tree whose commits `staging` holds is then moved to `staging`'s tip, its uncommitted edits carried.
- `running_queue_held`: `FILING_REPLAYED_NEVER_MERGED.not_under_a_session` as it holds here: any other filing of the tree is refused, nothing
  done, while its queue runs. Instead: wait for the run log's
  `ALL DONE`, then run `make file-pages`. A mark left by a runner that was killed holds nothing.
- `own_door`: the pages trees' command, by `FILING_REPLAYED_NEVER_MERGED.filed_by_own_door`, is `make file-pages`, which files each pages
  tree with no queue running, wherever it is run; `make file-staged` there is refused. It is for an end that did not file: settle what the filing named in that tree, then
  run it.
- `stopped_by_command`: a queue is ended early by `make page-session STOP=<its pages tree> REASON="<why>"`, never by killing its runner. Its
  session is ended and not resumed, no other starts, and the run log says `STOPPED by make page-session STOP=<tree>: <why>`; the end
  is then a queue's usual one. The lane's runner fills the free place while work waits: to keep it empty, lower `research-trees` first.

No escape opens any of these. How a filing lays its commits on `staging`: `FILING_REPLAYED_NEVER_MERGED`.
