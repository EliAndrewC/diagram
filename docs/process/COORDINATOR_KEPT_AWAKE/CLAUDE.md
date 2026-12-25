The coordinating session never ends a turn with work owed and nothing set to wake it

- `coordinator_alone`: the Stop rules pass a subagent and a session the lane's runner or another session started, told by its
  own process; the watchdog's start skips them and every tree but the coordinator's.
- `lane_wait_running`: held over an open batch, a waiting hand-in or lane work an hour (GUESS) short of `develop`, no
  lane-wait or watchdog running.
- `unwoken_stop`: held over an open owed item, due or not, on a quiet lane, unless a wait, the watchdog or the session's
  agent or background task runs.
- `owed_dispatch_stop`: held over an owed tier review or fix-up check undispatched, whatever runs.
- `wait_for_conditions`: a promise to act at a stage is a background `make wait-for COND=` or `make owe WHEN=`, exiting
  when it holds, even at once, or at 90 minutes (GUESS). A final message putting a step off until a named task lands
  is held until `landed:<feature> T<n>` is waited on; `LANDING_OK: <why>` passes where no step of the session's waits.
  A filing waits on nothing: `make owe` refuses one put off (`FILING_WAITS_OK="<why>"`), a tick on a condition aside, and
  the Stop is held over the coordinator's commits or kept files' edits `staging` lacks, no filing running (`make stop-pass RULE=unfiled WHY=`).
- `watchdog_idle_wake`: `make watchdog`, started at session start and each Stop, checks each minute, waking the session
  on a finding once idle a minute (GUESS), the lane's owed lines at once. Down 10 minutes while the lane
  runs, the stall watchdog says so, then hourly, and starts a stand-in, whose findings are owed lines.
  `make watchdog-stop REASON=` stops it, nothing started over the stop, which is said too; no escape.
  It also says, once each, where the status line shows for 10 minutes more builders than their count, an empty held tree, or a stage
  with no process or switched off (GUESS); its queue a third up in 6 hours, by 5 or more (GUESS); or a priority of the GM's an hour
  unmoved, its line on `staging`, with nothing in motion that explains it. Neither the pool's pause nor a `make lane-hold` silences these.
- `stray_code_said`: the watchdog also says, then hourly, a live process started by a script of a worktree 12 hours (GUESS)
  behind `develop`, or of the lane's tree while validation is off and its scripts are not `develop`'s; and 3 tools (GUESS)
  built in an hour into a folder nobody owns. A tree a builder holds or a live session stands in is never said; no hold
  silences it.
- `promotion_idle`: the watchdog also says, then each 10 minutes (GUESS), that changes wait on `staging` with no batch in test for
  3 minutes (GUESS) from the later of the last batch's end and the oldest change's arrival, and what the runner does. A
  lane hold that stopped the tier, or a repair in work, is named as held on purpose, once. No other alarm says it; no escape.
- `research_idle`: the watchdog also says, once, a research place (the knob `research-trees`) empty for 10 minutes (GUESS) while a pages
  tree holds work `staging` lacks or an open research task can start, with the command that starts it. No escape: `make pool-hold`
  the task, or lower the knob.
- `watchdog_guarded`: a second waiter of the coordinator's hooks, one by its lock, wakes the session once no watchdog has run
  for 3 minutes, whatever the reason, then every 10, till one runs; after a wake, counted from the session's last write.
  A stop is quiet for its `FOR=<minutes>` alone: 10 by default (GUESS), 120 at most (GUESS). The watchdog says where that
  waiter is gone. New code is taken up by `make watchdog-restart`, never by a stop. No escape: a new stop names a new time.
- `one_wake_up`: a `make lane-wait` is refused while one or the watchdog runs; the command's `LANE_WAIT_OK="<why>"` passes.
- `pause_holds_wake`: the pool's pause silences none of this decision's Stop rules (the pool and hold rules it does silence
  are others'), nor the watchdog; a soft cap's pause (`make pool-pause SOFT_CAP=1`) silences its Stop rules until it lifts,
  and the owed list names a due item once under it.
- `deliberate_stop`: a recorded `make lane-hold` silences the alarms of the tier it holds and nothing else. A tier that has begun a run
  since the hold is not held by it. Held: no Stop over the lane's work or its stall, none of its slow runs, reds or unmoved branch
  said, `promotion_idle` named as held on purpose, promotion's heartbeat owing nothing. The owed dispatch and the owed list still hold. A passing Stop
  says the hold in a line, once a day where it is the GM's own.
- `restart_on_update`: with the knob `session-restart` on (default off), the lane's runner restarts the session onto an installed
  Claude Code update, one try an update, only while its turn is over, nothing but background shells is in flight, no terminal
  is attached, no `make` of its own runs and the GM has written nothing for 10 minutes (GUESS); its start then says what
  stopped, and the end of that turn starts the watchdog again. No escape: the knob.

**Escape**: a final-message line `LANE_WAIT_OK: <two words or more>` passes the Stop rules, recorded; over an owed
dispatch, or a stall with neither running, only for the GM's stop or the soft cap's set-down.
