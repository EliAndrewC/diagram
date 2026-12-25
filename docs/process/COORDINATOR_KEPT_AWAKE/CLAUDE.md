The coordinating session never ends a turn with work owed and nothing set to wake it

- `coordinator_alone`: the Stop rules pass a subagent and a session the lane's runner or another session started, told by its own
  process; the watchdog's start skips them and every tree but the coordinator's.
- `lane_wait_running`: held over an open batch, a waiting hand-in or lane work an hour (GUESS) short of `develop`, no lane-wait or
  watchdog running.
- `woken_only_to_act`: the lane's wait ends only on a line that asks something of the session. A line marked `info` is kept, and
  summed up ahead of the next that asks. So, where the runner hands the work out (`run-dispatch` at `runner`), is a line naming a
  repair a builder takes, and a stall's while anything alive works the lane. A line of an unknown kind wakes. No escape.
- `decline_said`: a runner's step that forms no batch while hand-ins wait writes why to the lane's log and `make lane`, once a
  state, and wakes the session once that state has stood 15 minutes (GUESS).
- `unbuilt_fixup_said`: a batch's fix-up with no commit 45 minutes (GUESS) after it was asked or last briefed wakes the session, and
  again each 45. While the builder the runner sent works, a line that wakes nobody stands in its place. One whose only processes are
  its Stop hook's wait is idle, not at work.
- `unheld_repair_said`: a lane repair with no builder at work on it for 15 minutes (GUESS), and not the runner's own to do, wakes
  the session once a stall, with why it is passed over or the tree that holds it.
- `unwoken_stop`: held over an open owed item, due or not, on a quiet lane, unless a wait, the watchdog or the session's agent or
  background task runs.
- `owed_dispatch_stop`: held over an owed tier review or fix-up check undispatched, whatever runs.
- `wait_for_conditions`: a promise to act at a stage is a background `make wait-for COND=` or `make owe WHEN=`, exiting when it
  holds, even at once, or at 90 minutes (GUESS). A final message putting a step off until a named task lands is held until
  `landed:<feature> T<n>` is waited on; `LANDING_OK: <why>` passes where no step of the session's waits. A filing waits on nothing:
  `make owe` refuses one put off (`FILING_WAITS_OK="<why>"`), a tick on a condition aside, and the Stop is held over the
  coordinator's commits or kept files' edits `staging` lacks, no filing running (`make stop-pass RULE=unfiled WHY=`).
- `under_way_said_held`: a final message saying the session's own work goes on past the turn is held while nothing of the session
  runs but a watcher, and no open owed item that line names would wake it. Instead: start the work, register its wake (`make owe`),
  or say what is left. A line `UNDERWAY_OK: <why>` passes where something else will wake it.
- `watchdog_idle_wake`: `make watchdog`, started at session start and each Stop, checks each minute, waking the session on a finding
  once idle a minute (GUESS), the lane's owed lines at once. Down 10 minutes while the lane runs, the stall watchdog says so, then
  hourly, and starts a stand-in, whose findings are owed lines. `make watchdog-stop REASON=` stops it, nothing started over the
  stop, which is said too; no escape. A tree held 10 minutes (GUESS) with no live builder is such a finding, said again hourly. It
  also says, once each, where the status line shows for 10 minutes more builders than their count, an empty held tree, or a stage
  with no process or switched off (GUESS); its queue a third up in 6 hours, by 5 or more (GUESS); or a priority of the GM's an hour
  unmoved, its line on `staging`, with nothing in motion that explains it. Neither the pool's pause nor a `make lane-hold` silences
  these.
- `progress_judged`: the watchdog also says, then hourly, a promotion check or a validation batch that has run 3 times (GUESS) the
  median of its tier's last ten (GUESS) green runs and at least 30 minutes (GUESS); `develop` or `main` unmoved an hour (GUESS) with
  work queued for it; and live builds that read different counts of compiler places. A hold
  silences its own tier's (`deliberate_stop`), never the compiler places'. No escape.
- `still_command_said`: the watchdog also says, then hourly, a command of any session's or agent's Bash tool whose whole process
  tree has for 20 minutes (GUESS) spent no CPU, written nothing and started or ended no process, with its owner and the kill to run.
  It kills nothing. A `make` that waits by design is passed over; no hold silences it.
- `stray_code_said`: the watchdog also says, then hourly, a live process started by a script of a worktree 12 hours (GUESS) behind
  `develop`, or of the lane's tree while validation is off and its scripts are not `develop`'s; and 3 tools (GUESS) built in an hour
  into a folder nobody owns. A tree a builder holds or a live session stands in is never said; no hold silences it.
- `promotion_idle`: the watchdog also says, then each 10 minutes (GUESS), that changes wait on `staging` with no batch in test for 3
  minutes (GUESS) from the later of the last batch's end and the oldest change's arrival, and what the runner does. A lane hold that
  stopped the tier, or a repair in work, is named as held on purpose, once. No other alarm says it; no escape.
- `research_idle`: the watchdog also says, once, a research place (the knob `research-trees`) empty for 10 minutes (GUESS) while a
  pages tree holds work `staging` lacks or an open research task can start, with the command that starts it. No escape:
  `make pool-hold` the task, or lower the knob.
- `watchdog_guarded`: a second waiter of the coordinator's hooks, one by its lock, wakes the session once no watchdog has run for 3
  minutes, whatever the reason, then every 10, till one runs; after a wake, counted from the session's last write. A stop is quiet
  for its `FOR=<minutes>` alone: 10 by default (GUESS), 120 at most (GUESS). The watchdog says where that waiter is gone. New code
  is taken up by `make watchdog-restart`, never by a stop. No escape: a new stop names a new time.
- `one_wake_up`: a `make lane-wait` is refused while one or the watchdog runs; the command's `LANE_WAIT_OK="<why>"` passes. A hand
  start of `make watchdog` while one runs is refused too, with no escape: the turn's end starts it again by itself.
- `pause_holds_wake`: the pool's pause silences none of this decision's Stop rules (the pool and hold rules it does silence are
  others'), nor the watchdog; a soft cap's pause (`make pool-pause SOFT_CAP=1`) silences its Stop rules until it lifts, and the owed
  list names a due item once under it.
- `deliberate_stop`: a recorded `make lane-hold` silences the alarms of the tier it holds and nothing else. A tier that has begun a
  run since the hold is not held by it. Held: no Stop over the lane's work or its stall, none of its slow runs, reds or unmoved
  branch said, `promotion_idle` named as held on purpose, promotion's heartbeat owing nothing. The owed dispatch and the owed list
  still hold. A passing Stop says the hold in a line, once a day where it is the GM's own.
- `restart_on_update`: with the knob `session-restart` on (default off), the lane's runner restarts the session onto an installed
  Claude Code update, one try an update, only while its turn is over, nothing but background shells is in flight, no terminal is
  attached, no `make` of its own runs and the GM has written nothing for 10 minutes (GUESS); its start then says what stopped, and
  the end of that turn starts the watchdog again. No escape: the knob.

**Escape**: a final-message line `LANE_WAIT_OK: <reason>`, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, passes the Stop
rules, recorded; over an owed dispatch, or a
stall with neither running, only for the GM's stop or the soft cap's set-down.
