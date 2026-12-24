A coordinating session that ends its turn is woken only by something it left running or by the GM's next message. Whatever it
owes then waits on the GM noticing, for as long as the GM is away. So an end of turn with work owed leaves a wake source behind,
and each rule here is either one or a check that one runs. No one layer sees every case: the lane's wait knows the lane alone, a
Stop rule judges only at the end of a turn and only what it was written for, and a promise in words is read by no code.

- **`coordinator_alone`: the duty is the coordinator's.** A subagent's Stop passes: the boundary is the Stop rule's first scope,
  the main session's stop, and no source gives its reason. A session the lane's runner started (its environment marker) passes
  because every hook would otherwise read it as the coordinator: its Stop held over the lane would hold the runner's own
  dispatch, and its first prompt would take the lane's unread lines from the session they are owed to. The watchdog's start
  skips the same sessions and any tree but the coordinator's; beyond the runner's, its reason is unexplained. A builder another
  session's shell started is told by `CLAUDE_CODE_CHILD_SESSION` in its own `claude` process: in a hook's environment every
  session has it, and read there it took the coordinator for a builder for 28.8 hours.
- **`lane_wait_running`: the lane's own lines are the wake the session can count on.** The runner lands, ejects and asks for
  repairs without the session, and owes it a line for each; the wait turns those lines into one wake and has no ceiling of its
  own; reds appended to a fix-up are held 30 s (`LANE_APPEND_SETTLE_S`, GUESS: such pairs came 7 to 23 s apart) so a second
  joins the first. It wakes on a line that asks an act of the session - a repair, an arbiter owed, a runner stopped on an error
  (an idle stop is quiet), a runner dead over an open batch past a 30 s grace (GUESS, above a start's 5 s and a short rebuild)
  or a hand-in no runner serves (one a `make lane-stop` left unserved is not said), a supervisor that gave up restarting the
  runner, a hold gone stale (`LANE_HOLD_STALE_S`, 30 minutes, a GUESS: above the slowest gate attempt, 28.5 minutes, so an older
  hold over waiting work is more likely forgotten; the Stop held once over hand-ins waiting under such a hold, naming
  `make lane-release`, is `LANE_HOLD_RELEASED`'s rule), an owed item come due since it
  started, a pick newly offered since it started (one ranked below a standing pick too) with no builder in flight for 10 minutes
  (GUESS, above a builder's report-writing after its hand-in), a handout refusal cleared with the pool idle (at once), the lane
  drained. A hand-in whose runner start failed has nothing else to come while the Stop keeps the wait armed; under a hold no
  runner is no death, the grace running from its release. A line that owes nothing - a batch landed, main fast-forwarded, a
  heartbeat while the lane's log still moves - wakes nothing, and is printed summed up ahead of the next line that does; a wake
  costs a turn of the session's whole context. A batch whose gate hangs writes nothing, so the wait writes the stall's line
  itself once a live runner's open batch has written no line for 45 minutes (GUESS: 1.6 times the slowest honest attempt, 28.5
  minutes, measured from the lane's log) and nothing alive works it - no running check, no held repair; a stall whose fix-up
  builder's transcript stands silent past the bound names that builder, its tree and pid; a batch awaiting its fix-up builder is
  waiting - neither dead nor stalled, its runner idle on purpose - and is said once at 3 hours (GUESS, no fix-up time yet
  measured). Past every line, the heartbeat: the Stop holds, and the wait writes a line each ceiling, while the
  lane's work has waited an hour (GUESS, the period of the hourly check it replaced) to reach `develop` - `staging` ahead of it, a
  batch open, a hand-in it lacks. `origin/main` unmoved behind `develop` holds nothing, since it blocks no further work. It counts
  from the later of the correctness tier's last move of `develop` and the arrival of the oldest work waiting, so a lane idle
  because nothing was handed in is no stall, and a batch still forming, or a lane whose runner wrote a batch's line within the
  stall's 45 minutes (a backup push, a knob or a hold line is no move), wakes no one. A running wait is a lane-wait or watchdog
  of this session's tree (by `-C` or working directory; one of another tree neither passes the Stop nor is refused, unexplained)
  in `/proc`, or this session's background launch with no notice yet whose output was written within a minute (GUESS; the notice
  of a finished wait came 7 s after it exited); a launch silent longer is a dead wait. Its limit: with no batch open, no hand-in
  waiting and no stall it says nothing, which is `unwoken_stop`'s case; an owed review dispatch is `owed_dispatch_stop`'s. Do
  instead: start the watchdog with `run_in_background: true`.
- **`unwoken_stop`: an owed item waiting on an event is never due, yet the session must act when the event comes.** So every
  open item counts, due or not. Any agent or background task of the session's own counts as a wake source for this rule alone,
  since its case is the session's own wake, which any notice gives; the lane rule keeps the wait or the watchdog, the lane's
  lines coming through nothing else. A scheduled wakeup is not read: a `ScheduleWakeup` is refused outside a live `/loop`, and
  `LANE_WAIT_OK` is for such a wake, and for the GM's own message promised. Do instead: start the watchdog.
- **`owed_dispatch_stop`: an owed review is the batch's critical path.** Its gate runs beside the review, so a turn that ends
  over it without the dispatch holds main. So the Stop is held whatever wait runs, until this session's transcript (read back to
  the owed line's time) or the event logs, any session's or agent's, hold a dispatch of the bundle. `LANE_WAIT_OK` passes it
  only for a stop the GM asked for or the soft cap's set-down, the two cases in which the batch is meant to wait. Do instead:
  dispatch the review the block names. Its limit: a dispatch is read by its bundle's path, so one made under another name is not
  seen.
- **`wait_for_conditions`: a promise read later fails where its condition already held when it was made.** The owed list's
  conditions are words no code checks. A waiter checking at its start turns that into an immediate wake, and checking every 15 s
  (GUESS) wakes the session within a quarter minute of the event. Its conditions: a task's line on `develop`
  (`on-develop:<feature> T<n>`), a task's hand-in on `origin/main` (`landed:`), a ref at or past a commit (`ref:<ref> <commit>`,
  the ref's slashes kept), a lane batch landed (`batch:`); `make owe WHEN=` with one of them starts one, a date starts none, and
  a broken form is refused naming the forms. At its ceiling, 90 minutes (GUESS, the no-poll guard's ceiling on a file wait), it
  gives up and says so, so a condition that never comes wakes the session once to arm it again or drop it. That it runs in the
  background is `NO_POLLING.waiter_backgrounded`'s. A landing owes the lane nothing, so a step waiting on one and written only in
  a reply wakes no one: the Stop holds a final message that puts the session's own step off until a named task lands (`once it
  lands, I'll ...`, `I'm waiting on <feature> T<n>`) while that task is off `origin/main` and neither an open owed item nor a running
  `make wait-for` reads its landing. Do instead: run the `make owe` the block names. `make owe` refuses a landing said in words
  (`<feature> T<n> landed`), which nothing reads, naming the condition. `LANDING_OK: <reason>`, two words or more on a line of the
  final message, recorded, is for a task named in passing whose landing the session acts on in nothing. An ejected hand-in has
  not landed, though main's ancestry holds it. Its limits: a wait said another way, or of a task named with no feature, is not
  read, and any other promise stays the owed list's and `unwoken_stop`'s. A filing (`make task-add`, `file-staged`, `tick`) is
  the promise with nothing to wait for: it goes onto `staging` beside a running check, gate or landing. `make owe` refuses one
  its `WHAT=` or `NOTE=` names, printing the command to run now, but for a tick whose `WHEN=` is a condition, the one filing
  with an event to wait on. The Stop is held while the coordinator's tree holds a commit whose change `staging` lacks, or an
  edit of a file the coordinator keeps, and no filing runs. It passes a commit a filing has already held back for what its
  directory owes, and what a running `spec-cycle`, `spec-amend`, `tier-cycle` or `verdict-apply` agent writes, its own to file:
  its feature's directory and the records, a verdict-apply's decision directories; the coordinator's work beside it is held.
  It reads the coordinator's tree wherever in the repository the turn ends. `make stop-pass RULE=unfiled WHY="<why>"`, two words or more and recorded, passes the hold over the
  commits and edits it named, for a filing that truly waits, as on the GM's words; `LANDING_OK` and `FILING_WAITS_OK` are the others'. Its limit: a filing put off in words alone (`file it`) is owed as
  before.
- **`watchdog_idle_wake`: a session stopped past every Stop rule is seen by nothing until the GM.** The watchdog asks, every 60
  s (GUESS), what the Stop rules hold a stop over - an owed item come due by its date or its condition, a free tree with work offered
  (`POOL_TREES_KEPT_BUSY`'s pick; where the lane's runner hands the work out, only once the runner has not filled the tree in 10
  minutes, a GUESS, and has no brief under way, the wake naming what refused it; of the light trees only where fewer work than
  their count and none has been taken for an hour, a GUESS), a dispatch the lane owes, open owed items with nothing running - and a builder tree held 10
  minutes (GUESS) with no live builder and a command of any session's or agent's Bash tool still 20 minutes (GUESS: no CPU, no
  output, no process started or ended), which no Stop rule asks: an agent's hung `find` stood an hour and a half on 2026-12-18 until
  the GM saw it. The wake names its owner and the kill, and kills nothing, since a command may be meant to wait. It steps the lane-wait's own wait too, so the lane's lines need
  no second process. It wakes on a finding only once the session has written nothing for 60 s (GUESS, within the 30 s to two
  minutes the GM gave in 477's `request/01-2026-12-08-a-task-s-box-ticks-when-it.md`), since a turn re-reads the whole context
  and a session at work has begun what it would be woken for; the lane's owed lines wake it at once, as the wait did, since a
  held line could be lost to a busy session's next prompt. A wake names its finding, and one that clears before it prints is no
  wake. A held tree whose builder ended with its report written and nothing left is freed by the watch itself, which goes on;
  only what no automation can do wakes the session. The coordinator's session's start and each Stop start it
  (`coordinator_alone`), its lock allowing one, so it stands again after each wake or death with no remembered step. Each wake
  is judged correct where within 10 minutes (GUESS) the session closed an owed item, briefed a builder, filed a task or made the
  dispatch named; `make watchdog-report` prints the share. A session rightly idle stops it with `make watchdog-stop REASON=`,
  recorded, so a stop is a decision, not a silence. No token passes it: a session woken wrongly does nothing, and the report
  counts a wake with no act in its window as incorrect. The session's starts are not enough: down for 28.8 hours to
  2026-12-22T18:25Z, it told nobody that a check ran past 100 minutes, nor did anything say it was down. So the stall
  watchdog, which outlives every session, asks at each pass (`STALLED_SESSION_MARKED`), and once it is down over 10 minutes
  while a runner lives, says so, once and then hourly, and starts a stand-in, or names the stop that stands and starts
  nothing over it: a stop forgotten while the lane runs is as silent as the outage. A stand-in has no session to
  wake: it writes what it finds as the lane's owed lines, read at the next prompt or by the session's own watchdog, which takes
  its lock over. Its limit: an idle session is not woken by one. Do instead of leaving it down: end the turn, which starts
  the session's own.
- **`promotion_idle`: a tier with nothing in test is no slow run and no red, so nothing told of it.** On 2026-12-24 the runner
  waited 652 s for the shared tools' lock after check-3880, with 38 changes on `staging`, and nobody was told. The GM: "Why did it
  take us over 30 minutes to notice that promotion hadn't started a new batch? I thought that our watchdog was supposed to catch
  that much more quickly." The lane-wait had a line for a frozen tier, but its 30 minutes ran from the last snapshot's start, so a
  batch's own testing counted, and a lane hold placed for validation on 2026-12-22 wrote it owing nothing, though promotion went
  on. So the clock starts when both are true, work waiting and nothing in test, and a hold is the reason only where no runner
  lives and the tier has not run since it was placed. The 3 minutes are past the ordinary: of 392 gaps between batches in the three days to 2026-12-24 the median was 28 s and
  the 95th percentile 130 s. Do instead of waiting it out: act on what the line names, the lock's holder, the dead runner or the
  repair nobody works. Its limit: a red whose search has stopped with no line reads as in test, and is `watchdog_idle_wake`'s.
- **`research_idle`: an empty research place showed nowhere, so the GM saw it first.** Research was started by hand. The GM, 2026-12-24:
  "It just ends up being treated like a thing that you have to remember to do, which, as per our project guidelines, is never how things
  are supposed to work." This line says where the runner's hand-out (`POOL_TREES_KEPT_BUSY.runner_dispatches`) fails. Do instead: the
  command it prints. Its limits: a wait in words it does not know reads as none, and an idle session counts as at work.
- **`watchdog_guarded`: everything down is seen through the watchdog, so its own absence must be seen by something else.** On
  2026-12-24 the session stopped it to take up new code, told the GM it would come back by itself, and it stood off until the GM
  asked: "if the watchdog is ever not running for any length of time, then there should be a background service or something that
  notifies you of that", "Because that watchdog is the way that we see whether other things are down". The stall watchdog's line
  waits for a prompt and the status line wakes nobody. The container has no service manager, so the second waiter runs as the
  watchdog does, by the session's start and Stop hooks, its exit the wake. It asks one thing, the watchdog's lock, every 60 s
  (GUESS), so it stays small and shares none of the watchdog's faults. The stand-in counts as none, since it wakes no session.
  The 3 minutes and the 10 are the coordinator's, unmeasured. After a wake the watchdog is off by design until the turn ends, so
  the 3 minutes count from the session's last write, and from 10 minutes past the wake at the latest: counted from the wake, 109
  of a week's 569 turns would have been interrupted. A stop is a decision for a time, not for good, so past that time the waiter
  speaks. The stop's last line says that nothing starts it again. `make watchdog-restart` leaves no step to forget: the running
  watchdog runs the kept tools' current build in its own place, so what started it is still woken by it. Its limits: each waiter
  goes with the session, and both gone at once are seen by the stall watchdog alone; a session whose hooks were read before the
  entry existed has none. Do instead: `make watchdog`, run in the background.
- **`one_wake_up`: two wake-ups for one line wake the session twice.** A second lane-wait, or one beside the watchdog that steps
  the same wait, adds no wake source and doubles each wake. `LANE_WAIT_OK="<why>"` in the command passes it, but no source names
  a case for it, so a session never uses it: where the running one is wrong, it stops that wait and starts one. Do instead:
  leave the running one.
- **`pause_holds_wake`: the pool's pause stops handouts, not the duty to stay woken.** The pause is for a run the GM stopped,
  but a session under it may still work his asks and owe the lane. A session the GM stopped with nothing owed and the lane quiet
  is not held; one he stopped with work standing passes by `LANE_WAIT_OK` naming his stop, recorded. A soft cap's pause is the
  one set-down the Stop can read: the session is told to wind down, so the Stop ends its turns quietly, asking no watchdog and
  no `LANE_WAIT_OK`, and a due owed item is named once, at a Stop or a prompt, until it lifts (the GM, 2026-12-20: "Do
  any of our stop hooks need to be updated to not fire on every stop when the soft cap is active?"). The pause's own mechanics,
  the soft cap's lift among them, are `POOL_TREES_KEPT_BUSY`'s. The watchdog reads no pause: it
  checks and wakes under one, for the same reason.
- **`deliberate_stop`: a hold someone placed is not a stall.** A `make lane-hold` is recorded with its reason and time, and it
  stops every runner, so the lane's work standing still under it is the hold working. The GM, 2026-12-17: "the stop hook itself
  does not have a way to detect the difference between something that has been deliberately stopped for a reason and is
  currently stopped correctly, versus something that is not functioning". So under a hold, `lane_wait_running` holds no Stop,
  the watchdog finds no stall but `promotion_idle`'s, and the wait writes its heartbeat owing nothing. Do instead: the
  coordinator's passing Stop prints the hold's one line, once a day where the GM placed it or switched validation off, since he
  knows of it and at every Stop it says nothing new, and `LANE_HOLD_RELEASED`'s reminder says a forgotten hold once. What
  the hold did not stop still holds: `owed_dispatch_stop`, since a hold stops landings, not a tier review, and `unwoken_stop`,
  since the owed list's dates are the session's own. A pool pause is no such stop of the lane (`pause_holds_wake`).
- **`restart_on_update`: an update reaches a running session only by a restart, and a restart ends its wake sources.** The command
  ends whoever runs it from inside, so the lane's runner makes it, looking every 60 s (GUESS); with no runner alive none is made.
  It restarts only the session whose last Stop the handover note names. A restart keeps the conversation, the flags and background
  shells, and ends the watchdog and an attached terminal; an agent, a workflow or a monitor was never tried, so any of them in
  flight, a question waiting on the GM, a queued message, a live `claude attach` client of the session, or a state or
  transcript that does not read holds it. The lane's
  own `make` runs are the runner's and do not. The try is recorded before it is made, so a failed one is never repeated: a line
  that wakes no one says it and the command to run by hand. No turn starts by itself after a restart, so the start hook starts
  one, once, with both versions, the shells that go on and the line owed to the GM. The session comes back where it was first
  opened, no coordinator's tree, so the watchdog's start knows it by its id in the restart's record, and the end of that first
  turn starts the watchdog again with no act of the session's. Do instead: to
  restart at another time, run `claude respawn <id>` from outside the session. Its limit: a terminal is seen only as a
  `claude attach` process, so a session the GM keeps attached is not restarted till he detaches.

**The escape** is for a wake the hook cannot see. Over `lane_wait_running`'s stall (its heartbeat) it passes any reason while a
wait or the watchdog runs, since that wakes the session each ceiling; with neither it passes only the GM's stop or the soft
cap's set-down, since a runner that has written nothing for the heartbeat's length will not write the line a claim that it will
wake the session counts on.
