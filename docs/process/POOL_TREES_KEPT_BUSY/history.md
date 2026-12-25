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

## What left a free tree empty beside work to brief (2026-12-13 to 12-21, 477 T477; 489 T73; 499 T17, T39, T73; 501 T16)

- **Weighed**: a refused task left off the next run list dropped, or named once, against carried onto its end (477 T477).
- **Rejected**: dropped: 477 T450, refused for memory at 07:42:51Z on 2026-12-13, was in neither later list, with nothing said.
- **Weighed**: the session told only that a run list has landed whole, against told as it runs dry (489 T73).
- **Rejected**: landed alone: 2,700 of 3,727 free tree-minutes to 2026-12-18T15:05Z stood with every listed task started or done.
- **Weighed**: a task whose builder stopped as too early offered again at once, against passed over until its reason can have changed.
- **Rejected**: at once: 499 T63 was briefed three times in 7 minutes on 2026-12-21 (499 T73).
- **Weighed**: a task over a brief's size kept as the pick, against set aside as a queue entry was already (499 T17).
- **Rejected**: kept: 494 T98 was refused 10 times and 494 T99, below it, 9 times from 15:36Z to 15:49Z on 2026-12-20, a tree free.
- **Weighed**: the runner ended by a batch's error, against the batch parked and the runner living on (499 T39, the GM's words of
  2026-12-20 in 499's `request.md`).
- **Rejected**: ended: lane-628's refusals ended it until its supervisor gave up at 21:07:09Z on 2026-12-20, and no builder was briefed after.
- **Weighed**: a handout refused while the coordinator holds a commit `staging` lacks, against served from the tip (501 T16).
- **Rejected**: refused: one unfiled commit turned away 501 T03, T09 and T12 on 2026-12-21 with three trees free.
- **Taken**: `refused_task_carried`, `dry_list_said`, `too_early_held_off`, `oversized_set_aside`, `parked_batch_still_dispatches` and
  `unfiled_commits_hold_no_tree`.
- **Reopens**: a tree free past ten minutes with a task to brief and neither a builder started nor a line saying why.

## What the runner may start: the soft cap, one path a repair, a wait it can read (2026-12-18 to 12-20, 489 T60; 494 T60; 499 T10)

- **Weighed**: the pause at the weekly soft cap left to a session's command, against written by the runner (499 T10, the GM's words of
  2026-12-20 in 499's `request.md`).
- **Rejected**: the command: only a session that typed it paused, and the runner briefed the run list on past the cap.
- **Weighed**: a repair briefed by whichever path reaches it, against one path holding its lock (489 T60).
- **Rejected**: either: on 2026-12-18 the correctness tier and the run list both briefed r621 into b2, and the second, refused, freed the
  tree under the first's builder.
- **Weighed**: a wait clause no tool reads taken as no wait, against refused where it is written (494 T60).
- **Rejected**: taken as none: 490 T92's builder started with T91, which its line named, still open.
- **Taken**: `soft_cap_starts_nothing`, `repair_one_dispatcher` and `unread_wait_refused`.
- **Reopens**: a new task started past the cap on the login, two builders of one repair, or a task started before a wait its line names.

## The overlap's unit: a file, or the crate (2026-12-02, 470 T27; 2026-12-18, RN-209)

- **Weighed**: two tasks held apart only by a file both name, against by a crate both name.
- **Rejected**: the file: on 2026-12-01 and 02 eight tasks edited one crate's `tree` files side by side, and 5 of that night's 8 regressions
  came from that crate: a file's size, a format, a lint, a regex limit, a compile break (470 T27).
- **Taken**: `overlap_by_crate`. RN-209 records the GM's words that it is too broad and hands its unit to the process reviewer; 489 T59, a
  narrower overlap for a task that edits comment lines alone, is open.
- **Reopens**: the process reviewer's ruling on RN-209.

## Eleven behaviors no rule named: this decision's, or others' (2026-12-25, 528 T51)

- **Weighed**: `BUILDER_BRIEF_FROM_TOOLING`, `MEASURED_MAX_BUILDERS`, `BUILDER_SCHEDULING_POLICY`, `BUILDER_TREES_FROM_POOL`,
  `BUILDER_ACCOUNT_BY_KNOB`, an ident for the runner's dispatch, or this one.
- **Taken**: this one: each says when a free tree is filled and by what task, or when it is not, weighed with `run_list`, `ready_entry` and
  `runner_dispatches`. The date a hold lifts at was weighed under `decision_clears` already and stays there.
- **Rejected**: `BUILDER_BRIEF_FROM_TOOLING`: its `sized_first` refuses a brief and says nothing of the next pick. `MEASURED_MAX_BUILDERS`: how
  many, never which. `BUILDER_SCHEDULING_POLICY`: the order of what is offered, never whether. `BUILDER_TREES_FROM_POOL`: where a tree
  comes from. `BUILDER_ACCOUNT_BY_KNOB`: who pays, and only its exception to the soft cap.
- **Rejected**: an ident for the runner's dispatch: `runner_dispatches` and the run list's rules would have to be weighed in both.
- **Reopens**: this decision split under `IDENT_SPLIT_WHEN_OVERGROWN`.

## A wait on the GM, the lane or the session kept outside git (2026-12-25, 498 T08)

- **Weighed**: such a wait a word of the queue's line, or `ON HOLD` in a spec's Status, against a hold with conditions in `pool-hold.json`:
  each was a commit to set and another to lift (498 T01's count).
- **Taken**: the hold, `make pool-hold ON=`, ended by the ranking once every condition is met; a feature held whole by its number
  (`decision_clears`). A wait on a task stays in the line, being what the task is (`queue_file`).
- **Weighed**: a condition that names nothing later holding for good, against holding nothing.
- **Taken**: nothing, as a queue line's word did; one that names nothing when set is refused.
- **Reopens**: a task handed out while what its hold names was still open.
