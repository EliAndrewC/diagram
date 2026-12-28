## A pass with no Stop to record it (2026-12-16, 477 T633)

- **Weighed**: with the pool-idle Stop's per-turn demand retired (`POOL_TREES_KEPT_BUSY`'s history, 477 T633), its
  final-message `SCHED_OK:` line, the one writer of a kept pass, kept as an escape no turn needs, or dropped from the card.
- **Taken**: dropped; `one_ranking` names the watchdog's pick wake in the Stop's place, and `pass_kept` reads a recorded pass
  only, one already kept standing to its end. Answers RN-198 with `pass_kept`.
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
  Answers RN-030 with `first_at_every_wait`. Answers RN-239 with `first_at_every_wait`.
- **Rejected**: every name on the list, over a hundred: a class everyone is in puts nobody first; the 8 is a GUESS. A compile class of its
  own: 30 of 494 waits had another build to pass (`measurements/2026-12-23/511-t22-priority-scripts/results.md`).
- **Weighed**: a filing whose title alone is tested for his words, against one that must say. 502 T26 was filed from words of his that hoped
  for it as a high priority (511 request.md), on a line that neither quoted nor named him.
- **Taken**: `priority_asked`. Answers RN-239 with `priority_asked`.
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
  Answers RN-256 with `ruled_priority_given_unasked`.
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
  (S1768), which the lane's step before the ranking shares unless it wrote to the logs (S1810, 2026-12-26; figures in
  `docs/process/audits/ranking-asks-refs-once.md`). The order is `one_ranking`'s, unchanged.
- **Measurements**: `make builder-next` took 126 s of processor before S1751. On the kept build that holds both, at a load of 22 to 28, a
  median 4.0 s wall, and `make builder-brief` by hand 4.1 s; one run of five of each passed 5 s (S1790, 2026-12-25, `time`).
- **Rejected**: a reading kept between runs: `docs/process/audits/declined-pool-idle-ranking-parts.md` declined it for the Stop.
- **Reopens**: a median `make builder-next` past 5 s on a kept build at such a load.

## A moved task's class, read by one reader (2026-12-26, S1223)

- **Weighed**: a further attempt after 461 T222 and 489 T05, not enough because a plain bug: each taught one of two readers one more form
  of a moved task's old reference. The move's words added to the `[perf]` reader's pattern, against one reader for all the class tags.
- **Taken**: one reader, `l7r_records::features::line_tags`, which passes over the reference in either form and wherever it stands among the
  tags, since a task's own file is read with its fields first. `rank_order` is unchanged.
- **Rejected**: the pattern widened alone: the next form of a line would again reach one reader and not the other.
- **Reopens**: a moved task found ranked below its class.

## A fix whose steps say "measure first" is no measurement (2026-12-26, S1339)

- **Weighed**: the kind tag settling the whole reading of a line as a measurement, or only the words `measure first` and `first measure`,
  which were looked for anywhere in it.
- **Taken**: those words alone, in the one reader, `l7r_lane_facts::builder_brief::measurement`: a line with a kind tag is not a measurement
  for holding them. `rank_order` is unchanged.
- **Rejected**: the tag settling an opening `measure` too: a measurement carries the kind of the change it leads to, so it would be ranked
  and briefed as a fix.
- **Measurements**: of 2,373 archived task lines with a kind tag, 8 hold the words, each as a first step of other work; 15 open on
  `measure`, 12 of them tagged `local`, `speed` or `mechanism` (2026-12-26, `git grep` of the box lines under `specs/`, each match read).
- **Reopens**: a measurement tagged with a kind that is briefed as a fix because only those words said what it was.

## Designated work in the ranking's own order (2026-12-27, 531 T01, `rank_order`)

- **Weighed**: the members of `make designate` handed out in the order named, as `make pool-run` does, against the ranking's.
- **Rejected**: the order named: the GM settled that priorities still set the order within the set.
- **Taken**: `rank_order` orders them, `make prioritize`'s names first; what `LAST=` named waits until no other member is left to do but a held
  one and what waits on it. Which tasks are in is `POOL_TREES_KEPT_BUSY.designated_only`'s, since this decision is of the order alone (528 T51).
- **Reopens**: a last one handed out while another member could still be done, or kept waiting by a held one.

## 2026-12-27: the policy's file is TOML and holds no class (503 T70)

- **Weighed**: his three classes written in the file as they stood, or left out, since the default ranks them so.
- **Taken**: left out: `policy_record` holds what differs from the default, a table a class. His words for each class, and for ranking
  `perf` by its benefit, are in `F503/rulings-2026-12-27.md`; the order is unchanged.
- **Reopens**: his word for another order, which names every class in the file.

## Tasks the session starts by name: held to the pick, or to a reason (2026-12-27, S2203, `departure_refused`)

- **Weighed**: each task of `make builders-start` ranked, with a `SCHED_OK` for each, or one `REASON=` for the ask.
- **Rejected**: ranked: the pick moves with each start, so the session's script read each refusal and wrote the pick it named into the
  next try, a ground no one had thought about.
- **Taken**: a further attempt after 511 T23, not enough because its escape is written for one start, and a set of twelve was answered by a
  script: one reason for the ask, kept with its tasks in the lane's log as a `run-named` move.
- **Reopens**: work the GM named critical left waiting while tasks so started ran; once (a GUESS).

## What the GM called out goes first by itself (2026-12-28, S2287, `priority_asked`, `rank_order`)

- **Weighed**: a further attempt after 511 T22, 528 T73, 501 T23, 511 T23 and S2203, not enough because each rule was too loose or not enforced: the first refused
  `no` only where the quoted words call the task a priority, nothing refused an untagged task under the second, and the third put his named
  first behind blocking work for `first` features alone; the last two guard a start against
  passing the pick, and a task never put first is no pick. This takes out the part of 491 T01's and 477 T626's order that stood a priority
  ahead of `[blocking]`. The GM, 2026-12-28 (S2287's title): what he noticed enough to call out goes to the front, but for a showstopper.
- **Taken**: `priority_asked` refuses `no` for any quoted words or named message of his of the last 7 days, and `make queue` names what stands
  behind. `rank_order` puts `[blocking]` work before the priority's names, which stood before it, under a run list too, as the GM ruled on
  2026-12-21 (501's request).
- **Rejected**: every citation of his with a date (`the GM, 2026-12-25`): it mostly names a ruling the work rests on. A place given by the
  tool without asking: it cannot tell what he put off. `[detection]` before the names too: he excepted showstoppers alone.
- **Reopens**: a task he called out found behind other work with no word of his that puts it off.
