## A follow-up past the run's cap: the run stopped, or held alone (2026-12-10, 477 T344)

- **Weighed**: the next follow-up past the cap stopping the run and saying so, as 477 T344's line has it, against that follow-up held as any filing is and the run going on with its list.
- **Taken**: held, the run going on (a plan review of 477 T344, the head of `pool_hold/run.rs`), in `follow_by_kind` for the
  reason why.md gives.
- **Reopens**: a run whose listed tasks waited behind follow-ups held past its cap.

## The pick a brief departs from: the ranking's first, or the offer's (2026-12-16, 477 T602)

- **Weighed**: `make builder-brief`'s departure test reading the ranking's first piece of work, against the one offer `make
  builder-next` and the watchdog read; at ~04:3xZ builder-next offered one task while the brief refused it for another (477
  T602's line).
- **Taken**: the one offer (`builder_brief/offered.rs`), in `departure_refused` for the reasons why.md gives.
- **Reopens**: `make builder-next` and a brief's refusal naming different picks over one state.

## A close-out's fix round: queued behind the pick, or briefed past it (2026-12-16, 485 T129)

- **Weighed**: a close-out's fix round run at the run list's head by the lane's runner, with a wait the close-out holds in its
  turn, against a close-out's brief passing the pick and the count as the runner's own brief passes the count (485 T129's
  line); each of 485 T66's three fix rounds was refused on the pick, the builder count and the run list, each costing a
  main-session resume.
- **Taken**: `make builder-brief CLOSE_OUT=<the procedure task>` passes the departure test, in `departure_refused` for the
  reason why.md gives; it holds to one `KIND=fix` task, no repair, whose line names a round of that procedure task
  (`builder_brief/close_out.rs`).
- **Reopens**: a `CLOSE_OUT=` brief taken for work that is no close-out's fix round.

## A gap found by hand: ordinary work, or a class first after an owed repair (2026-12-16, 477 T626)

- **Weighed**: a task closing a gap the session found by hand filed as ordinary work and put first by hand, against a
  `[detection]` tag (`make task-add DETECTION=1`) ranked first after an owed repair, above `[blocking]`, from the GM's words
  of 2026-12-16 in 477's request, its section on a gap found by hand; that day's such tasks (477 T597, T606, T611, T613, T614, T617, T625)
  were each put first by hand, and several sat held as filed or behind the stall they detect (477 T626's line).
- **Taken**: `[detection]` in `rank_order`, first after an owed repair and above `[blocking]`, never a record line (the head
  of `builder_queue/policy.rs`), for the reason why.md gives.
- **Reopens**: a `[detection]` task found held as filed or ranked behind the stall it detects.

## One row, or a rule a behavior (2026-12-16, 490 T02, filed as 485 T139)

- **Weighed**: the decision as 481 T09 moved it - a sentence on the pick and the pool-idle guard's table row, label
  `CONVENTION` as quoting no ruling - against a named rule for each behavior the ranking, the departure, the pass and the run
  list's limits hold, label `RULED` from the GM's words of 2026-11-28 in 461's request.
- **Rejected**: the row: it described the pool-idle Stop, the queue and the lane's hold, which are
  `POOL_TREES_KEPT_BUSY`'s and `LANE_HOLD_RELEASED`'s.
- **Taken**: `policy_record`, `one_ranking`, `rank_order`, `perf_by_benefit`, `stopped_bugfix_blocking`,
  `departure_refused`, `pass_kept` and `follow_by_kind`; the self-assessment the pool's log of briefs and the Stop's
  `SCHED_OK` lines.
- **Reopens**: a behavior of the ranking, the departure or the pass found in the code that no card rule names (as the
  handout's bundle, 485 T164).
- **Measurements**:
  - `measurements/results/2026-12-16T11-51-37Z/` - since 2026-11-27, 439 of 2,920 briefs taken on `SCHED_OK` (15%); in the
    span of the last 50 landed tasks (from 2026-12-13T08:33:14Z), 2 of 357 briefs and 24 Stop `SCHED_OK` lines.

## One feature ahead of the classes: a form, a class line or a priority (2026-12-16, 491 T01)

- **Weighed**: the GM's words of 2026-12-16 in 491's request (491 T01's line), making faster tests the primary focus ahead of
  other priorities, read by `491 all`, by `[perf]` filings alone, or by `make prioritize`, which puts one task first, ahead of
  `[detection]` and `[blocking]` too.
- **Taken**: a feature form, `<key> first`, keyed by the feature's number as `all`, `floor` and `share` are (491 plan D12):
  every task of the feature ranks after the showstoppers and class measurement, ahead of class perf, class bugfix and every
  other form, its own tasks by benefit as class perf's (`rank_order`); the record gains `491 first` with his words.
- **Rejected**: a class line: a class is membership by a task's tag, and the rank is the feature's whatever its tasks' tags.
- **Rejected**: `491 all`: `all` ranks below every class.
- **Rejected**: `[perf]` filings alone: a `[perf]` filing ranks by benefit among other features' estimates, one under
  `PERF_OVER_BUGFIX_MIN` after class bugfix.
- **Reopens**: the GM's word that test speed is no longer the primary focus, which removes the line.

## A pass with no Stop to record it (2026-12-16, 477 T633)

- **Weighed**: with the pool-idle Stop's per-turn demand retired (`POOL_TREES_KEPT_BUSY`'s history, 477 T633), its
  final-message `SCHED_OK:` line, the one writer of a kept pass, kept as an escape no turn needs, or dropped from the card.
- **Taken**: dropped; `one_ranking` names the watchdog's pick wake in the Stop's place, and `pass_kept` reads a recorded pass
  only, one already kept standing to its end.
- **Rejected**: retiring the pass record (`sched_pass`, its skip, `pass_kept`) in the same task: a change to the ranking's
  reading beyond the Stop's own, filed as 477 T686, now 494 T25.
- **Reopens**: a writer of a pass again, which makes `pass_kept` a live rule.

## Measurement right after the showstoppers: a class line or a tag (2026-12-17, 477 T649)

- **Weighed**: the GM's words of 2026-12-16 in 489's request (477 T649's line), measurement next after the showstoppers, ahead
  of other bugfix, tooling and process work, read by a tag outside the record, as
  `[blocking]` and `[detection]` are, or by a record line, `class measurement`.
- **Taken**: a record line, as 477 T649's task line asks (only his words set it), in `rank_order` for the reasons why.md
  gives.
- **Rejected**: a tag outside the record: the record would not say the class stands, and `class none` could not drop it.
- **Weighed**: the line refused anywhere but first among the class lines, against a line ranked by its place as the other
  classes' are (D-T649-1 in
  `specs/477-lane-builder-followups/archive/plan-done/489-T649-T649.md`).
- **Taken**: refused elsewhere, in `rank_order`.
- **Rejected**: ranked by its place: the class ranks ahead of the `first` form, which ranks ahead of the other class lines, so
  a class ranked by its line's place could not stand there.
- **Weighed**: the default order, read where the file is absent, malformed or has no class line, with measurement first, against
  perf then bugfix alone (D-T649-2, the same file).
- **Taken**: measurement first, in `policy_record` and `rank_order`.
- **Rejected**: perf then bugfix alone, the first draft, which the plan review of 2026-12-17 blocked: a broken file would offer
  a performance task or a bugfix while a measurement waits.
- **Reopens**: the GM's word that measurement no longer ranks there, which removes the line.

## The handout's bundle retired (2026-12-18, 494 T43)

- **Weighed**: the standing bundle of up to three small unlisted tasks of one feature that share a crate, script or suite
  (461 T225) against one task a handout.
- **Rejected**: the bundle: replayed over 406 one-task builders it joined 14 tasks in 6 groups, saving 0.5 to 2.9 h of 285 h
  and 1.8 to 3.8 M input-token equivalents against 8.4 M added, 3 of the 6 past the 300k context cap.
- **Taken**: one task a handout, no rule of this decision changed. What the GM asked on 2026-11-30, that lint errors and a
  runner bug found in one batch go to one builder, is the lane's fix-up.
- **Reopens**: among the last 50 landed tasks, more than half of those of at most 150 lines had an open partner sharing a crate, or more
  than half of those of at most 50 lines spent over 17 min on fixed steps (GUESSes).
- **Measurements**: `measurements/2026-12-18/489-t93-fixed-cost/results.md`.

## A start in the task's own held tree is not ranked again (2026-12-19, 494 T46)

- **Weighed**: the runner's dispatch marking its task started, against `make task-start` accepting the task its own pool tree
  is held for.
- **Taken**: the start accepts it, in `departure_refused` for the reason why.md gives.
- **Rejected**: a mark at every dispatch: the last start of any tree is what the session's Stop reads as its work
  (`SESSION_SET_DOWN_CHECKED`), so every dispatch would turn the Stop to another feature.
- **Reopens**: a start accepted in a held tree for a task that tree was not briefed for, or a dispatched task's start refused as a
  departure.

## One pick for all trees, or one for each kind of tree (2026-12-20, 497 T72)

- **Weighed**: every brief held to the ranking's first work, against light work held to the first light work and Rust work to the first Rust
  work. On 2026-12-20 from 08:13Z to 08:59Z a docs task was refused about once a minute, light1 free, for tasks that only a Rust tree could
  take (497 T72's line).
- **Taken**: a pick for each kind of tree, in `departure_refused` for the reason why.md gives.
- **Rejected**: one pick for all, which left the light tree idle until the session briefed the task by hand on `SCHED_OK`.
- **Reopens**: a light task refused for a pick that no light tree can take.

## A `first` feature ahead of measurement; a fix's rank asked at filing (2026-12-21, 501 T23)

- **Weighed**: the GM's words of 2026-12-21 in 501's request ('the default order of the builders' work'): an owed repair and a
  fault blocking all work first, ahead even of his named first; then his named first; then throughput work by its benefit;
  then other bugfixes - against `rank_order` as 477 T649 left it, class measurement ahead of a `first` feature.
- **Taken**: a `first` feature's every task, its measurements among them, ahead of class measurement, in `rank_order`;
  measurement keeps its place ahead of perf and bugfix, his words of 2026-12-16, for the reason why.md gives (the
  light builders are 497 T07's).
- **Rejected**: measurement after perf: his words of 2026-12-21 in 501's request rank measurement high, off the Rust
  builders' trees, and those of 2026-12-16 put it ahead of other work.
- **Taken**: `make task-add` tags a KIND=speed/ filing `[perf]` (its benefit then asked) and asks it BLOCKING=1 or BLOCKING=0,
  and asks a KIND=local/ or `[bugfix]` filing BLOCKING=1, PERF=1 or BLOCKING=0, in `perf_by_benefit`; 501 T09, T15 and T16
  were filed speed/ and ranked as plain work until tagged by hand, and T15 and T16 blocked all work.
- **Rejected**: a speed filing tagged `[perf]` with no question (the plan review of 2026-12-21): the next fault like T15 would
  rank behind the `first` feature.
- **Reopens**: the GM's word that measurement ranks below throughput work.

## An escape that served every later start: any two words, or one start and one pick (2026-12-23, 511 T23)

- **Weighed**: `SCHED_OK` passing on any ground of two words, against a text that names the task it starts and the pick it passes and
  serves one brief. Of 287 briefs from 2026-12-22T04:00Z to 12-23T13:30Z, 135 passed the pick on it, 132 of them under two standing
  texts (511 T23's plan section, from the pool's log), while 502 T44, named critical by the GM but on no list, waited. The change is from
  the GM's words of 2026-12-23 (511 T23's line; RN-239).
- **Taken**: the second, in `departure_refused` (`rust/guard/shared/queue/src/sched_escape.rs`),
  for a prioritized pick as for any; the runner's own text is asked no earlier use, since its walk makes it for each pick.
- **Reopens**: a pick that truly cannot run held a start back, no text of this form serving it.

## Work named critical that waited everywhere but in the ranking (2026-12-23, 511 T22)

- **Weighed**: the list read by the ranking alone, against by every other wait too. 502 T44, filed 2:17 PM ET on 2026-12-22, named critical
  by the GM but never on `make prioritize`'s list, waited for a promotion of its filing until 4:43 PM, and private scripts then moved its
  builds and hand-ins ahead by pausing others. In his words in 511's request (RN-239), work he names as critical goes unworked.
- **Taken**: `first_at_every_wait`: the start's base and the compile places. The hand-in's line, the third wait, had gone (516 T01).
- **Rejected**: every name on the list, over a hundred: a class everyone is in puts nobody first; the 8 is a GUESS. A compile class of its
  own: 30 of 494 waits had another build to pass (`measurements/2026-12-23/511-t22-priority-scripts/results.md`).
- **Weighed**: a filing whose title alone is tested for his words, against one that must say. 502 T26 was filed from words of his that hoped
  for it as a high priority (511 request.md), on a line that neither quoted nor named him.
- **Taken**: `priority_asked`.
- **Reopens**: a prioritized task found behind work off the list that could have waited, or its hand-in losing a swap to another's.

## A wait that `SCHED_OK` passed: the escape's to set aside, or never (2026-12-20, 499 T41; documented 2026-12-25, 528 T73)

- **Weighed**: `make builder-brief` asking the departure from the pick alone, which `SCHED_OK` passes, against refusing on the line's
  `(waits: ...)` clause whatever the escape. 499 T37 was offered while T32, which its line waited on,
  still ran: the clause stood at the line's end, where no reader took it for a wait (499 T41's plan section). It was committed at 17:23 ET
  on 2026-12-20, T32 at 17:44. No source says that `SCHED_OK` passed it.
- **Taken**: the refusal, `wait_never_passed`, with no escape; a time still ahead is refused alike since 501 T51.
- **Weighed**: which ident holds it, this one or `POOL_TREES_KEPT_BUSY`, whose `ready_entry` says when an entry waits.
- **Taken**: this one, weighed together with `departure_refused`: it is the limit of that rule's escape.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it decides what is offered to a free tree, not what a brief asked by hand may pass.
- **Reopens**: a brief refused for a wait that had ended, its line not yet reworded on `staging`.

## Work already ruled high priority: marked when found, or when the GM names it (2026-12-24, RN-256; documented by 528 T73)

- **Weighed**: high-impact work waiting for the GM to call each task a priority, against its taking the rank his rulings already give
  its kind, from his words of 2026-12-24 in 524's request. 519 T34, T35 and T36, filed at 7:55 PM on 2026-12-23 as kind structural with
  no `[perf]` and no benefit, had not been started at noon the next day.
- **Taken**: `ruled_priority_given_unasked`, for the reason why.md gives; weighed together with `rank_order`, whose classes it applies.
  How it is made to happen he left open; `make task-tag` writing `[perf]` and a benefit is 526 T14's.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it fills a free tree by the order and gives no task its rank.
- **Reopens**: the process review's answer on how it is made to happen.

## A feature's rank and an entry's place kept outside git (2026-12-25, 498 T08)

- **Weighed**: each feature's form a line of `docs/settings/builder-policy.txt`, and an entry ranked by its line's place in `queue.txt`,
  against both kept where a change commits nothing. 498 T01 counted them among five kinds of status still committed, each change a
  commit to be promoted that collides with others.
- **Taken**: the forms in `pool-features.txt` of the git common directory, written by `make feature-rank` (`policy_record`); entries by
  task number, `make prioritize` or the run list putting one first (`rank_order`).
- **Rejected**: the class lines moved too: they are rules, not status.
- **Weighed**: a closing half queued on its own line, against offered from the pool's log, whose `done` line says the build half is in.
- **Taken**: the log (`rank_order`); an old line that names one still ranks.
- **Reopens**: a feature's rank lost with the git common directory, its words in `request.md` not restoring it.

## A closing half offered while its build half's branch stands (2026-12-25, 527 T09)

- **Weighed**: the ranking passing over every task a hand-in ref names, against excepting a build half's. Its ref stands until the closing
  half hands in, so the closing half was offered only where the ref had been lost.
- **Taken**: the exception (`one_ranking`): the runner takes the closing half as it takes any pick.
- **Rejected**: the runner starting the closing half itself as the build half ends, a second order beside the ranking.
- **Reopens**: a closing half briefed while another builder still works its build half.

## The runner's own brief ranked again, or not (2026-12-25, S1550)

- **Weighed**: the departure test asked of every brief, against of one by hand alone.
- **Rejected**: of every one: the runner's walk had just made the pick, and the second walk took 19 of the 30 s before S1013's tree was
  taken (S1550's plan section).
- **Taken**: `departure_refused`, of a brief by hand; a rank that moves between the two starts one task a place early at worst.
- **Reopens**: the runner found starting a task below one ranked first before its walk.

## A category on hold (2026-12-25, S1565)

- **Weighed**: the GM's question whether a whole category can be held: a hold a task, which misses one filed later, against a type, a
  domain or a feature held by one line.
- **Taken**: `category_held`, read as the holds are.
- **Rejected**: a category written to `pool-hold.json`: an older build's write would drop it.
- **Reopens**: a task held by a category nobody meant it to take.

## The closing half of a task put first (2026-12-25, S1717)

- **Weighed**: a listed task's closing half at the task's place in the list, against ahead of every listed task not begun.
- **Taken**: ahead (`closing_half_ahead`), in the one ranking; two closing halves keep the list's order.
- **Rejected**: the runner starting it as the build half ends (527 T09's reason: a second order beside the ranking); ahead for an unlisted
  task too, which nobody put first.
- **Reopens**: a task put first that waits for a tree behind closing halves alone.

## One ranking a sweep, and one reading of the logs a command (2026-12-25, S1751, S1768)

- **Weighed**: a ranking for each pick of the runner's sweep, against one for the whole sweep; and each part of `make builder-next` reading
  the lane's and the pool's logs for itself, against one reading shared.
- **Taken**: the sweep's first ranking serves its later picks, made again where work moved and past 60 s (S1751); one reading a command
  (S1768). The order is `one_ranking`'s, unchanged.
- **Measurements**: S1768's plan section. `make builder-next` took 126 s of processor before S1751's first mend. With all of S1751 in it took 11 to
  20 s wall at a load of 45 to 52, a trial build's wrapper and the sampler included; with S1768 4.8 to 7.1 s at a load of 33 to 45, the
  wrapper included, so an estimated 3 to 5 s on a kept build.
  `make builder-brief` by hand took 76 s of processor on the kept build of that evening, which held neither, and with both 5.0 to 10.2 s wall at a load of
  17 to 30, the wrapper included.
- **Rejected**: a reading kept between runs: `docs/process/audits/declined-pool-idle-ranking-parts.md` declined it for the Stop.
- **Reopens**: `make builder-next` past 5 s on a kept build that holds S1768, which S1790 times.
