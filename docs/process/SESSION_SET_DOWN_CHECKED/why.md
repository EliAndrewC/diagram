A turn that ends with work left and nothing running leaves the session idle until somebody looks, overnight at worst. A block at the
Stop itself would catch that, but it would also hold the session at each of its waits, and every such block costs a turn.

- **`idle_check_says`: the check has to be able to say nothing.** A cron always submits a prompt, and a notification hook cannot speak to
  the session. A background Stop hook wakes the session only when it exits with a refusal, so it can look and stay silent. Each idle
  stretch begins at a Stop, so one check a Stop covers them all.
  - The 300 s is a GUESS, from the GM's suggestion of a check every five minutes. `L7R_IDLE_CHECK_SECS` sets it for a test.
  - The check reads open tasks alone. What else the session owes is `COORDINATOR_KEPT_AWAKE`'s (`docs/process/COORDINATOR_KEPT_AWAKE/`).
- **`open_work_told`: the reason is recorded, not only the stop.** A set-down is a row with its reason, and a wait on the GM is one too:
  `WHY="awaiting the GM on <what>"`. A question passed as a way out would let through the quiet turn the check exists for, a closing
  "shall I go on?" while the GM sleeps.
  - It covers the feature of the last `make task-start`, whose status line does not close it; the GM's own review box is no open task.
    A tree where nothing was started is told nothing. Why the line is drawn at the last start is unexplained.
  - Which task is named is the scheduling policy's pick (`docs/process/BUILDER_SCHEDULING_POLICY/`), else the feature's first that can start.
  - What may refuse a set-down is not this decision's; the usage cap's hold is `FEATURE_RUN_UNATTENDED.set_down_held`.
- **`active_silent`: whatever runs will wake the session when it ends**, and that turn's Stop starts the next check. The harness's own
  list of running work is taken at its word, an empty one too, and is read again after the wait, since a shell may have ended meanwhile.
- **`runner_counted`: a builder the lane's runner starts is a process of its own**, in no list of the session's. It counts while it holds
  a pool tree and the process its launch record names is alive; one that ended, or gave its tree back, does not.
- **`running_read_in_order`: a resumed agent has an old final notice behind it**, so launches and notices read as two sets call it
  finished. An interim notice cannot be read alone either way: most such agents are still working, and some never notify again, which
  would silence the check for good. Only the agent's own transcript tells them apart; an agent with none is not running.
- **`held_unnamed`: a nudge must not press the session against a binding ruling.** Only a later set-down ruling ends a hold; a
  `make task-start` does not. The ruling is free prose, so its words are matched by form, a convention. A log that cannot be read
  holds nothing, which costs a nudge and never a refusal.
- **`waiting_unnamed`: a task that cannot start is no next step.** It waits where its line's `(waits: <when>)` clause is unmet, where it
  comes `after T<n>` an open task or an open task's line says it `lands before` it, or where a question the GM has not answered names it. A
  clause that does not parse is no wait: the session then sees a task it cannot start, rather than never seeing one it could. A bare date
  is not a form, because no landing stands behind it.
- **`said_once`: a repeat would only wake a session that heard the block and chose to wait.** A compaction may drop the block from what the
  session holds, so it is said in full again after one. A session with no id has no record and is told each time.
- **`coordinator_only`: the others have nobody to wake.** A subagent or a started session is not the one that decides what is worked next,
  and a headless session ends with its turn, so its process would only stay up for the wait.
- **`read_error_passes`: a check that spoke on every error would wake the session after each of its turns.**
