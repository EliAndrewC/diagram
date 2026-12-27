## 2026-12-16: memory steps the count only under a lowered limit (477 T631; 489 T76, 2026-12-18)

- **Weighed**: a step down while the memory in use leaves no room for a compile, against none, and what a lowered memory limit asks.
- **Taken**: none at the 10 GiB every count was measured at, and steps under a lower limit, in `stepped_by_sampler`.
- **Rejected**: the step on memory in use at the whole limit: a builder held adds 0.10 GiB on the mean, while a reading's next five
  minutes rose by up to 6.02 GiB, so no line on it bounds anything.
- **Reopens**: the memory guard kills a process at the whole limit with the build slots within their number.

## 2026-12-17: the count no longer holds a Stop (477 T633)

- **Weighed**: the coordinating session's Stop, held while fewer trees than the count were in use, against leaving a free tree to the
  lane's runner and the watchdog.
- **Taken**: `filled_to_count` keeps the count as target and limit; no Stop is held for it, on the GM's ruling of 2026-12-16 (feature
  477's `request.md`, "the per-turn scheduler demand"). The Stop's exemptions and its escape `POOL_IDLE_OK` went with it. What fills a
  tree is `POOL_TREES_KEPT_BUSY`'s `idle_pick` and `wake_elsewhere`.
- **Rejected**: the held Stop, for the figures in `docs/process/POOL_TREES_KEPT_BUSY/history.md`'s entry on 477 T633.
- **Reopens**: as that entry says.

## 2026-12-19: builders that compile nothing have their own count (497 T07, 497 T09)

- **Weighed**: the GM's proposal of 2026-12-19 (497 T07; `specs/497-lane-builder-followups-6/request.md`): the builder count was held
  down by the memory and CPU of Rust builds, which a documents task never runs.
- **Taken**: `light_counted_apart`, at none until nothing could build in such a tree (497 T07), then at two (497 T09).
  Answers RN-218 with `light_counted_apart`. Answers RN-237 with `light_counted_apart`.
- **Rejected**: one count of 6 for every kind of task, where a full set of Rust builders holds a documents task back.
- **Reopens**: Rust builds wait longer for a build slot with the light builders at work than before them.

## 2026-12-19: what passes a full count (468 T219, 485 T129, 477 T643, 497 T07)

- **Weighed**: which handouts beside an owed repair (470 T66) take a tree at a full count: the lane's runner's own brief (468 T219, the
  GM, 2026-12-05), a close-out's fix round (485 T129), the task that builds its feature's open tooling fix (477 T643); and which of
  them pass the light builders' count (497 T07).
- **Taken**: all three pass the builder count, in `refused_at_count`. An owed repair, the tooling fix's task and the close-out's round pass
  the light count too, in `light_counted_apart`; the runner's own brief does not. `why.md` has the reasons.
  Answers RN-200 with `refused_at_count`.
- **Rejected**: each held to the count. A fix's own task got no tree while the trees were held by builders whose hand-ins waited on that
  fix, and one repair was briefed three times to no end (477 T643); each of 485 T66's three fix rounds cost the main session a resume (485 T129).
- **Rejected**: the runner's own brief let past the light count: nothing else bounds the light set.
- **Reopens**: of the last 50 landed tasks (a GUESS), over 5 waited for a build slot longer than they built, with trees held past the
  count by one of these.

## 2026-12-20: the process slots' line goes from half the limit to 0.7 (499 T09, built by 499 T11)

- **Weighed**: a step down at half the container's process limit, 1,024 of 2,048, against one at 0.7.
- **Taken**: 0.7, in `stepped_by_sampler`: over 44,408 samples the peak was 1,261 and the largest rise between two samples 548, which still
  fits above the line.
- **Rejected**: half: the three steps it took on 2026-12-20 each answered a burst gone within a minute, and each cost a builder for ten.
- **Reopens**: a fork fails on the limit (`pids.events`' `max` rises), a sample passes the line and the count holds there, or a rise between
  two samples passes 614.
- **Measurements**:
  - `measurements/2026-12-20/499-t09-pids-line/`: processes by trees held, 2026-12-15 to 2026-12-20.

## 2026-12-21: the pool's cap is the count plus spare trees (499 T89)

- **Weighed**: a cap equal to the count, against the GM's count plus three, room for two repairs and a fix-up beside every builder.
- **Taken**: `cap_follows_count`, the spare trees added to it by `BUILDER_TREES_FROM_POOL`'s `shed_past_count`.
- **Rejected**: the cap at the count alone: one repair tree was dropped and made cold four times in a day, 14 to 30 minutes of
  compiling each.
- **Reopens**: the build caches no longer fit the disk.

## 2026-12-21: a measurement takes a light tree (501 T23)

- **Weighed**: a measurement told by its kind tag, as 497 T07 left it, against every measurement being light, as the GM ruled on
  2026-12-21 (501 T23; `specs/501-lane-builder-followups-8/request/01-2026-12-19-a-feature-at-its-task-cap-is.md`), since neither a
  measurement nor a documents task needs a compiler.
- **Taken**: every measurement is light, in `light_counted_apart`, for the reason `why.md` gives.
- **Rejected**: the kind tag deciding: a measurement filed `speed/` would be kept off the light trees and contend for the Rust builders.
- **Reopens**: 501 T65 makes which tasks take a light tree a setting.

## 2026-12-23: no environment variable stands over the record (511 T23)

- **Weighed**: the variables kept as an override, against the record alone; the light count had been a variable only.
- **Taken**: `count_recorded` reads the record alone, and `light_counted_apart` has the setting `builders-light`.
- **Rejected**: the override: a launcher raised both variables in its own shell and started builders past the recorded count.
- **Reopens**: a program must run at a count the record cannot give it.

## 2026-12-23: a step up goes the whole way (501 T67)

- **Weighed**: one builder a gap, up as down, against the whole way once the cause has cleared. In the night of
  2026-12-21 (Eastern) the count took 51 minutes from 3 to 8, 03:08Z to 03:59Z on 2026-12-22, with every reading calm (501 T67's plan
  section, from the lane's log).
- **Taken**: the whole way, in `stepped_by_sampler`; the knob `step-up-builders` bounds one climb where it is not 0.
- **Rejected**: one builder a gap, which held places empty through that climb, though the recorded count was raised by hand on the way.
- **Reopens**: a climb of two or more is undone by a step down on the same reading within twenty minutes, twice over the last 50
  landed tasks (a GUESS).

## 2026-12-24: the decision in the new layout (523 T08)

- **Weighed**: which of the old decision's guard row is this decision's: the count, or also the queue, the pick, the escapes and the lane's hold.
- **Taken**: the count's four rules here; the rest stands with the owners the card names. Two behaviors of the count that no decision
  records, the handout's refusal at the builder count and the sampler's steps, are left to 523 T94, which rules on their owner.
  Answers RN-017 with `count_recorded`. Answers RN-072 with `count_recorded`. Answers RN-102 with `count_recorded`.
  Answers RN-125 with `count_recorded`. Answers RN-153 with `count_recorded`. Answers RN-154 with `count_recorded`.
- **Rejected**: writing those two as rules here: a conversion captures recorded rules and settles no owner.
- **Reopens**: 523 T94 gives either behavior to this decision.
- **Measurements**:
  - `measurements/results/2026-12-24T12-41-55Z/`: 2026-12-23T01:03Z to 2026-12-24T12:41Z, the recorded count at 5 when it ended. Hand-ins an hour 14.16 at
    five trees held, 14.96 at six, 10.48 at seven and 7.78 at nine; memory peaked at 74%, 87%, 93% and 95% of the 10 GiB cap.

## 2026-12-24: the sampler's steps and the handout's refusal are this decision's (523 T94)

- **Weighed**: whose the two behaviors are: this decision's, `POOL_TREES_KEPT_BUSY`'s, `BUILDER_TREES_FROM_POOL`'s, or an ident of their own.
- **Taken**: this decision, as `stepped_by_sampler` and `refused_at_count`. Both are weighed together with the count: a step is a
  change of the count for what the machine carries now, and the refusal is what makes the count a limit.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it keeps a free tree from standing idle, reads the refusal so as to offer no pick the handout would
  refuse, and would stand unchanged at another count or with no step. `BUILDER_TREES_FROM_POOL`: it says where a tree comes from and
  which are dropped, by the recorded count. An ident of their own: one here fits.
- **Reopens**: either behavior comes to rest on something other than what the machine carries.

## 2026-12-24: a kill by the memory guard sends no count back (527 T16)

- **Weighed**: `count_recorded`'s words that such a kill sends a new count back, written by 516 T80 from the bounds the session had set
  on the trial of five builders and not from the GM's words, against his note RN-255 of 2026-12-24
  (`specs/524-lane-builder-followups-15/request.md`, "2026-12-24: load that exposes a bug is kept on until the bug is found (RN-255)").
- **Taken**: the words come out of `count_recorded`, and a kill no longer reopens the decision: the count stays up while what grew is
  found and mended. Answers RN-255 with `count_recorded`. Answers RN-237 with `count_recorded`.
- **Rejected**: the kill as an exception because it ends work under way: the one of that morning cost 30 seconds and no builder, and
  the same load had shown three faults.
- **Reopens**: kills by the memory guard are measured to cost more landed tasks than the higher count adds.

## 2026-12-24: a count is raised several builders at once (RN-254, narrowed by RN-255)

- **Weighed**: a lowered count raised one builder at a time, twenty minutes apart, against a return in one change to what the machine
  had carried; and a limit never to be reached, against one reached now and then. After a morning short of memory the session held 4
  builders, against 9 the day before, with 4 GB to spare.
- **Taken**: `raised_quickly`, on the GM's words of that day (`specs/524-lane-builder-followups-15/request.md`, "2026-12-24: limits are
  raised quickly and backed off, a limit never hit being a fault too (RN-254)"). The rule stands since 530 T21 in `SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly`.
- **Rejected**: the slow climb: most of a day would pass under a count already known to fit.
- **Reopens**: a count gone back to in one change lands fewer of the last 50 landed tasks an hour than the lower one did (a GUESS).

## 2026-12-25: which held trees the count leaves out is this decision's (477 T698, 499 T81, 497 T08, T21 and T40, 501 T09; placed by 528 T59)

- **Weighed**: a held tree always counted, against one passed over once its builder has ended. On 2026-12-17 a tree held for finished
  work filled the last of 5 places while the task it waited on was refused a tree (477 T698); on 2026-12-21 another stood so for about an
  hour (501 T09).
- **Weighed**: a repair's tree counted where it was briefed by hand, against outside the count by either route. On 2026-12-21 one briefed
  by hand kept a sixth builder out for hours, and the GM said that repairs do not count (499 T81).
- **Weighed**: which decision states it: this one, or `POOL_TREES_KEPT_BUSY`, whose reasons for `idle_pick` named the trees left out though
  neither card did.
- **Taken**: `idle_hold_uncounted` and `repair_tree_uncounted`, here: what one place of the count is would be weighed again with the
  count itself. `idle_pick` points here. Answers RN-200 with `repair_tree_uncounted`.
- **Rejected**: a restart under review given its place away at once: a sixth builder started 31 seconds after such an end, and the resume
  would have made a seventh (497 T21).
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it says when a free tree is offered a task, and reads the count as this decision gives it.
- **Reopens**: a builder at work is read as ended, so that one more than the count is at work.

## The counts set by hand (2026-12-16 to 2026-12-24, no task: the `chore: tiers builders=` commits; placed by S88)

- **Weighed**: 2 to 9 builders. Six held over 5.8 hours stood at 7.26 GiB of 10 at the 95th percentile (8873d78772); eight slowed
  promotion's checks to 64-88 minutes from a median of 27, for 8% more hand-ins (f38be201e9); nine was too many for the memory (c760f2882f).
- **Rejected**: one more place for each tree held with no builder in it (583fb2308c, bdb9bd81d2): `idle_hold_uncounted` took its place.
- **Taken**: eight, by `raised_quickly`. The cuts after a kill are what `count_recorded` has since ruled out.
- **Reopens**: as the two entries of 2026-12-24 on a kill and on a quick raise say.

## 2026-12-25: the sampler's lines and waits are settings, three of them halved (499 T83)

- **Weighed**: the waits before a step up as they stood (ten minutes with no other container busy, twenty of calm host io, ten between
  steps), against half of each. On 2026-12-21 one reading of another container at 2.06 cores held the count at 4 of 6 for over 20 minutes.
- **Taken**: half of each, in `stepped_by_sampler`, on the GM's words of that day: "five minutes instead of 10 would be a good start". They
  and the other lines on the host's io and another container are settings, so the next change of one is no task.
- **Rejected**: the lines on the build-slot waits, the process slots and the memory as settings: nobody has asked to move one.
- **Reopens**: the count steps up and down again within minutes of a wait this short.

## 2026-12-25: another container's CPU line is measured at 4 cores (S168)

- **Weighed**: the line at 2 cores, a GUESS, against 1, 3, 4 and 5, on the GM's words of 2026-12-21: "please do the measurements and adjust
  the threshold".
- **Taken**: 4, for the setting `other-cpu-cores` that `stepped_by_sampler` reads. In the hours a container passed 2 cores the median build
  took 64 s against 77 s in the others, and the slot waits were 15.4 minutes a tree-hour against 15.5. No reading over 2 lasted past 70 s.
- **Rejected**: 2: ten of the fifteen steps it took on CPU answered 2.06 to 3.70 cores, less than a build uses.
- **Rejected**: 5 or more: the next step seen was at 5.73 cores, and nothing measured tells 4 from 5.
- **Reopens**: builds slow, or their slot waits rise, while another container reads 2 to 4 cores. Only 4 hours passed 2 cores.
- **Measurements**:
  - `measurements/2026-12-25/s168-other-cpu/`: other containers' CPU against our builds, 2026-12-16 to 2026-12-25.

## 2026-12-26: a stopped run-list builder keeps its place until its end is read (S1357)

- **Weighed**: on 2026-12-24 eight builders ran at a count of seven for 20 minutes. 491 T40 stopped at 09:16:15Z, 491 T48 was given a tree
  at 09:16:48 and T40 was briefed again in its own at 09:16:58 (the pool's log). Its dispatch's line carried a time 14 s before the tree was
  taken, so it was read as an earlier hold's.
- **Taken**: `idle_hold_uncounted` says it, and a dispatch is matched to its hold by task and tree.
- **Rejected**: the dispatch's line stamped as it is written: the lines already in the log would still be misread.
- **Reopens**: a tree stands counted with no builder in it after the runner's next sweep.

## 2026-12-26: a count is judged by the kinds of task, not the total alone (529 T10)

- **Weighed**: `count_recorded` as it stood, "judged on the tasks landed an hour alone". On the GM's words of 2026-12-25, about 1:25 PM ET: "it's not enough to look at tasks per hour"; where documentation starves the
  compilers, "we at least want to know that" (`F529/request.md`).
- **Taken**: `count_recorded` reads the same tasks by kind and points to the rule that holds for every setting. That no wait and no kill
  sends a count back stands.
- **Rejected**: the kinds and the squeeze told here again: the documentation, research and compiler places are judged the same way.
- **Reopens**: as `SETTING_CHANGED_WITHOUT_TASK/history.md`, the entry of the same day, says.

## 2026-12-26: the replay of the pool's log leaves out the trees the count does not bound (S1378)

- **Weighed**: a further attempt after 489 T72, 497 T07, 499 T81, 528 T59, not enough because nothing enforced the rule: each mended the
  status line or the handout, and `make pool-count`, older than either rule, cited neither. From 2026-12-23T00:00Z to 2026-12-24T12:40Z it
  read 340 of 413 takes at or past the count, and 11.97 trees held at a count of 9.
- **Taken**: it leaves out the trees that `light_counted_apart` and `repair_tree_uncounted` name, and prints how many. The same hours read 36
  of 155 takes, and 7.99 trees at 9.
- **Rejected**: a row of their own among the takes past the count: the count was never asked of them.
- **Rejected**: a tree whose builder ended left out too, as `idle_hold_uncounted` has it: the pool's log alone does not say whether that end
  stands.
- **Reopens**: `make pool-count` shows more trees held than the count, and the trees past it are of a kind the handout passes over.

## 2026-12-27: a cheaper compile reopens the count (530 T13)

- **Weighed**: the trigger as it stood, a higher count that lands no more, or a landing that changes what a compile costs named beside it. The
  counts of December were fitted before the crate splits, and nothing asked for them again after.
- **Taken**: the event named in `ident.json`, for `count_recorded` here and for `COMPILER_PLACES_SHARED.one_pool`. Answers RN-224 with
  `count_recorded`. The GM's words are in `F499/request.md`, "2026-12-21: re-measure the limits after a change in build efficiency (RN-224)".
- **Rejected**: a figure that would make it due by itself: none is measured, so an event waits for whoever lands the change.
- **Reopens**: a count found left as it was after such a landing.

## 2026-12-27: how fast the count is raised is said once, for every limit (530 T21)

- **Weighed**: a further attempt after 530 T10, not enough because a question was missing: it wrote `SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly` for
  every limit on how much runs at once, a day after `raised_quickly` here, and left this one standing. Both hold the GM's words of 2026-12-24, and nothing the first said is missing from the second.
- **Taken**: the general one. `raised_quickly` is taken out and `count_recorded` points to it, so the count is raised as before.
- **Rejected**: this one kept beside it: whoever changed one would have to know of the other.
- **Reopens**: the builder count needing a step that no other limit does.

## 2026-12-27: the host's io and the build-slot waits leave the rule, not only by a setting (503 T70)

- **Weighed**: a further attempt after 470 T65, 470 T106, 470 T119 and 499 T83, not enough because each moved the lines, kept them once out of
  use, or made them settings: the switches `host-io-report-only` and `slot-wait-report-only`, `on` since they were made, kept beside the lines they put out
  of use, or the code left with the one way they chose.
- **Taken**: the one way, in `stepped_by_sampler`: both readings are figures on a step's record and decide nothing. The two switches and the four
  `host-io-` lines are gone; why each was set is in `F503/rulings-2026-12-27.md`. A step an older record owes either is given back once all is calm.
- **Rejected**: the lines kept for a later trial. The host's io was measured, and no builder was slower over its line (470 T118). The build-slot waits
  were not: their trial (470 T106) has no recorded result, and they go because `count_recorded` has since ruled that no wait sends a count back.
- **Reopens**: a measurement in which either reading goes with fewer tasks landed an hour.
