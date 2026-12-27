## A bare folder of crates: a file to edit, or evidence (2026-12-26, S1442)

- **Weighed**: `rust/gate` or `rust/guard` in a task's line or `touches` held behind every tree under it, against read as naming nothing.
- **Rejected**: held: on 2026-12-24 498 T22, 499 T65 and 491 T54 stood 78 minutes behind 526 T59's tree for `git grep over rust/gate`,
  and nobody read the printed way out.
- **Taken**: `overlap_by_crate`. Both folders are crates too, so a file of such a crate's own stands for its `src` alone.
- **Reopens**: a hand-in conflict between a task that named only such a folder and a tree under it.

## The builders started beside validation, or beside promotion (2026-12-23, 511 T23)

- **Weighed**: the dispatch on validation's runner, against on promotion's; a run list needed for any start, against the ranking worked with
  none.
- **Rejected**: validation's: held from 2026-12-22 19:24Z on, it started no builder, and private scripts did. Ruled by
  the GM (RN-247, in 511's `request.md`). Between promotion's polls: checks of up to two
  hours hold its loop, so the threads run beside it. The list needed: someone must keep it filled, and it holds what is filed meanwhile.
- **Taken**: `runner_dispatches` at the `staged` base on promotion's runner, which then neither idles out nor stays dead.
- **Reopens**: promotion slowed or killed by the dispatch beside it, or a free tree empty past ten minutes with work ranked and memory free,
  on more than 5 of the last 50 landed tasks (each figure a GUESS).

## The queue file read by nothing (2026-12-26, S1872)

- **Weighed**: the readers of `queue.txt` kept for a file someone might still write, against all of them taken out.
- **Rejected**: kept: no open feature has held the file since S1534, so they were a second way to offer a task that never ran, which
  each reader of the ranking had to follow.
- **Taken**: `queue_file`: no code reads the file; `make queue` lists what the ranking offers.
  `ready_entry` is asked of tasks alone.
- **Reopens**: a kind, a path or a wait of a task that its own file or a hold cannot say.

## A queue file that no task shares (2026-12-26, S1534)

- **Weighed**: a line per task in each feature's `queue.txt`, against the wait in the task's own file and every other wait as a hold.
- **Rejected**: the line: every task's change wrote one file, which the GM ruled out (2026-12-25: no file under `specs/` is shared by
  tasks); at the end two open files held 8 lines, 2 of them of closed tasks.
- **Taken**: `queue_file`: `make queue-add` is gone, and `make builder-done WAITS=` writes `waits-on`. S1872 took out the readers.
- **Reopens**: a wait a task's own file or a hold cannot say.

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

## A closed task's queue line, and what its refusal stops (2026-12-25, S1612)

- **Weighed**: a closed task's line left in `queue.txt`, the ranking passing it over, against taken out by the tick and the withdrawal.
- **Rejected**: left: a reader that misses the closing offers it again, as S864 was, briefed and refused 10 times in two hours (S1612's plan section).
- **Weighed**: every refused brief ending the runner's pass, against only one that the next brief would meet too.
- **Rejected**: every one: S864's refusal was the only move of 7 of those 10 passes (the same section, from the lane's log).
- **Taken**: `queue_file` and `runner_dispatches`, as they now stand.
- **Reopens**: a pass that spends its places on refusals of single tasks while a tree stands free.

## The time a free tree waits on its ranking (2026-12-25, S1751, S1768)

- **Weighed**: every free tree waiting on a ranking of its own, against one ranking for a sweep's trees (S1751).
- **Taken**: one a sweep, under `runner_dispatches`. Two starts of one sweep stood a median 68 s apart in the week before the slowdown
  (401 pairs) and 139 s under it (23 pairs), from `lane.jsonl` (S1751's plan section).
- **Measurements**: with both in, one ranking takes a median 4.0 s on the kept build (S1790, 2026-12-25). Of the same median only five pairs of
  starts stood by then, 3 to 81 s apart, from the runner's log names, 01:50Z to 02:25Z on 2026-12-26: too few to say.
- **Reopens**: by the entry of S1550 above, a median past 45 s (a GUESS) between two launches of a sweep.

## A place empty with every tree held (2026-12-26, S1815)

- **Weighed**: room for a new tree only where a repair's or an idle hold's tree stood outside the count, against wherever the trees are fewer
  than the count.
- **Rejected**: the first: the count raised from 8 to 12 on 2026-12-26 stood two builders short from 02:28:36Z to 02:32:38Z, until a hand-in
  freed a tree, every pass between finding no room and saying nothing (S1815's plan section, from the pool's and the lane's logs).
- **Weighed**: each pass's empty places written at every pass, against once each time the number or the reason changes.
- **Rejected**: at every pass: one runs every few seconds, and the log is read whole.
- **Taken**: `idle_pick` as it now reads, and `empty_place_logged`.
- **Reopens**: a place empty past ten minutes with work ranked and memory free, or a `run-places` reason that proves not to be the cause.

## A tree whose brief outlived its runner (2026-12-26, S16)

- **Weighed**: `make lane-stop NOW=1` ending the brief under way too, against the next runner starting the builder it was for.
- **Rejected**: ending it: a brief killed between its take and its log line leaves a held tree that nothing reads as stopped.
- **Weighed**: the grace of five minutes for every brief with no builder, against none where the lock of the brief names a runner that is gone.
- **Rejected**: for every one: 528 T69's brief took light8 at 07:59:43Z on 2026-12-25 and its runner was stopped at 07:59:45Z; the next
  runner's sweep, begun at 07:59:49Z, read the tree as starting, went on for 13 minutes without looking again, and briefed it at 08:13:20Z
  (the pool's and the lane's logs).
- **Taken**: `runner_dispatches` as it now reads: no grace after a killed runner, and stopped tasks looked for at each pick of a sweep.
- **Reopens**: a tree empty past two minutes (a GUESS) after a `make lane-stop NOW=1` and a new start, or a second builder in one tree.

## A task held off though its reason was mended (2026-12-26, S163)

- **Weighed**: the hold ended by any change of the task's own line or file, against by a change of its kind alone, or by hand alone.
- **Rejected**: its kind alone: a wait, a path or a plan can be what stopped the builder. By hand alone: on 2026-12-25 S138 and S158, a
  priority of the GM's, had their kind mended within minutes and stood until 1:03 and 1:25 PM ET, and `make pool-hold CLEAR=1` answered
  that no such task was held.
- **Taken**: `too_early_held_off` as it now reads: the hold keeps a hash of the task as it read when the builder stopped.
- **Reopens**: a task briefed again after a change that left its reason standing, its builder stopping again, on more than 1 in 3 of the
  holds ended so (a GUESS).

## The priority's list is logged before each change of it (2026-12-26, S1188)

- **Weighed**: `make prioritize` alone writing the line, against each writer of a list: a landing, a filing, `make pool-run` and the
  watchdog change it too.
- **Rejected**: the one command: a list changed by another path would be lost as the one of 2026-12-23 was, when `CLEAR=1`, meant for one
  task, ended the priority of 118 and no log held their names.
- **Taken**: `run_list` as it now reads: a line of the event `priority` in `builder-pool.log`, and no change where
  the line cannot be written.
- **Reopens**: a priority lost that the log cannot give back.

## A reply to an issue goes ahead of other research (2026-12-26, S1428)

- **Weighed**: a further attempt after the hand-out of 2026-12-24 (in no task), not enough because it ranks a reply as any research task is: that order kept,
  against a reply put first of the open tasks as soon as its queues have landed.
- **Rejected**: ranked as any: the places can all be filled with queues, each longer than a reply, while a finished answer waits. On 2026-12-24
  the pages for issues 50, 59 and 61 stood on `staging` by 10:07 AM ET and the replies were written at 3:25 PM, no program handing out
  research until that evening.
- **Taken**: `runner_dispatches` as it now reads; a name of `make prioritize` still goes before it.
- **Reopens**: a reply whose waits are met that stands an hour (a GUESS) while another open task is given a research place.

## The session's word on a standalone task (2026-12-26, S1564)

- **Weighed**: the key read from `T=S<n>` in each of `make restart-override` and `make run-stop`, against `F` exported by the Makefile.
- **Rejected**: in each: the next command to read `F` would answer its usage, as both did for every standalone task.
- **Taken**: the export; `runner_dispatches` reads as it did.
- **Reopens**: a make command that finds no `F` for a standalone task.
