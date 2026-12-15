## A queue the session remembers, or a file code reads and a Stop held over a free tree (2026-11-26, 451 T313)

- **Weighed**: the queue as prose in `queue.md`, handed out from memory, against a queue code reads and a check at each
  builder's end and at the Stop naming the next task and its command (451 T313's line, the GM's words of 2026-11-26 in 451's
  `request.md`), with the overlap named at dispatch (451 T297) and a form `make builder-done` reads (451 T395).
- **Taken**: the file and the Stop, `queue_file`, `ready_entry`, `next_named` and `idle_stop`, for the reasons why.md gives; the
  trees idle 336 of 1,440 tree-minutes (23%) in the window measured (`docs/records/measurements/2026-11-27/tree-idle/results.md`).
- **Weighed**: the file's form: tab-separated columns or a fenced block of `queue.md`, against one entry a line with two words
  by place and every other field named.
- **Rejected**: tab columns and the fence: a tab cannot be seen and a row a cell short reads as another row, and a fence in
  prose breaks with the prose (the head of `rust/guard/shared/src/builder_queue.rs`).
- **Taken**: one entry a line, two words by place, every other field named, `queue_file`.
- **Weighed**: an entry's state typed in a column, against computed from the boxes, the pool's log and its registry; an
  in-flight task the queue does not list held back on, against said `not checked`; the guard asking the gate's binary, against
  reading the shared module in process.
- **Rejected**: a typed state column, which went stale as `queue.md`'s "LANDED" and "In flight" did; holding back on an
  in-flight task the queue does not list, which would idle the pool for every task briefed outside it; the gate's binary, a
  build and a process that can time out at a Stop, where the module read in process has neither
  (`docs/process/audits/pool-idle-queue.md`).
- **Taken**: the state computed (`queue_file`), the unlisted tree said `not checked` and holding nothing (`ready_entry`), and
  the shared module read in process.
- **Weighed**: the Stop block T313 asks, against 451 T183's rule that a Stop hook never blocks to keep the session busy, which
  retired 451 T88's rolling-dispatch block.
- **Taken**: T313's block, the later words; narrower than T88's, reading a written queue and the registry, never a
  transcript, and saying one command (the head of `pool_idle_hooks.rs`).
- **Reopens**: the trees idle more than 15% of the tree-minutes spanned by the last 50 landed tasks, the queue never short, a
  GUESS (`docs/process/audits/pool-idle-queue.md` sets the 15% over an eight-hour window; restated over tasks).

## The pick: a queue entry alone, or an open task no line names too (2026-11-29, 461 T178)

- **Weighed**: `make builder-next` offering queue entries alone, against offering the policy's first open task no queue line
  names, as it offers a READY entry, with the Stop reading the same pick.
- **Rejected**: entries alone: with tasks briefed directly and nothing queued, it answered "the queue is empty" over 20-odd open
  bugfix and performance tasks (461 T178's line).
- **Taken**: the unlisted pick in `next_named` and `idle_stop`, the block printing its `make queue-add ... WAITS=` beside its brief.
- **Reopens**: an unlisted task the policy ranks first that no command names.

## A pick held for the GM's go: asked again at each freed tree, or recorded once (2026-12-03, 468 T107, T130)

- **Weighed**: a standing escape that let one `POOL_IDLE_OK` pass every later Stop over the same pick (468 T107), against a hold
  the session records once with its reason, which the policy passes over (468 T130).
- **Rejected**: the standing escape alone: a freed tree re-armed it, and at ~11:10Z on 2026-12-03 the Stop blocked again for
  468 T108, held for the GM's go and passed minutes before (468 T130's line).
- **Taken**: `make pool-hold`, a recorded decision of `decision_clears`.
- **Reopens**: a held pick briefed with no go given, or one left held once its go is given.

## The run stopped: a Stop held for each filing, or a pause (2026-12-03, 468 T140)

- **Weighed**: the rule as it stood while the GM had stopped the run, against a pause under which it says nothing and each
  filing is held.
- **Rejected**: as it stood: from 15:40Z on 2026-12-03 each new filing blocked the Stop once, about 10 forced turns spent on
  `make pool-hold` alone (468 T140's line).
- **Taken**: `make pool-pause` and `make pool-resume`, `pause_silences`.
- **Reopens**: a pause left standing over a run the GM restarted.

## A pick no handout would serve: held, or passed (2026-12-04 to 12-07, 470 T108, T140, T157; 477 T133)

- **Weighed**: the Stop held over a free tree and a pick while `make builder-tree` would refuse it, against reading the
  handout's own refusal and passing.
- **Rejected**: held: three Stop turns in a row on 2026-12-04 ~13:20-13:35Z under a refused merge of `origin/main` onto
  `develop` (470 T108); a Stop for 468 T221 with four trees held at the count of four (470 T140); three picks named at ~01:35Z on
  2026-12-06 while the memory kept for an owed repair and the refused base refused each (470 T157); r336, 477 T131 and T132 named
  in turn from 17:36Z to 18:05Z on 2026-12-07 under a refusal for the coordinator's own commits (477 T133); each answered by
  an escape (`POOL_IDLE_OK`, or `SCHED_OK` until `make pool-pause`).
- **Weighed**: some of the refusal's parts re-read in the guard (470 T140), against one function both ask (470 T157's line).
- **Taken**: one function, `no_handout_passes`, the refused base and the refused take said once a pair of tips.
- **Reopens**: a Stop held over a pick the handout then refused, or a pick the handout would serve passed.

## `POOL_IDLE_OK`: the session's word, or a recorded decision (2026-12-05, 470 T133)

- **Weighed**: the escape passing any Stop on its stated reason, against the guard computing the pick itself and the escape
  passing only where nothing can be briefed.
- **Rejected**: the stated reason: from ~18:40Z on 2026-12-05 the coordinator ended turns with `POOL_IDLE_OK` saying nothing
  else could be briefed while `make builder-next` offered tasks filed since (468 T209, T211, 470 T132), unbriefed until the GM
  asked (470 T133's line).
- **Taken**: `decision_clears`; 468 T107's standing escape retired with it, for the reason why.md gives.
- **Reopens**: a recorded decision found holding a pick nothing kept from being worked.

## A brief still running: a pick to name again, or the handout (2026-12-09, 477 T253)

- **Weighed**: the Stop held while the session's own `make builder-brief` for the pick still ran, against counting it as the
  handout.
- **Rejected**: held: on 2026-12-09 ~05Z the block repeated over the briefs of 477 T246, T248 and T250 while the gate tool
  rebuilt, each answered by a `SCHED_OK` that set the pick aside 4 h (477 T253's line).
- **Taken**: `brief_is_handout`.
- **Reopens**: a pick left unbriefed behind a brief the guard took as running.

## A chosen set of tasks: deny-lists alone, or a run list (2026-12-10, 477 T344; 2026-12-12, 477 T416, T420)

- **Weighed**: working a chosen set by pausing and briefing each task by hand, the pause and the hold being deny-lists, against
  an allow-list the pool hands out in order, saying once when it is done (477 T344's line, the GM's words of 2026-12-10 in
  477's `request.md`).
- **Taken**: `make pool-run`, `run_list`.
- **Weighed**: the coordinator briefing the run list's next task at each freed tree, against the lane's runner briefing it, so a
  builder's finish wakes the coordinator only when its report owes it something (477 T416, RN-191).
- **Taken**: the knob `run-dispatch`, `runner_dispatches`, `make pool-run` starting the runner (477 T420), for the reason
  why.md gives.
- **Reopens**: a run list's task left unbriefed with a tree free and the knob at `runner`.

## A soft cap's pause: lifted by hand, or by the cap (2026-12-12, 477 T401)

- **Weighed**: a soft cap's pause ended by `make pool-resume` alone, against lifted once the cap passes its recorded figure.
- **Rejected**: by hand: the pause of 2026-12-10T00:18:39Z still stood at a cap of 60% with the cap raised to 85% (477 T401's
  line).
- **Taken**: the lift in `pause_silences`, said once; the GM's own pause never lifts itself.
- **Reopens**: a soft cap's pause lifted while its account's cap still stands at its figure.

## The owed list's wake source: a rule here, or the wake layers' own decision (2026-12-12, 477 T385, T399)

- **Weighed**: the Stop held over an open owed item with nothing to wake the session as a rule here (477 T385), against one of
  the wake layers' decision (the GM, RN-188, in 477's `request.md`).
- **Taken**: `COORDINATOR_KEPT_AWAKE.unwoken_stop` (477 T399), its reasons in that decision's history.
- **Reopens**: a rule here that cannot change without changing `COORDINATOR_KEPT_AWAKE`.

## The watchdog's wake over a free tree: a rule here, or the wake layers' (2026-12-12, 477 T398, T399)

- **Weighed**: 477 T398's watchdog, waking a stopped session over a free tree with work offered, as a rule here beside
  `idle_stop`, against one of the wake layers' decision (477 T399's line names `watchdog_idle_wake` among its four layers).
- **Taken**: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`, its figures there; `wake_elsewhere` points to it.
- **Reopens**: a free tree the watchdog and `idle_stop` judge differently over the same pick.

## A lane repair: a pick of the pool, or the lane's own work (2026-11-27, 461 T16; 2026-11-28, 461 T82)

- **Weighed**: an ejected change's repair entry, offered before the queue's (`LANE_REPAIR_FIRST`, a GUESS knob; 461 T16) on
  every handout path, the Stop's among them (461 T82), and taken by a fresh builder the coordinator dispatches (461 plan D7),
  against the lane launching one itself.
- **Rejected**: the lane's own launch: a second launcher the Agent guards never see, its tokens booked to nothing, and an
  unattended permission surface (461 plan D7).
- **Taken**: the repair entry a pick of `next_named` and `idle_stop`, ranked by the one policy (461 T82).
- **Reopens**: repairs that queue behind builder work for longer than a builder's dispatch (461 plan D7).

## A queue line added twice: appended, or refused (2026-12-07, 477 T64, T67; 2026-12-12, 485 T02)

- **Weighed**: `make queue-add` appending any line, against refusing an open entry's second line (477 T64) or one
  overlapping an open, not-built entry of its kind (477 T67, finding f333).
- **Rejected**: appending: 479 T18, run twice on 2026-12-07, stood twice in its queue (477 T64); the exact set alone: `T10
  fix` appended beside an open `T02,T10 fix` (477 T67).
- **Weighed**: a `PROCEDURE=` taken as given, against the task line's copied, a differing one refused (485 T02, its line
  giving the refusal no reason).
- **Taken**: the refusals and the copy, in `queue_file`.
- **Reopens**: two lines for one open entry, or a distinct entry refused as one.

## What a wait or a hold clears: the word, or its condition (2026-12-02 to 12-09, 468 T90, T94, T102, T163; 470 T151, T158; 477 T283)

- **Weighed**: a `waits=GM` holding whatever it was written for, against only while a GM question names the task, a lane
  condition its own `waits=lane:` (468 T90, T94, T102).
- **Rejected**: the word: 468 T87 sat held ~4 h from 2026-12-02T22:18Z on a `waits=GM` written for a lane condition (468 T90).
- **Weighed**: a lane repair never held, the batch's critical path (461 T234), against held by its id (468 T163).
- **Rejected**: never held: from ~04:10Z on 2026-12-05 the Stop named repair r224, waiting on an unlanded arbiter fix, at
  every turn (468 T163).
- **Weighed**: a `SCHED_OK` remembered as a hold (468 T163), against a hold only `make pool-hold` writes, lifted at its tick
  (470 T151), the pass in a record of its own (470 T158, `BUILDER_SCHEDULING_POLICY`'s).
- **Rejected**: remembered: on 2026-12-05 468 T228 and 470 T136 stood held until lifted by hand, done tasks too (470 T151).
- **Weighed**: a reviewer note's hold unknown to the policy, against read as a pool hold (477 T283).
- **Rejected**: unknown: 477 T31, held in a note, was briefed on 2026-12-09 and its builder stopped on the hold, ~100k tokens
  spent (477 T283).
- **Taken**: each in `decision_clears`, the repair held by its id (the head of `rust/guard/shared/src/pool_hold.rs`).
- **Reopens**: a pick held past its condition, or briefed while it stood.

## When a wait ends: the carry and the line, or the tree and the task's own clauses (2026-11-27 to 12-14, 461 T48, T136; 477 T61, T526; 486 T04)

- **Weighed**: a closing half waiting on its build half's carry, against READY once it is done, a `waits=` task's carry still
  waited on (461 T48).
- **Weighed**: a box an ejected hand-in filed read as any, against waiting on the ejected task until its repair is on
  `develop` (461 T136, plan D21 step 3).
- **Rejected**: read as any: the revert covers the code, not the record, and the record kept is held inert (461 T136's line).
- **Weighed**: a wait met on `origin/main`, against once its commit is in the tree a handout starts from (477 T61).
- **Rejected**: `origin/main`: on 2026-12-07 479 T03 and T04 were listed waiting while `make builder-brief` gave a tree holding
  T02's commit (477 T61).
- **Weighed**: a tick read on `staging`, against on `develop` (486 T04, plan D6, SC-006).
- **Rejected**: `staging`: a box ticks there at the hand-in, so a wait read there is met before the correctness tier passed
  the work (486 plan D6).
- **Weighed**: a line's `waits=` replacing its task line's clauses, against adding to them (477 T526).
- **Rejected**: replacing: on 2026-12-14 `WAITS=T22` dropped 486 T17's own wait and the runner dispatched it early (477 T526).
- **Taken**: each in `ready_entry`.
- **Reopens**: an entry offered before what it waits on stands, or held after.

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
