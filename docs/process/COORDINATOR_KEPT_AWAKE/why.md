A coordinating session that ends its turn is woken only by something it left running or by the GM's next message. Whatever it owes
then waits on the GM noticing, for as long as the GM is away. So an end of turn with work owed leaves a wake source behind, and each
rule here is either one or a check that one runs. No one layer sees every case.

- **`coordinator_alone`: the duty is the coordinator's.** A subagent's Stop passes: the boundary is the Stop rule's first scope, the main
  session's stop, and no source gives its reason. A session the lane's runner started (its environment marker) passes because the lane's
  lines and the duty to stay awake are owed to another session. The watchdog's start skips the same sessions and any tree but the
  coordinator's; beyond the runner's, its reason is unexplained. A builder another session's shell started is told by
  `CLAUDE_CODE_CHILD_SESSION` in its own `claude` process: in a hook's environment every session has it, the coordinator's too.
- **`lane_wait_running`: the lane's own lines are the wake the session can count on.** The runner lands, ejects and asks for repairs without
  the session, and owes it a line for each; the wait turns those lines into one wake and has no ceiling of its own; reds appended to a
  fix-up are held 30 s (`LANE_APPEND_SETTLE_S`, GUESS: such pairs came 7 to 23 s apart) so a second joins the first. It wakes on a line that
  asks an act of the session - a repair, an arbiter owed, a runner stopped on an error (an idle stop is quiet), a runner dead over an open
  batch past a 30 s grace (GUESS, above a start's 5 s and a short rebuild) or a hand-in no runner serves (one a `make lane-stop` left
  unserved is not said), a supervisor that gave up restarting the runner, a hold gone stale (`LANE_HOLD_STALE_S`, 30 minutes, a GUESS: above
  the slowest gate attempt, 28.5 minutes; the Stop held over one is `LANE_HOLD_RELEASED`'s rule), an owed item come due since it started, a
  pick newly offered since it started (one ranked below a standing pick too) with no builder in flight for 10 minutes (GUESS, above a
  builder's report-writing after its hand-in), a handout refusal cleared with the pool idle (at once), the lane drained. Under a hold no
  runner is no death, the grace running from its release. A batch whose gate hangs writes nothing, so the wait writes the stall's line
  itself once a live runner's open batch has written no line for 45 minutes (GUESS: 1.6 times that slowest attempt) and nothing alive works
  it - no running check, no held repair; a stall whose fix-up builder's transcript stands silent past the bound names that builder, its tree
  and pid; a batch awaiting its fix-up builder is neither dead nor stalled, and is said once at 3 hours (GUESS). The heartbeat: the Stop
  holds, and the wait writes a line each ceiling, while the lane's work has waited an hour (GUESS) to reach `develop` - `staging` ahead of
  it, a batch open, a hand-in it lacks. `origin/main` unmoved behind `develop` holds nothing, since it blocks no further work. It counts
  from the later of the correctness tier's last move of `develop` and the arrival of the oldest work waiting, so a lane idle because nothing
  was handed in is no stall, and a batch still forming, or a lane whose runner wrote a batch's line within the stall's 45 minutes, wakes no
  one. A running wait is a lane-wait or watchdog of this session's tree (by `-C` or working directory; one of another tree neither passes
  the Stop nor is refused, unexplained) in `/proc`, or this session's background launch with no notice yet whose output was written within a
  minute (GUESS; a wait had its notice 7 s after its line, history.md); a launch silent longer is a dead wait. Its limit: with no batch
  open, no hand-in waiting and no stall it says nothing, which is `unwoken_stop`'s case. Do instead: start the watchdog with
  `run_in_background: true`.
- **`woken_only_to_act`: a wake costs a turn of the session's whole context.** News, such as a batch landed,
  asks for no such turn, nor does a repair that a builder takes, whose own silence `unheld_repair_said` and
  `unbuilt_fixup_said` watch. An unknown kind wakes, since most ask an act; so does a report's
  item with no `NOTE:`, costing a wake, never an ask.
- **`runner_takes_step`: no judgment, no turn.** Only a step's own words are run.
- **`quiet_job`: the harness wakes a session at every background end, whatever it was.** Sessions seldom chose it, so a hook
  does.
- **`decline_said`: a runner that declines looks the same as one forming a batch.** 15 minutes is about the longest honest wait, on a
  promotion check (15.4 at the day's slowest); a batch that can form does so in 1.5 to 2.4. The reason goes to
  the lane's log and `make lane`. Do instead: mend the state the line names.
- **`unbuilt_fixup_said`: the runner waits on the fix-up's commit and would write nothing for hours.** Eleven fix-ups that came took 8 to 50
  minutes from their brief, so 45 is past all but the slowest. A builder at work has a quiet line, lest a second join it. One whose turn ended on its Stop hook's wait may hand in nothing, so it does not count. Do instead: the line's command.
- **`unheld_repair_said`: a repair nobody works says nothing itself.** The clock starts at the last sign of a builder, so one left again is
  said again; once a stall, since one set aside on purpose would wake the session for good. The 15 minutes leave the runner time to brief it
  again itself, 5 minutes (GUESS) after the last brief. While a hold
  stops promotion (`deliberate_stop`) it wakes nobody. Do instead: `make builder-next`.
- **`unwoken_stop`: an owed item waiting on an event is never due, yet the session must act when the event comes.** Any agent or background
  task of the session's own counts as a wake source for this rule alone, since its case is the session's own wake, which any notice gives;
  the lane rule keeps the wait or the watchdog, the lane's lines coming through nothing else. A scheduled wakeup is not read; `LANE_WAIT_OK`
  is for such a wake, and for the GM's own message promised. Do instead: start the watchdog.
- **`owed_dispatch_stop`: an owed review is the batch's critical path.** Its gate runs beside the review, so a turn that ends over it
  without the dispatch holds main. So the Stop is held until this session's transcript (read back to the owed line's time) or the event
  logs, any session's or agent's, hold a dispatch of the bundle. `LANE_WAIT_OK` passes it only for a stop the GM asked for or the soft cap's
  set-down, when the batch is meant to wait. Do instead: dispatch the review the block names. Its limit: a dispatch is read by its bundle's
  path, so one made under another name is not seen.
- **`wait_for_conditions`: a promise read later fails where its condition already held when it was made.** The owed list's conditions are
  words no code checks. A waiter checks at its start, then every 15 s (GUESS), one of the
  conditions that `make help` lists for `wait-for`. `make owe WHEN=` waits on nothing: the watchdog reads its
  list, and a wait's end was a second wake. At its ceiling, 90 minutes (GUESS, the no-poll guard's), a waiter
  gives up and says so, to be armed again or dropped. A landing owes the lane nothing, so a step waiting on one
  and written only in a reply wakes no one: the Stop holds a final message that puts the session's own step off until a named task lands
  (`once it lands, I'll ...`, `I'm waiting on <feature> T<n>`) while that task is off `origin/main` and neither an open owed item nor a
  running `make wait-for` reads its landing. Do instead: run the `make owe` the block names. `make owe` refuses a landing said in words
  (`<feature> T<n> landed`), naming the condition. `LANDING_OK: <reason>` on a line of the final message, recorded, is
  for a task named in passing whose landing the session acts on in nothing. An ejected hand-in has not landed, though main's ancestry holds
  it. Its limits: a wait said another way, or of a task named with no feature, is not read. A filing (`make task-add`, `file-staged`,
  `tick`) waits on nothing: it goes onto `staging` beside a running check, gate or landing. `make owe` refuses one its `WHAT=` or `NOTE=`
  names, printing the command to run now, but for a tick whose `WHEN=` is a condition, the one filing with an event to wait on. The Stop is
  held while the coordinator's tree holds a commit whose change `staging` lacks, or an edit of a file the coordinator keeps, and no filing
  runs. It passes a commit a filing has already held back for what its directory owes, and what a running `spec-cycle`, `spec-amend`,
  `tier-cycle` or `verdict-apply` agent writes, its own to file: its feature's directory and the records, a verdict-apply's decision
  directories; the coordinator's work beside it is held. The
  escapes, `make stop-pass RULE=unfiled` for this hold, each recorded, are for a filing that truly waits, as on the GM's words. Its limit: a
  filing put off in words alone is only owed.
- **`under_way_said_held`: a session does nothing between its turns.** Whoever reads otherwise waits for work no one is doing. Any agent or
  task at work passes it, since the words name none to match. Its limits: only `I'm <doing> ... now` and `I'll report ... once ...` are
  read, never another's work or a report that waits on the GM's own act, and a stop whose payload lists no tasks is not judged.
- **`watchdog_idle_wake`: a session stopped past every Stop rule is seen by nothing until the GM.** The watchdog asks, every 60 s (GUESS),
  what the Stop rules hold a stop over - an owed item come due, a free tree with work offered (`POOL_TREES_KEPT_BUSY`'s pick; where the
  lane's runner hands the work out, only once the runner has not filled the tree in 10 minutes, a GUESS, and has no brief under way, the
  wake naming what refused it; a light tree only where fewer than their count work and none was taken for an hour, a GUESS), a dispatch the
  lane owes, open owed items with nothing running - and a builder tree held 10 minutes (GUESS, past the seconds from a brief to its
  builder's launch) with no live builder, which no Stop rule asks. It wakes on a
  finding only once the session has written nothing for 60 s (GUESS, within the 30 s to two minutes the GM ruled),
  since a session at work has begun what it would be woken for; the lane's owed lines wake it at once,
  since a held line could be lost to a busy session's next prompt. A held tree whose builder ended with its report written
  and nothing left is freed by the watch itself; only what no automation can do wakes the session. Its lock allows one. Each
  wake is judged correct where within 10 minutes (GUESS) the session closed an owed item, briefed a builder, filed a task or made the
  dispatch named; `make watchdog-report` prints the share. No token passes it: a session woken wrongly does nothing. A start that fails says
  nothing, so a loop outside every session asks too: `STALLED_SESSION_MARKED.lane_watchdog_watched`. Do instead: end the turn, which starts
  the session's own.
  - The status line is judged as the other findings ask whether things run, not whether they match the settings and the GM's
    priorities: more builders than the count, repairs apart, or a held tree empty, for 10 minutes; a stage shown at work for
    10 (GUESS) with no process, or switched off; a priority of the GM's, on
    `staging`, an hour unmoved with no reason on record. The unmarked bounds are unmeasured. No hold
    silences them. Do instead: start none past the count, brief or free the tree, mend the stage, move
    the priority or tell the GM why it waits.
  - A listed name is kept true, as nothing can start a dead one; a GM's mark so lost wakes: his order lost its work.
  - A read of the watchdog's own that fails 3 times in a row (GUESS) is said, then hourly, since what it looks for goes unsaid. Do instead:
    run the read by hand, as the line gives it.
- **`progress_judged`: a check that waits hours on compiler places leaves its runner alive and its log moving.** So no test of
  liveness finds it. Only green first runs make the median: a red run and its search, several times as long, would pass a stuck check for an
  ordinary one. Three times leaves room for a slow but sound run, the 30 minutes for a median of a few. An hour is four of
  promotion's usual checks or more. Builds that count more places than others starve them. A
  hold silences its own tier's lines, never the compiler places'. Do instead: the command it gives. Its limit: with fewer than 3 (GUESS)
  green runs there is no median and no line.
- **`slow_climb_told`: the median of the last ten runs climbs with them.** Do instead: mend the step that grew. Its
  limits: a climb under half in a week, or under 5 (GUESS) green runs on a side, goes unsaid.
- **`compiled_twice_said`: a run's time does not tell waste from a large change.** Where one crate turns on a feature of a shared library,
  it and all built on it are compiled again, and the run looks like any long one. No source is edited inside a run, so a crate it
  builds twice is waste whatever changed. Do instead: give the library one feature set. Its limits: a build is counted at its end, and the
  library is known only where the run's output names it.
- **`slow_run_answered`: a large change is a cause always at hand, so it gets given without a look.** So the answer is held to the count.
  Do instead: read the six figures `make slow-run` prints. Every bound here is a guess that the marks move, either way.
- **`lane_stall_said`: a quiet wait holds the heartbeat back while the runners live.** The 20 minutes are meant to outlast an ordinary red's
  search and eject. A red someone deals with needs no one woken. Do instead: file the red's repair, or ask the arbiter.
- **`still_command_said`: a hung command keeps its agent waiting with nothing to say so.** Passed over are the `make` targets that wait by
  design, `WAITERS` in `watchdog/still.rs`. Why no other command is there is
  unexplained. The 20 minutes are meant to outlast a compile's wait for its turn, unmeasured. Do instead: run the kill the line gives, or
  leave a command meant to wait.
- **`stray_code_said`: old code at work breaks nothing the other findings read.** Every process lives, every branch moves. 12 hours is past
  any builder's task; 3 tools is what one refresh of the shared tools makes. The lane's tree counts while validation is off, since nothing
  then moves it, and only where its launching scripts are not `develop`'s. A tree a builder holds or a live session stands in is passed
  over, since its owner moves it. Do instead: bring the tree to `develop`, or end what runs from it; for a folder, find what builds there
  first.
- **`promotion_idle`: a tier with nothing in test is no slow run and no red, so nothing told of it.** The clock starts when both are true,
  or where a hold or a repair in work ends; a hold is the reason only where no runner lives and the tier has not run since it was placed. Such a hold, or a repair in work, is
  named once as held on purpose. The 3 minutes are past the ordinary: of 392 gaps between batches, 2026-12-21 to 24, the median was 28 s,
  the 95th percentile 130 s (commit `8482352321`). Do instead: act on what the line names, the lock's holder, the dead runner or the repair
  nobody works. Its limit: a red whose search has stopped with no line reads as in test, and is `lane_stall_said`'s.
- **`research_idle`: an empty research place showed nowhere, so the GM saw it first.** This line says where the runner's hand-out
  (`POOL_TREES_KEPT_BUSY.runner_dispatches`) fails. Do instead: the command it prints. Its limits: a wait in words it does not know reads as
  none, and an idle session counts as at work.
- **`watchdog_guarded`: everything down is seen through the watchdog, so its own absence needs another to see it.** The second waiter
  runs as the watchdog does, by the session's start and Stop hooks, its exit the wake. It asks one thing, the watchdog's lock, every 60 s
  (GUESS), so it shares none of the watchdog's faults. The stand-in that `STALLED_SESSION_MARKED` starts counts as none, since it wakes no
  session. The 3 minutes and the 10 are the coordinator's, unmeasured. After a wake the watchdog is off by design until the turn ends, so
  the 3 minutes count from the session's last write, and from 10 minutes past the wake at the latest (unmeasured), so a turn at work is not
  interrupted. A stop has a time, the GM's own till they
  end it; then the waiter speaks. The watchdog takes a new build itself, as nobody runs a
  command for a change not known to be its own, and in its own place, so its starter is still woken. Its limit: both go with the session, seen then by the stall watchdog alone. Do instead: `make watchdog`, run in the background.
- **`one_wake_up`: two wake-ups for one line wake the session twice.** A second lane-wait, or one beside the watchdog, adds no wake source.
  No source names a case for `LANE_WAIT_OK` here, so a session never uses it. Do instead: leave the running one, or where it is wrong stop
  it and start one.
- **`pause_holds_wake`: the pool's pause stops handouts, not the duty to stay woken.** The pause is for a run the GM stopped, but a session
  under it may still work his asks and owe the lane. A session the GM stopped with work standing passes by `LANE_WAIT_OK` naming his stop,
  recorded. A soft cap's pause is the one set-down the Stop can read: the session is told to wind down, so the Stop asks no watchdog and no
  `LANE_WAIT_OK`, and names a due owed item once, at a Stop or a prompt.
- **`deliberate_stop`: a hold someone placed is not a stall.** The work it stopped standing still is the hold working. So
  `lane_wait_running` holds no Stop, and the held tier's alarms are silent, promotion's heartbeat owing nothing. A hold names no tier and
  leaves promotion running, so a tier is held until it begins a run after it. Do instead: the coordinator's passing Stop prints the hold's
  one line, once a day where the GM placed it, and `LANE_HOLD_RELEASED` says a forgotten one once. Still held: `owed_dispatch_stop`, since a
  hold stops landings, not a tier review, and `unwoken_stop`, since the owed list's dates are the session's own. A pool pause is no such
  stop (`pause_holds_wake`).
- **`restart_on_update`: an update reaches a running session only by a restart, and a restart ends its wake sources.** The command ends
  whoever runs it from inside, so the lane's runner makes it, looking every 60 s (GUESS); with no runner alive none is made. It restarts
  only the session whose last Stop the handover note names. A restart keeps the conversation and background shells, and ends the watchdog
  and an attached terminal; an agent, a workflow or a monitor was never tried, so any of them in flight, a question waiting on the GM, a
  queued message, a live `claude attach` client of the session, or a state or transcript that does not read holds it. The try is recorded before it is made, so a failed one is never repeated: a line that wakes no one says
  it and the command to run by hand. No turn starts by itself after a restart, so the start hook starts one, once, with both versions, the
  shells that go on and the line owed to the GM. The end of that
  first turn starts the watchdog again. Do instead: to restart at
  another time, run `claude respawn <id>` from outside the session. Its limit: a terminal is seen only as a `claude attach` process, so a
  session the GM keeps attached is not restarted till he detaches.

**The escape** is for a wake the hook cannot see. Over `lane_wait_running`'s stall (its heartbeat) it passes any reason while a wait
or the watchdog runs, since that wakes the session each ceiling; with neither it passes only the GM's stop or the soft cap's
set-down, since a runner silent that long will not write the line that such a claim counts on.
