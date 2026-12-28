## A hold on a landing ended at the hand-in (2026-12-28, S1999, `too_early_held_off`)

- **Weighed**: a further attempt after S1610, not enough because the rule was too loose: it did not say where a landing is read. Read on
  `develop`, or where the held task's own tree would start, or a second form of words for `develop` beside the old one.
- **Rejected**: where its tree would start: S1956's line names S1924, so its tree would start on `staging`, yet it waited for tools built from
  `develop`. A second form: a builder writes `lands` and means it, and 2 of 6 such holds since 2026-12-25 ended before `develop` had the work.
- **Taken**: `develop`, for tasks and for a repair's commit. A hold stands some 25 minutes longer, 103 at the ninth tenth.
- **Reopens**: a task held on for a landing that `staging` alone would have served, on more than 1 in 3 of such holds (a GUESS).

## An answered question taken up by hand (2026-12-28, S1930)

- **Weighed**: a further attempt after S1916, not enough because it settled which refused hand-ins are the session's and not what follows its
  answer: the session briefing an answered task by hand, against the runner taking it up from the answer.
- **Rejected**: by hand: on 2026-12-26 S1900 and S1911 waited for the shared tools to be built with 503 T67, an event no hold could name, so
  a script written for the day watched for it and put them on the list.
- **Taken**: `answered_taken_up`, and `tools:<commit>` as a condition of `make pool-hold ON=` (`decision_clears`).
- **Reopens**: a builder started on an answer that told it to wait, or an answered tree that stood with no hold.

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

## A name put first and lost to another change of the list (2026-12-28, S2452, `run_list`)

- **Weighed**: a further attempt after S1188, not enough because it gives a lost list back and kept no name from being lost: a lock for each
  list's file, one for them all, or the read-back alone.
- **Rejected**: a lock a file: a priority stands in two of them, and one change may write both. The read-back alone: it names a loss and
  leaves the name to be put again. On 2026-12-28 five names (S2279, S2278, S2445, S2447, S2449) were dropped within 33
  to 94 seconds by a filing or a `make prioritize` that had read the list before them.
- **Taken**: `run_list` as it now reads: `pool-lists.lock` over each read and write, git asked before it is taken, and the read-back beside
  it for a tool built before the lock.
- **Reopens**: a name put first gone from the list with its task open and nobody having taken it off, or a change refused for the lock.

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

## The starts of a sweep under way at once: four, a setting, or no number (2026-12-27, S2222, `runner_dispatches`)

- **Weighed**: a further attempt after S1550, S1751 and S2203, not enough because the first's bound of four (`LANE_RUN_STARTS`) was a GUESS
  nobody measured, the second left it and the third lifted it for the tasks the session names alone: kept, made a setting, or taken out.
- **Rejected**: kept: in 522 sweeps of 749 starts no more than two were under way at once, so it held none back, and the memory asked for
  each start refuses a fourth before it could (`measurements/2026-12-27/sweep-starts/results.md`).
- **Rejected**: a setting: it would change nothing at any value above two, and `start-room-mib` already says how many may start.
- **Taken**: no number. A start that has ended is taken in before the next pick, so that no room is asked for it.
- **Reopens**: a start of a sweep refused or failed because others were under way beside it, once (a GUESS).

## A hold that outlived a later builder, unsaid where the task was put first (2026-12-27, S1805, `too_early_held_off`)

- **Weighed**: a further attempt after S163, not enough because too loose: it ends a hold on a changed text or by hand, never on a later
  builder. S1572, held on 2026-12-25 till the 27th, was briefed twice on the 26th and given to a Rust builder, and was passed over
  still. The end read from the runner's starts alone, from the pool's briefs, or written as the tree is taken.
- **Rejected**: the runner's starts: the first of S1572's two briefs was by hand. Written at the take: a second record of what the brief says.
- **Weighed**: `make prioritize` lifting the hold, as it lifts a hold for the GM's go, against saying it.
- **Rejected**: lifting: a place in the order takes no reason away, and the next builder would stop for the same one.
- **Taken**: `too_early_held_off` as it now reads.
- **Reopens**: a task passed over for a hold older than its last brief, or a builder that stops for the same reason as the one before a hand's brief.

## A stopped builder left to the session for the word `refused`: a reader of the word, or of the hand-in (2026-12-27, S1916, `runner_dispatches`)

- **Weighed**: a further attempt after 477 T522 and 501 T68, not enough because of a plain bug: both took any `refused` in a report's STATE line
  for a refused hand-in. S1475 (an edit refused past the context cap) and 503 T80 (its hand-in refused, then its cap) stood on 2026-12-26 until
  a helper briefed them by hand. The outcome field alone read, or the field and the words that name the hand-in.
- **Rejected**: the field alone: builders write the refusal in words too (485 T33, 501 T30), and those would be briefed round again.
- **Taken**: one reading for both, `idle::turned_back`. A builder stopped at its cap that names a handoff written since its dispatch is
  briefed again whatever was refused: 503 T80's next builder answered the refusal itself. The restart limit bounds it.
- **Reopens**: a stopped task left to the session with no hand-in refused, or a refused hand-in briefed again with no cap reached; either once (a GUESS).

## A hold written while a sweep was filling its trees (2026-12-28, S1955, `too_early_held_off`)

- **Weighed**: a further attempt after 499 T73, not enough because of a plain bug: S1751's one ranking for a sweep did not watch the lane's log,
  where the hold is written. On 2026-12-26 S1929's hold was written between two picks of a sweep, and the second gave it a builder, who
  stopped for the same reason. The hold written before the report's steps are taken, the whole log watched, or the tasks held off compared.
- **Rejected**: the hold written sooner: it was in the log before the pick that ignored it, and a task whose end is unread is held back anyway.
  The whole log watched: each start writes there, so each pick would rank afresh, as before S1751.
- **Taken**: the tasks held off compared at each pick (`policy/sweep.rs`), so a hold lifted or lapsed counts at the next pick too.
- **Reopens**: a task started again within 10 minutes (a GUESS) of its hold, the hold not lifted and the task unchanged.
