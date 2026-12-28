A stalled session is seen and marked from outside every session

No rule here refuses anything, so none has an escape.

- `loop_outside_sessions`: any session's prompt starts one detached loop when none lives. It makes a pass over every live session
  each 5 minutes (`STALL_PERIOD`, a GUESS) and logs each action in `~/.claude/stall-watchdog/log`.
- `stall_shape`: a session has stalled when it has been silent an hour (`STALL_AFTER`, the figure in the GM's request), is not
  waiting on the GM, and has unfinished work in its working tree: uncommitted changes, a HEAD that `main` does not hold, or a
  live make.
- `retry_wait_exempt`: a page-session queue's own session is no stall while the queue is in a current usage-limit retry wait.
- `own_lane_wait_exempt`: a session whose own `make watchdog` or `make lane-wait` runs while a runner of the
  lane lives, either tier's, is no stall.
- `tab_marked`: a stalled session's tab is retitled `⚠ STALLED <idle> - <name>` at each pass, the bell rung once a stall.
- `nudged_in_own_pane`: one nudge a stall is typed, in the session's own pane alone, and only when its input line is empty.
  Nudged, say in one line that you wait on the GM and stop, or check your background work and carry on.
- `host_tab_marked`: a session with no pane of its own is marked on its host's tab, never nudged; with no host it is only logged.
  The log line gives the command that resumes it.
- `long_make_told`: a `make` running over 30 minutes (`STALL_LONG_RUN`) in a session's tree is told to that session, once a
  make, whatever the session is doing. A builder's own check or hand-in (`builder-checks`, `builder-done`, `crate-checks`,
  `rust-test`) is told only past 2 hours (`STALL_BUILDER_RUN`). Kill it by its pid if stuck, else say why it is long.
- `leak_named`: a process over 6 hours old (`STALL_LEAK_AGE`, a GUESS) under a session's shell or the tests' scratch directory is
  named in the log, once. The line is a record only: no session is told, and nothing is killed.
- `lane_watchdog_watched`: each pass asks whether the lane's watchdog runs, and acts when it has been down over 10 minutes while a
  runner of the lane lives: an `owed` line of the lane's log and a line of this loop's log say so, once and then hourly, and a
  stand-in is started. Over a `make watchdog-stop` that stands nothing is started, and the line names the stop and its time.
