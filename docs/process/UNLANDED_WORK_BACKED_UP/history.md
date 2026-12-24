## A backup on GitHub at every stop (2026-10-04, 321 T01, T03, T04)

- **Weighed**: the GM's question of that day (feature 321's request.md): nothing unlanded reached GitHub.
  When to push: at every save, at `sync-in`, or at the stop. Where to run the sweep of old backups, which the
  spec left to the plan. How to run the step after a push that ends in a dozen ways. What to do with a backup HEAD does not descend from.
- **Taken**: the stop (`backed_up_at_stop`), to a branch on GitHub alone (`remote_branch_only`), never forced (`fast_forward_only`),
  deleted once main holds it, with the sweep at the same step (`deleted_once_on_main`), a failure changing nothing
  (`failure_is_one_line`), and the two guards left as they were, their passing of it held by cases (`guards_pass_it`).
- **Rejected**: a push at every save: the GM's words there set it aside for its time. The sweep at `sync-in` once a day, in
  `make idle-tests` or as a target of its own: each needs a timer file, or is a command nobody runs.
  `( push_cmd ) || rc=$?`: bash ignores `set -e` there, so a failed push would fall through. Refusing other branch names on GitHub, and
  a target listing the backups: neither was asked for (the spec's first review).
- **Reopens**: work lost that no backup held; or the step's time noticed at a stop, which is what the GM asks of a safeguard that has
  never been needed (RN-032).

## A tool's landing backs nothing up (2026-10-11, commit 1e4b6892cd, which no task records)

- **Weighed**: `make land-tooling` lands from a worktree of a fixed name. A refused landing left its tip on that name's backup, no later
  landing descended from it, and every one after warned that HEAD was not backed up.
- **Taken**: `off_in_tool_trees`, for the reason `why.md` gives there.
- **Reopens**: a tool's tree comes to hold commits that stand in no session's tree.

## The backup by itself (2026-11-07, commit 53cb7b2b46, which no task records)

- **Weighed**: the GM's words of that day, which the commit holds: landings were to stop until the landing tests' time was down, those
  tests being overhead where the work is saved on GitHub already. A stop saved the work only by way of the landing and its gate.
- **Taken**: `saved_without_landing`, the stop's own step with nothing before it.
- **Reopens**: the staged tiers make a save apart from a filing needless.

## The lane's landing too (2026-11-27, 461 T14's plan section)

- **Weighed**: whether the lane's landing, run in a worktree of its own, keeps the setting the tool it replaced had passed.
- **Taken**: it does (`off_in_tool_trees`): that worktree is no session's.
- **Reopens**: as for a tool's landing, above.

## `staging` and `develop` are backed up another way (2026-11-28, 461 D16, T145)

- **Weighed**: under the staged tiers unlanded work stands on two branches that no session's stop pushes. The options were this
  decision's step under a name of its own for them, or a push of the two branches themselves; and how often.
- **Taken**: a push of the two branches themselves, only when work is stuck short of main, by a tool of its own. This step is unchanged,
  and its sweep reads `backup/` names alone (`deleted_once_on_main`), so it leaves the two standing.
- **Rejected**: a backup branch for `staging` under this step, which the plan had first named: the GM's later words of that day (feature
  461's request.md) took its place.
- **Reopens**: work lost from a tree that neither push had reached.

## Each call to GitHub is bounded (2026-12-01, 463 T069, commits 84436a31e3 and 54639992bf)

- **Weighed**: a check run's sync suite had stood 77 minutes in the backup push, blocked while the container was at its limit of
  processes; a GitHub that never answers would hold a stop the same way. Whether git's words up to the cut belong in the line.
- **Taken**: a bound on each call, `SYNC_BACKUP_SECS`, a GUESS, and on no answer the bound alone as the reason (`failure_is_one_line`).
- **Rejected**: git's words beside the bound: the killed push's own message got into the line in 2 of 6 runs, and is not why it failed.
- **Reopens**: a push that GitHub was still taking is cut at the bound.

## The conversion (2026-12-24, 526 T54)

- **Weighed**: the old text says a backup is deleted once main holds it, and the code keeps a tree's own where HEAD does not descend
  from it. The text brought to the code, or the code to the text. And whether the push of `staging` and `develop` is a rule of this
  decision, whose text never held it.
- **Taken**: the text stands (`deleted_once_on_main`) and the code is to follow, filed as 526 T66. The two branches' push is left out
  and filed for an owner, 526 T67.
- **Rejected**: the text brought to the code: HEAD goes without a backup there, and the GM is asked for a merge main has made needless.
- **Reopens**: a ruling that puts the two branches' push here.
- **Measurements**:
  - `measurements/results/2026-12-24T20-48-06Z/`: 3 backups stood on GitHub, none held by main, 1 or 2 commits ahead of it each: two
    of `make land-tooling`'s tree from before its landings were left out, and one of a `-land` tree of 2026-11-25.

## The push of `staging` and `develop` is this decision's (2026-12-24, 526 T67)

- **Weighed**: which decision owns the push 461 T145 built, by `docs/process/placement-checklist.md`. Its rule: a branch of the tools that
  stands ahead of main past a bound is pushed to GitHub; its reason: stuck work would be lost with the disk. The idents asked: this one,
  `NO_LOCAL_BRANCHES`, `HISTORY_NEVER_REWRITTEN`, `LANDING_TAKES_FINISHED_WORK`, and an ident of its own.
- **Taken**: this one, by the first question: the same rule for the same reason at another moment, a move of the branch in place of a stop.
  Two rules, `staged_pushed_when_stuck` and `staged_push_holds_nothing`, saying what the code does; no behavior and no figure changed.
- **Rejected**: `NO_LOCAL_BRANCHES`, which says who may make or move a branch, not what is saved off the machine;
  `HISTORY_NEVER_REWRITTEN`, whose no-force this push only keeps; `LANDING_TAKES_FINISHED_WORK`, which says what may reach main, where
  this push acts on what has not. An ident of its own: it would state this decision's reason a second time.
- **Reopens**: `STAGE_BACKUP_COMMITS` weighed again (filed, 526 T89): the count fired more often than the time it was meant to back up.
- **Measurements**:
  - `measurements/results/2026-12-24T21-27-44Z/`: 1535 pushes of the two branches from 2026-11-29, 48 failed, median 2.49 s each; since main
    last moved, the count bound fired 199 of 212 repeat pushes of `staging` and 109 of 137 of `develop`.
