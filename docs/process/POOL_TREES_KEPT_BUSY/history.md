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
- **Rejected**: counted: b7 stood held for 501 T01 from 12:24Z to 14:04Z on 2026-12-21, its work finished, one builder fewer run (the pool's
  log, read in 501 T09's plan section; the task line's times are rounder).
- **Rejected**: a kept ref: a second way back for the work, and 501 T01's parked commits had already ended on no branch.
- **Taken**: `idle_pick`, the end written by the builder-stop guard (`handout/idle/hand.rs`), as 477 T698 reads the runner's.
- **Reopens**: a builder at work read as ended (one more builder at work than the count), or a hold of an ended builder counted.

## A prioritized task left out of the offers: said, and a blocking one not held by a guess (2026-12-21, 501 T62)

- **Weighed**: a task no queue line names held back wherever a path read from its line's words overlaps a held tree, against a
  `[blocking]` or `[detection]` one offered all the same, as a lane repair is.
- **Rejected**: held whatever its class: 501 T49, `[blocking]`, a one-line fix, stood unoffered from 491 T24's take at 22:22Z on
  2026-12-21 while 501 T44, T45, T46 and T51 were built; both lines cite a test of a crate T49 does not edit.
- **Weighed**: a line's bare Rust names read as no path, against read as before.
- **Rejected**: read as no path: 501 T62's plan section says 470 T27's regressions came from lines naming their crate only so. 470 T27's
  own line does not say it, and no reading of those lines is recorded.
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
  runner or the session taking picks, on more than 5 of the last 50 landed tasks (each figure a GUESS).

## The builders started beside validation, or beside promotion (2026-12-23, 511 T23)

- **Weighed**: the dispatch on validation's runner, against on promotion's; a run list needed for any start, against the ranking worked with
  none.
- **Rejected**: validation's: held from 2026-12-22 19:24Z on, it started no builder, and private scripts did. Ruled by
  the GM (RN-247, in 511's `request.md`). Between promotion's polls: checks of up to two
  hours hold its loop, so the threads run beside it. The list needed: someone must keep it filled, and it holds what is filed meanwhile.
- **Taken**: `runner_dispatches` at the `staged` base on promotion's runner, which then neither idles out nor stays dead.
- **Reopens**: promotion slowed or killed by the dispatch beside it, or a free tree empty past ten minutes with work ranked and memory free,
  on more than 5 of the last 50 landed tasks (each figure a GUESS).

## A red promotion's repair with no memory for its builder (2026-12-23, 519 T20)

- **Weighed**: the repair started whatever the memory, against waiting as the runner's own, or handed to the session.
- **Rejected**: started: every other builder's start asks the memory, and a stalled container slows all of them. The session: it would be
  woken for a start that only time clears, and could brief a second builder beside the runner's.
- **Taken**: `runner_dispatches`: it waits, marked the runner's, and is briefed before any new pick. A builder restarted for a joined
  ejection asks no memory, since it takes the place of the one just stopped (the head of
  `rust/gate/crates/lane_dispatch/src/dispatch/builder/tier.rs`).
- **Reopens**: a repair that waits past an hour while the pool's builders fill the memory, on more than 2 of the last 50 landed tasks
  (each figure a GUESS).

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
- **Reopens**: a place empty past ten minutes with the runner alive, on more than 5 of the last 50 landed tasks (each figure a GUESS), or
  a task worked by two sessions at once.

## What left a free tree empty beside work to brief (2026-12-13 to 12-21, 477 T477; 489 T73; 499 T17, T39, T73; 501 T16)

- **Weighed**: a refused task left off the next run list dropped, or named once, against carried onto its end (477 T477).
- **Rejected**: dropped: 477 T450, refused for memory at 07:42:51Z on 2026-12-13, was in neither later list, with nothing said.
- **Weighed**: the session told only that a run list has landed whole, against told as it runs dry (489 T73).
- **Rejected**: landed alone: 2,700 of 3,727 free tree-minutes to 2026-12-18T15:05Z stood with every listed task started or done.
- **Weighed**: a task whose builder stopped as too early offered again at once, against passed over until its reason can have changed.
- **Rejected**: at once: 499 T63 was briefed three times in 7 minutes on 2026-12-21 (499 T73).
- **Weighed**: a task over a brief's size kept as the pick, against set aside as a queue entry was already (499 T17).
- **Rejected**: kept: 494 T98 was refused 10 times and 494 T99, below it, 9 times from 15:36Z to 15:49Z on 2026-12-20, a tree free
  (the lane's log, counted in 499 T17's plan section).
- **Weighed**: the runner ended by a batch's error, against the batch parked and the runner living on (499 T39, the GM's words of
  2026-12-20 in 499's `request.md`).
- **Rejected**: ended: lane-628's refusals ended it until its supervisor gave up at 21:07:09Z on 2026-12-20, and no builder was briefed
  after.
- **Weighed**: a handout refused while the coordinator holds a commit `staging` lacks, against served from the tip (501 T16).
- **Rejected**: refused: one unfiled commit turned away 501 T03, T09 and T12 on 2026-12-21 with three trees free.
- **Taken**: `refused_task_carried`, `dry_list_said`, `too_early_held_off`, `oversized_set_aside`, `parked_batch_still_dispatches` and
  `unfiled_commits_hold_no_tree`.
- **Reopens**: a tree free past ten minutes with a task to brief and neither a builder started nor a line saying why, on more than 5 of
  the last 50 landed tasks (each figure a GUESS).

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
- **Weighed**: a held tree whose task no queue line names holding nothing, as 451 T313 chose, against checked by the paths its line names
  or its brief's crates (470 T27).
- **Rejected**: holding nothing: those eight tasks had no queue line, so each tree of theirs was said `not checked` (470 T27's line).
- **Taken**: `ready_entry`'s check of every held tree, and `overlap_by_crate`. RN-209 records the GM's words that it is too broad and hands
  its unit to the process reviewer; 489 T59, a narrower overlap for a task that edits comment lines alone, is open.
- **Reopens**: the process reviewer's ruling on RN-209.

## Eleven behaviors no rule named: this decision's, or others' (2026-12-25, 528 T51)

- **Weighed**: `BUILDER_BRIEF_FROM_TOOLING`, `MEASURED_MAX_BUILDERS`, `BUILDER_SCHEDULING_POLICY`, `BUILDER_TREES_FROM_POOL`,
  `BUILDER_ACCOUNT_BY_KNOB`, an ident for the runner's dispatch, or this one.
- **Taken**: this one: each says when a free tree is filled and by what task, or when it is not, weighed with `run_list`, `ready_entry` and
  `runner_dispatches`. The date a hold lifts at was weighed under `decision_clears` already and stays there.
- **Rejected**: `BUILDER_BRIEF_FROM_TOOLING`: its `sized_first` refuses a brief and says nothing of the next pick. `MEASURED_MAX_BUILDERS`:
  how many, never which. `BUILDER_SCHEDULING_POLICY`: the order of what is offered, never whether. `BUILDER_TREES_FROM_POOL`: where a tree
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

## A builder's start and the memory: a line at the handout, a room asked by the runner, or nothing (2026-12-16, 477 T631; 2026-12-23, 511 T23)

- **Weighed**: the handout's memory line kept, with its yield to an owed repair and its measurement's share, against retired and the compiles
  bounded by the build slots alone (477 T631).
- **Rejected**: kept: a held builder adds 0.10 GiB on the mean while any reading's next five minutes rose up to 6.02 GiB, and with the line
  refusing there were 105 memory refusals in 7 days and 7 memguard kills on 2026-12-16 (`docs/process/audits/builder-count-auto/part-2.md`).
- **Weighed**: the runner starting a builder whatever the memory, against asking for room first (511 T23).
- **Rejected**: whatever the memory: at 26% stalled, 8.5 GB in use, the machine did almost no work on 2026-12-22 and 23 (the same audit).
- **Taken**: no line in `no_handout_passes`, and the room in `runner_dispatches`: 2,560 MiB and 10%, GUESSES, settings since 519 T20.
- **Reopens**: starts refused for room with under 7 GB in use, or memguard acting after a start, on more than 5 of the last 50 landed tasks
  (each figure a GUESS).

## A held or stopped builder: a hold alone, a kill by hand, or a command (2026-12-19, 494 T49)

- **Weighed**: a task's builder stopped by `make pool-hold` and a kill by hand, against by one command the runner reads as the session's.
- **Rejected**: by hand: 496 T21, held at 01:43:01Z on 2026-12-19 and its builder killed, read as ended with no report and was briefed again
  at 01:47:13Z, twelve seconds before its tree was freed by hand, so a builder worked in a tree the registry read as free.
- **Taken**: `make run-stop`, a held task never resumed, and one lock for a task's release, resume, hold and stop, in `runner_dispatches`.
- **Reopens**: a stopped task briefed again, or a tree freed with a builder in it.

## The next pick named to every builder, or not to the runner's (2026-12-24, in no task; commit cbd12ca11a)

- **Weighed**: `make builder-done` naming the pick to every builder, against to none the runner started where the runner briefs.
- **Rejected**: to every one: the runner ranks the pick again for its own brief, and the hand-in waited 13.2 s on the mean for it, 8 to 26
  (the commit's figures).
- **Taken**: `next_named`'s exception.
- **Reopens**: a tree such a builder freed left empty since neither it nor the runner named its next task.

## A research session started by hand: its tasks claimed, or not (2026-12-25, 527 T17)

- **Weighed**: a claim left to the session, as the general brief asks, against one `make page-session` writes for every start.
- **Rejected**: left to the session: one started on a brief of its own is never told, and on 2026-12-24 the runner gave 521 T03 and T04 to
  pages2 and pages3 while pages8, started by hand, had both under way (527 T17's line). The same with `TASKS=` optional: a start that
  forgot it would claim nothing, unsaid.
- **Taken**: `research_claimed`, the runner's own starts by the same path, so that one place writes and checks the record.
- **Reopens**: a research task under way in two trees at once.

## A hold a tool writes: until a go, or until what it was written for is over (2026-12-25, 527 T63)

- **Weighed**: a task filed under a run list, a pause or `FILINGS=on` held till someone lifts it, as 468 T140 chose so that a resume brings
  back no burst of picks, against held until that list, pause or hold is over; and a session's hold with a reason alone, against one that
  names its end.
- **Rejected**: till someone lifts it: on 2026-12-25 the hold's file held 371 tasks, none naming an end, about 100 of them filed under lists
  and pauses gone for days and 122 held for a move long done (527 T63's line). A burst costs nothing: a free tree takes one pick.
- **Rejected**: the close-out's task ticked as the end of its fix round's hold: it may be ticked before the round is filed.
- **Taken**: `decision_clears`, with the conditions `run`, `pause` and `filings`, for `pause_silences` and `run_list` too.
- **Reopens**: a hold on `session` found standing after its reason is over, or a fix round briefed by the runner before its close-out.

## A start behind the last start and behind the coordinator's filing, or beside both (2026-12-25, S1550)

- **Weighed**: the coordinator's `HEAD` filed inside the handout, from the builder's tree, against apart from it in a scratch tree.
- **Rejected**: inside: S1390's brief held a tree for 279 s, was refused on the coordinator's own conflict, and no builder started for six
  minutes (S1550's plan section).
- **Weighed**: a sweep's starts one after another, against several at once, each pick made once the last start holds its tree.
- **Rejected**: one after another: 226 pairs of launches in one sweep stood a median 79 s apart (the same section, from the logs).
- **Rejected**: the picks made at once too: two could take overlapping tasks, or pass the count.
- **Taken**: `unfiled_commits_hold_no_tree`; `runner_dispatches`, at most `LANE_RUN_STARTS` (4, a GUESS), room asked for all under way.
- **Reopens**: over the next 50 landed tasks, a median past 45 s (a GUESS) between two launches of a sweep, or a builder started past the
  count.
