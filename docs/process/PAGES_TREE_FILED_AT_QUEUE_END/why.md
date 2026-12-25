The pages tree had no way to hand in. It is a linked worktree, which `make file-staged` refuses, and a page session is no builder, so
`make builder-done` is not its command either. Finished research sat in the tree until somebody noticed and carried it by hand.

- `queue_files_at_end`: the end is the one moment when no session of the queue works in the tree, and it needs nobody to remember it. A
  filing moves the tree's checkout, so one made earlier could move it under a session. The sessions commit their own work, so there is
  nothing for the filing to commit. A queue stopped early files too, since its earlier sessions' commits are finished. Why a runner that
  fails files nothing is unexplained, no source giving a reason; the tree is then free for `make file-pages`.
- `current_build_at_end`: a queue runs for hours. The build it started on may be removed by its end, or be too old to know the tree, and
  both had stopped filings.
- `outcome_in_last_line`: the last line is the one a waiting session reads, and a bare `ALL DONE` over a filing that failed read as
  success. It still opens `ALL DONE`, which every wait looks for. The 200 characters, `WHY_CHARS`, are a GUESS at the length of a
  refusal's first clause; the log's `filed` line holds the whole.
- `synced_for_next_queue`: the next queue starts from what `staging` holds. A tree whose filing stopped is not synced, since `staging`
  does not hold its commits; it stays where it was.
- `running_queue_held`: a filing by hand would move the checkout under a running session.
  - The runner marks the queue in the tree's own git directory, so a queue in one pages tree holds no other. The mark stands through the
    queue's own filing, which is let through by the runner's pid: were it taken down first, a filing by hand could race that one.
  - The mark holds only while its pid is a live process whose arguments name its run log, so neither a killed runner nor another process
    given the same pid keeps a tree from being filed.
  - A session started in the tree by hand, with no queue, leaves no mark, and this rule does not see it.
- `own_door`: a filing can stop on a conflict that only a reader can settle, so the end needs a way to be run again. The refusal stands in
  the filing itself and not in `make file-pages` alone, so running the gate's own command is held too.
