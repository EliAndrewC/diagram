The pages tree had no way to hand in. It is a linked worktree, which `make file-staged` refuses, and a page session is no builder, so
`make builder-done` is not its command either. So finished research needs a way of its own onto `staging`.

- `queue_files_at_end`: the end is the one moment when no session of the queue works in the tree, and a filing moves the tree's checkout.
  The sessions commit their own work, so only the review-ledger rows the runner wrote after them are left to commit; uncommitted, they
  would make a filed tree read as unfiled.
  - A queue is stopped early by its own runner: a follow-on brief is refused, or a session's failure names a usage limit that resets more
    than 6 hours away (`HEADLESS_SESSION_RESUMED.far_reset_stops`, whose why.md gives the 6 hours' ground). The briefs left are dropped. It
    files, since its earlier sessions' commits are finished. A session that ends in failure otherwise stops nothing, and the next brief
    runs.
  - A runner fails where it cannot go on: a step or a session's command cannot be started, a directory or log cannot be written, or the
    runner is killed. Its log has no `ALL DONE`. Why it then files nothing is unexplained, no source giving a reason; the tree is free
    for `make file-pages`, and the end of the next queue there files it too.
- `current_build_at_end`: a queue runs for hours, and a kept build may be removed before it ends. Everything before those two steps is
  the runner's own process, which keeps the build it started on. No source says why the rule stops at the end.
- `outcome_in_last_line`: the last line is the one a waiting session reads, so it carries the outcome. It still opens `ALL DONE`, which
  every wait looks for. The 200 characters, `WHY_CHARS`, are a GUESS at the length of a refusal's first clause; the log's `filed` line
  holds the whole.
- `synced_for_next_queue`: the next queue starts from what `staging` holds. A tree whose filing stopped is not synced, since `staging`
  does not hold its commits; it stays where it was. Why uncommitted edits are carried is unexplained, no source giving a reason. An edit
  of a file the tip changed too is laid onto the tip's text. Where one does not fit, the tree stays at its commit and the filing's words
  name the checkout to run once that work is committed.
- `running_queue_held`: a filing by hand would move the checkout under a running session.
  - The runner marks the queue in the tree's own git directory, so a queue in one pages tree holds no other. The mark stands through the
    queue's own filing, which is let through by the runner's pid.
  - The mark holds only while its pid is a live process whose arguments name its run log, so neither a killed runner nor another process
    given the same pid keeps a tree from being filed.
  - A session started in the tree by hand, with no queue, leaves no mark, and this rule does not see it.
- `own_door`: a filing can stop on a conflict that only a reader can settle, so the end needs a way to be run again. The refusal stands
  in the filing itself and not in `make file-pages` alone, so running the gate's own command is held too. Any other tree has its own way
  in: the coordinating session's `make file-staged`, a builder's `make builder-done`. No source gives a further reason for refusing them
  here.
- `stopped_by_command`: only the runner files its tree and closes its log. On 2026-12-23 a tenth queue's runner was ended by hand: its log
  had no last line, and the GM's status line read that session dead for nine minutes.
