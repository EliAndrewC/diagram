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

## Built work that waits on other tasks held off too (2026-12-26, S1610)

- **Weighed**: a further attempt after 477 T283, 501 T51, 494 T60, 499 T73 and S163, not enough because each read one more place or form of a
  wait and none a builder's `NOT met`: built work held off by the same hold, against a hold of its own; its wait read in fixed words,
  against any words that say it waits.
- **Rejected**: a hold of its own: `make pool-hold` would list and lift two. Any words: "because S128 and S164 are still at work" names no
  end a tool can ask for. On 2026-12-25 S1518's builder ended at 2:00 PM ET asking for a hold, and the next, sent a minute on, waited
  half an hour in a builder's place, then finished. 498 T20, held off with its tree kept, was offered again only once a hand had
  freed the tree.
- **Taken**: `too_early_held_off` as it now reads. The wait counts as no failed try, and a RESUME line gives the words.
- **Reopens**: a report that asks for a hold in words the runner does not read, on more than 1 in 3 of such reports (a GUESS), or a tree
  held a day by a wait that nothing ends (tasks that wait on each other).

## Only the designated work handed out, while usage is short (2026-12-27, 531 T01, `designated_only`)

- **Weighed**: a further attempt after 477 T344 (too loose: single tasks, with nothing of their waits, of whole features or of an end), 477
  T360 (its follow-up cap guards a list, where the GM asked for any follow-up) and 477 T464 (too loose: every tooling filing of the
  session joins). A second form of the run list whose set is worked out at each ranking from what was named, against tasks stored as found.
- **Rejected**: stored: a list goes stale as a wait changes or `DROP=` takes a cause away. `make pool-run` replaced: not asked for. The record in
  `pool-hold.json`: a tree built before the mode writes that file whole and would end it.
- **Taken**: `designated_only`, and `run_list` never beside it. The cause mended: a filing is in for what it is for, not for who filed it.
- **Taken**: a tree left with no builder by work outside the set gives way. A sweep starts no such builder again, the ranking counts no clash
  with its tree, and neither the runner's count nor `make builder-tree`'s holds it: a tree more is made beside it, none of these empties it
  or hands it on, and its task is briefed there again once the mode is over. On 2026-12-27 such trees held all 12 builders' places, and no
  tree could be had. One held for a lane repair, or with a builder at work, counts as ever.
- **Taken**: 501 T68 (`next_named`, a stopped task briefed first) set aside for that work alone, and only while the mode stands, by FR-001.
- **Reopens**: a brief whose `designated` in `builder-pool.log` is `outside`, or a member that waits on a tree nobody works in.

## Trees left empty on purpose are no run list running dry (2026-12-27, 531 T02, `dry_list_said`)

- **Weighed**: a further attempt after 489 T73, not enough because too loose: it takes every empty tree under a list as trouble, where the
  GM now means them empty. The dry line said under `make designate` too, against silence there.
- **Rejected**: said: it would wake the session, at the cost of the usage he is saving, over trees he meant to be empty.
- **Taken**: `dry_list_said` as it now reads. That the designated work is done is still said once (`designated_only`).
- **Reopens**: a member that could start beside a free tree past the watchdog's bound with nobody told.

## A designated task the runner passes over, said (2026-12-27, 531 T03, `oversized_set_aside`)

- **Weighed**: a further attempt after 499 T17, 497 T04 (a listed task refused as built already is said) and 501 T62 (a prioritized one
  left out, said beside the pick), not enough because too loose: each says the tasks of one list, by its names, and a designation has no
  such list, so its tasks were passed over in silence. The line in the log alone, as a listed one's, against a wake.
- **Rejected**: the log alone: a list left with such tasks only is said to run dry, designated work never is (531 T02), so nobody would be told.
- **Taken**: `oversized_set_aside` as it now reads. It now holds a task refused as built already too.
- **Reopens**: a designated task passed over at every sweep with no line that says why.

## A task whose hand-briefed builder died: its files asked, or the sweep's reading (2026-12-27, S2138, `runner_dispatches`)

- **Weighed**: a further attempt after 501 T68 and S2134, not enough because the first left a plain bug (its flow test had a stand-in for the
  brief, and the real one refused such a task until a report or handoff was written, 495 T55) and the second's rule was too loose, for a
  repair alone. All 10 such refusals came after the builder's end: S154 (2026-12-25), S1947 (2026-12-26). The refusal dropped, or a report written for the dead, against asking whether one is there.
- **Rejected**: dropped: a builder just starting has no other mark. A report for the dead: a file to say what the tree shows.
- **Taken**: `idle::stopped::empty`, what the sweep reads, ends this refusal too. S2134 mends a repair's own refusal the same way.
- **Reopens**: a task the sweep offers refused for its hand brief, or a second builder in a tree a hand-briefed one still works in.

## A repair whose builder died at once: offered and refused, or one reading of both (2026-12-27, S2134, `runner_dispatches`)

- **Weighed**: a further attempt after 477 T104, T522, 501 T68, T71, S16 and S1895, not enough because 477 T104
  and 501 T71 only tell the session, 477 T522 and S1895 cover run-list builders alone, and the other two left a plain bug: the offer was
  tested on a stand-in, and the real brief refused each tree the runner's own brief held, taking its builder as started. The refusal lifted
  by the offer passing `REPAIR_HAND_OK`, against the brief asking whether a builder is there.
- **Rejected**: the escape passed: it would open the refusal of a repair the runner still owns too, and leave a hand's brief refused.
- **Taken**: one reading, `idle::stopped::left`, says a held tree has no builder both where it is offered and where it is refused. A repair a
  later ejection joined is offered by its open entry, since its tree's tasks are no longer the entry's.
- **Reopens**: a stopped repair's brief refused for its own runner's hold or for its tasks, or two builders at work in one repair's tree.

## Twelve builders started: spaced by a script, by a setting, or not at all (2026-12-27, S2203, `named_started_together`)

- **Weighed**: a gap between two starts as the session's script had it (30 s, on no measurement), a setting for one, or none; and the tasks
  the session names started by its scripts, by a run list, or by a target; and four of them under way at once, as in a sweep, or all.
- **Rejected**: a gap, and so a setting: twelve briefs made at once were all done 45 s after the first began, where twelve 30 s apart
  need 330 s to begin the last. No start was refused (`measurements/2026-12-27/start-gap/results.md`).
- **Rejected**: the scripts: they waited, refused, resumed and chose the account beside the runner, which does each already.
- **Rejected**: a run list: it stops every other pick while it stands, and gives its builders no account of their own.
- **Rejected**: four at once: a GUESS of S1550's, while the trial's twelve were none refused.
- **Taken**: `make builders-start`, a further attempt after S1550, S1751 and 477 T344, not enough because they left the session's own named
  starts with no tool; on the runner's own way of starting. A line of the pool's log is written in one call: close starts had
  run 11 of its lines into each other.
- **Reopens**: a start refused or failed because another was under way, or a broken line in the pool's log; either once (a GUESS).
