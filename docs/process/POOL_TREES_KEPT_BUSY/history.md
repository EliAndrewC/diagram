## Filings during a run: held, or joined (2026-12-03, 468 T146; 2026-12-10 to 12-13, 477 T344, T360, T436, T464)

- **Weighed**: filings held only under a pause, which stops handouts, against held as filed while handouts run (468 T146).
- **Rejected**: the pause alone: 4 of 11 Stop blocks on 2026-12-03 afternoon were filings (468 T146).
- **Taken**: `make pool-hold FILINGS=on`, in `pause_silences`.
- **Weighed**: every filing held under a run list, against the session's tooling or bug filing joining its end (477 T464).
- **Rejected**: all held: 15 session filings sat unworked overnight on 2026-12-13, against the GM's rule that filed fixes are
  worked at once (477 T464).
- **Weighed**: priority by hand re-sets, against `make prioritize` (477 T436, the GM's words of 2026-12-12 on its line).
- **Rejected**: by hand: 477 T416's prerequisites sat 27th and 28th ~2 h over six re-sets (477 T436).
- **Weighed**: one follow depth and cap, against each kind's (477 T360; the GM's per-kind defaults on 477 T344's line).
- **Weighed**: past the cap the run stopping (477 T344's line), against the follow-up held and the run going on.
- **Taken**: these in `run_list`, the run going on (477 T344's plan review, the head of `pool_hold/run.rs`).
- **Reopens**: a held filing briefed by hand, or a run list overrun by follow-ups.

## A resumed builder's end: summed up at the next wake, or in the log alone (2026-12-24, in no task; the commit that adds this entry)

- **Weighed**: every resumed end written `info`, against one that left a handoff kept out of the wake's summary too.
- **Rejected**: every one `info`: 491 T68, 491 T70 and 498 T23 were told the session as "it wrote no report" on 2026-12-24, each with
  its handoff written and its next builder at work.
- **Taken**: in the log alone where a handoff was left, a wake where neither that nor a report was, in `runner_dispatches`: 1 of the 57
  resumed ends since 2026-12-22T19:24Z.
- **Reopens**: work lost at a resume whose end said nothing.

## The runner's builders: tried once, or retried, resumed and ended (2026-12-13 to 12-15, 477 T453, T509, T522, T546, T556)

- **Weighed**: a refused brief retried only when a tree frees, against on each sweep and once its cause clears (477 T453).
- **Rejected**: on a freed tree: a refusal at 04:39Z on 2026-12-13 left five trees idle, 26 tasks listed (477 T453).
- **Taken**: `LANE_RUN_RETRY_S` 60 s, a GUESS of twelve polls.
- **Weighed**: a builder outliving its report left, against ended by the runner and said (477 T509).
- **Rejected**: left: session 59455a97 lived 4 h 46 min past its report on 2026-12-13, its tree held (477 T509).
- **Weighed**: a builder stopped with work uncommitted left to the session, against briefed again in its tree (477 T522).
- **Rejected**: left: 486 T09 and T16 each needed a hand brief on 2026-12-14 (477 T522).
- **Taken**: `RESUMES` 2, a GUESS: each of those needed one more builder.
- **Weighed**: any launch, against none into a tree a live builder works (477 T556).
- **Rejected**: any: repair r530 ran as two processes on one tree on 2026-12-15 (477 T556).
- **Weighed**: every lane line waking the session, against only a line asking it something (477 T546).
- **Rejected**: every line: ~15% of the coordinator's turns on 2026-12-14 and 15 were wakes with nothing to do (477 T546).
- **Taken**: each in `runner_dispatches`, the list's end said twice in `run_list`.
- **Reopens**: a listed task unbriefed with a tree free past the back-off, or a builder launched or woken twice.

## A third stop of a run-list task: a count, the session, or a reviewer (2026-12-18, 489 T98)

- **Weighed**: the runner's restarts of one task ended by the count of two, against a reviewer deciding each from the third on.
- **Rejected**: the count: 494 T35 was stopped by it on 2026-12-18 with its work built and a short list left.
- **Weighed**: the session deciding each further restart, or an arbiter between it and the reviewer.
- **Rejected**: the session each time: a wake and a read of every attempt for a restart the evidence settles; it keeps the override.
- **Rejected**: an arbiter: the session's override, its reason recorded, already settles a disagreement.
- **Taken**: the `restart-review` agent, no fixed maximum, in `runner_dispatches`; a failed review wakes, never restarts.
- **Reopens**: `make restart-reviews` showing overrides common, or a task restarted again and again on CONTINUE with nothing landed.

## An owed lane repair off the run list: confined, or the lane's own (2026-12-13, 477 T493)

- **Weighed**: the list confining picks to its tasks and their repairs, against an owed repair offered first whatever it.
- **Rejected**: confined: fix-up r499 (lane-447) was passed over as off the list from 14:56Z on 2026-12-13, refused at
  15:35:15Z with 3 of 3 trees held by run-list picks, `origin/main` still 4 h (477 T493, its test's comment).
- **Taken**: the repair offered first, in `run_list`.
- **Reopens**: a run list whose picks wait behind repairs offered ahead of them.

## A handout past the memory line or the yield: a measurement, an arbiter fix (2026-12-02 to 12-08, 470 T47, T146; 477 T230, T236)

- **Weighed**: a measurement refused at the line as any handout, against a warm tree on a share past it (470 T47).
- **Rejected**: as any: on 2026-12-02 470 T45's brief, a log-reading measurement, was refused at 3.32 GiB under a line of 3.31.
- **Weighed**: the Stop held over a measurement pick past the line, against refused where no warm tree is free (470 T146).
- **Rejected**: held: the tool refuses it a cold tree, so the Stop forced the turn 470 T140 removes (lane-219's f273).
- **Weighed**: an arbiter tooling fix yielding to owed repairs, against yielding to none while its trigger is open (477 T230),
  the trigger found in any feature's `arbiter.jsonl` (477 T236).
- **Rejected**: yielding: on 2026-12-08 ~20:45Z 477 T229's brief was refused for the repairs its fix answers, and the session
  mooted all twelve to break the deadlock (477 T230).
- **Taken**: each in `no_handout_passes`.
- **Reopens**: a measurement or an arbiter fix whose handout kept an owed repair from a tree.

## One guard-table row, or a rule a behavior (2026-12-15, 485 T65)

- **Weighed**: the one row 481 T09 moved here from the guard table, against a named rule for each behavior of the code and
  its tests.
- **Rejected**: the row (commit 1d19f92a0a): it named `L7R_BUILDERS` 3 where the count stood at 4 (that commit's
  `builder_queue.rs`, line 99), `POOL_IDLE_OK` clearing a held Stop, which 470 T133 reversed, and none of the pause, the
  handout's refusal, the running brief or the run list.
- **Taken**: the card's rules, the other idents' named on its Owners line; the memory line, which no ident records, stated in
  why.md, its owner filed as 485 T101; the self-assessment the guard's log.
- **Reopens**: a `POOL_IDLE_OK` line, passed or held over a pick (`POOL_IDLE_OK-undecided`), in the span of more than 10% of
  the last 50 landed tasks, a bound from above, each such firing in the span taken as a task of its own; the share and the
  window a GUESS.
- **Measurements**:
  - `measurements/results/2026-12-15T19-41-25Z/` - the guard's firings since 2026-11-28 (`make guard-log GUARD=pool-idle`):
    5,668 over 454 landed tasks, 771 Stops held over a free tree, 6 `POOL_IDLE_OK` held over a pick, all on 2026-12-05,
    none passed since 2026-12-06T00:50Z; in the span of the last 50 landed tasks (from 2026-12-13T07:49Z) 26 held over a free
    tree and no `POOL_IDLE_OK`, none of the 50, under the Reopens; 17 `SCHED_OK` lines (`BUILDER_SCHEDULING_POLICY`'s).

## The Stop's per-turn demand: kept, or retired to the runner and the watchdog (2026-12-16, 477 T633)

- **Weighed**: the pool-idle Stop held over a free tree's pick at every turn's end, against no held Stop, the run list's
  picks left to the lane's runner and every other pick to the watchdog's wake; 477 request.md asks whether the per-turn
  scheduler demand still briefs anything.
- **Rejected**: kept. From 2026-12-10 to 2026-12-17T02:13Z it fired 1,403 times, 66 Stops held over a free tree and 44
  `SCHED_OK` passes, no `POOL_IDLE_OK`. Of the 45 held after `run-dispatch` = `runner` (2026-12-13T03:48Z), 32 were answered
  by a pass or a wait restating what the runner or the handout already knew; 3 briefed lane repairs before the runner briefed
  repairs (its first at 2026-12-13T17:21Z); 2 named run-list picks the runner takes; 2 raced the runner's own brief, one
  putting a second builder in its tree; 4 followed a refusal that had already woken the session; 2 were followed by nothing.
  Since 17:21Z no held Stop led to a brief no other mechanism made.
- **Taken**: `idle_pick` (the rule renamed from the Stop's) and `wake_elsewhere`, the watchdog's pick wake.
- **Reopens**: a free tree's pick left unbriefed past the watchdog's wake, or the pool trees idle above 15% of the
  tree-minutes over the last 50 landed tasks.
- **Measurements**:
  - `measurements/results/2026-12-17T02-45-00Z/` - the pool-idle firings 2026-12-10 to 2026-12-17T02:13Z (`counts.tsv`), each
    held Stop and what followed it (`blocks.tsv`), the commands (`commands.txt`): the counts above; since
    2026-12-13T17:21Z no held Stop led to a brief no other mechanism made.

## A main that does not merge: no handout, or no part of one (2026-12-19, 494 T83)

- **Weighed**: a handout at `develop` taking main into `staging` and merging `origin/main` onto `develop`'s tip, each failure
  recorded as a refusal of every pick for that pair of tips, against a tree that stands at `develop`'s tip.
- **Rejected**: the merge and its recorded refusal: on 2026-12-19 fix-up r642 (05d0a46f8a) on main did not merge, and no new
  tree was handed out from 13:19Z until `develop` took repair r643 (494 T83's line).
- **Taken**: the tree at `develop`'s tip; what main holds that `develop` lacks is the correctness tier's to take into `staging`,
  and a wait is met by `develop` alone, the base the tree stands at.
- **Reopens**: a builder's work redone because its tree lacked a commit only main held.

## A report on file: the builder's end, or a draft of one (2026-12-19, 497 T22)

- **Weighed**: a report's write as the builder's last step, its grace longer, against a report read for what it says and the pool's
  log for a hand-in.
- **Rejected**: the write alone: six of its 22 reaps to 2026-12-19 ended a builder still at work on a draft, 497 T07's twice in the
  middle of its checks. A longer grace: a check waits for a build slot as long as the machine is busy, so a draft's builder is
  ended later and not spared.
- **Weighed**: a live `make` of the builder's holding its end with no bound, against up to a bound.
- **Rejected**: no bound: a hung check would hold its tree for good.
- **Taken**: finished as `LANE_AGENT_ENDED_BY_RUNNER` says, and `CHECKING_S` 5,400 s, a GUESS.
- **Reopens**: a builder ended with its report a draft and its check inside the bound, or a finished one left past the grace.

## The session's walk at the builder count: quiet, or naming what passes it (2026-12-21, 495 T15)

- **Weighed**: the session's walk quiet at the builder count, against naming the owed lane repair or open tooling fix's task
  `make builder-tree` serves past it; a Stop held over that pick, against the watchdog's wake alone.
- **Rejected**: quiet: `make builder-next` named the repair and the tree was served, while no wake reached an idle session (shown
  by 495 T15's test on the old code; no such wait was looked for in the logs).
- **Rejected**: a held Stop: 477 T633 retired it for every pick, and the watchdog's wake asks the same walk.
- **Taken**: `no_handout_passes`, the walk's `past_count` in `builder_queue/idle.rs`.
- **Reopens**: a watchdog wake at the count naming a pick `make builder-tree` then refuses, in the span of any of the last 50
  landed tasks, a bound from above; the window a GUESS.

## A tree whose hand-dispatched builder ended: a builder's place, or none (2026-12-21, 501 T09)

- **Weighed**: a tree counted until the session frees it, against passed over once its builder's stop is recorded; its work moved
  to a kept ref and the tree freed.
- **Rejected**: counted: b7 stood held for 501 T01 from 12:24Z to 14:04Z on 2026-12-21, its work finished, one builder fewer run.
- **Rejected**: a kept ref: a second way back for the work, and 501 T01's parked commits had already ended on no branch.
- **Taken**: `idle_pick`, the end written by the builder-stop guard (`handout/idle/hand.rs`), as 477 T698 reads the runner's.
- **Reopens**: a builder at work read as ended (one more builder at work than the count), or a hold of an ended builder counted.

## A prioritized task left out of the offers: said, and a blocking one not held by a guess (2026-12-21, 501 T62)

- **Weighed**: a task no queue line names held back wherever a path read from its line's words overlaps a held tree, against a
  `[blocking]` or `[detection]` one offered all the same, as a lane repair is.
- **Rejected**: held whatever its class: 501 T49, `[blocking]`, a one-line fix, stood unoffered from 491 T24's take at 22:22Z on
  2026-12-21 while 501 T44, T45, T46 and T51 were built; both lines cite a test of a crate T49 does not edit.
- **Weighed**: a line's bare Rust names read as no path, against read as before.
- **Rejected**: read as no path: 470 T27's regressions came from lines naming their crate only so.
- **Weighed**: the reasons printed only where no pick stands, against each task of the priority left out named beside the pick.
- **Weighed**: a prioritized task of a feature the policy does not put forward dropped, against offered as a run list's is: 498 T06,
  place 1, stood unoffered on 2026-12-22 for its feature's missing policy line.
- **Taken**: `ready_entry` and `next_named` (501 T62).
- **Reopens**: a hand-in conflict between a blocking task so offered and the tree it overlapped, or a prioritized task found left
  out with no reason said.

## A builder that stopped short, its tree held: the session's to brief again, or the tooling's (2026-12-22, 501 T68)

- **Weighed**: the brief again left to the session, against `make builder-next` and the runner naming it before any new pick.
- **Rejected**: the session: 491 T35, T36, T44 and T58 stopped at their context cap from 03:18Z to 03:52Z on 2026-12-22 and stood
  with no builder until 03:58Z; lane-648's fix-up r692 stood 17 minutes with main waiting on it.
- **Weighed**: a headless builder's end read from its process alone, against recorded at its session's own Stop as a subagent's is.
- **Rejected**: the process alone: a builder just briefed has none yet, so every tree would wait out the grace. It is kept for a
  builder that died without a stop, five minutes on (`GRACE_S`, a GUESS).
- **Taken**: `next_named` and `runner_dispatches`, the restarts bounded as the run list's are (`RESUMES`, one limit for both).
- **Reopens**: a second builder started in a tree one still works in, or a stopped builder's tree empty past ten minutes with the
  runner or the session taking picks.

## The builders started beside validation, or beside promotion (2026-12-23, 511 T23)

- **Weighed**: the dispatch on validation's runner, against on promotion's; a run list needed for any start, against the ranking worked with
  none.
- **Rejected**: validation's: held from 2026-12-22 19:24Z on, it started no builder, and private scripts did. The GM: "surely, the automated
  scheduler should do its starting as part of promotion, not validation, right?" (RN-247). Between promotion's polls: checks of up to two
  hours hold its loop, so the threads run beside it. The list needed: someone must keep it filled, and it holds what is filed meanwhile.
- **Taken**: `runner_dispatches` at the `staged` base on promotion's runner, which then neither idles out nor stays dead.
- **Reopens**: promotion slowed or killed by the dispatch beside it, or a free tree empty past ten minutes with work ranked and memory free.

## A red promotion's repair with no memory for its builder (2026-12-23, 519 T20)

- **Weighed**: the repair started whatever the memory, against waiting as the runner's own, or handed to the session.
- **Rejected**: started: every other builder's start asks the memory, and a stalled container slows all of them. The session: it would be
  woken for a start that only time clears, and could brief a second builder beside the runner's.
- **Taken**: `runner_dispatches`: it waits, marked the runner's, and is briefed before any new pick.
- **Reopens**: a repair that waits past an hour while the pool's builders fill the memory.

## A builder's wait, read from staging (2026-12-23, 501 T81)

- **Weighed**: the whole queue read at `staging`, as the task lines are, against the coordinator's file with `staging`'s waits joined.
- **Rejected**: the whole queue at `staging`: an entry the session has just written and not yet filed would not be read.
- **Taken**: `queue_file`: a builder whose task must wait on another writes the wait onto `staging` and frees its tree.
  501 T25 had held b6 for a wait on T01, nothing in it to do, on 2026-12-22.
- **Reopens**: a task handed out while `staging` holds its wait, or one held by a wait the session took off its line.

## The research places filled by the runner (2026-12-24, the GM's ask of 3:46 PM ET, in no task; the commit that adds this entry)

- **Weighed**: a research task briefed as a builder's, in a light tree, against `make page-session` started by the runner; and the session
  choosing its own work from a general brief, against the runner naming it.
- **Rejected**: the builder's way: a queue has no hand-in, its tree being filed as it ends. The choice left to the session: two started
  together chose the same task, and the claim is only as good as the session's reading of it.
- **Weighed**: the documents' builders left to a loop of the session's, since the runner's launch did not cap their scripts' memory, against
  the cap put into the launch.
- **Rejected**: the loop: it lived in the session's own folder, and its list was made by hand until it ran out with seven that could start.
- **Taken**: `runner_dispatches`, one start a sweep; a refused start is made again ten minutes on (GUESS).
- **Reopens**: a place empty past ten minutes with the runner alive, or a task worked by two sessions at once.
