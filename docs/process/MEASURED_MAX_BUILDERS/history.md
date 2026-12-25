## 2026-11-26: the counts the measurements support are approved beforehand (451)

- **Weighed**: asking the GM for each count and arrangement of builders, against setting what the measurements support unasked.
- **Taken**: unasked, in `count_recorded`, on the GM's words of that day (`specs/503-top-level-tidy/rulings-2026-11-26/part-2.md`,
  "The parallel builders the measurements support are pre-approved (2026-11-26)").
- **Rejected**: asking each time: the session had held an arrangement to be outside the approval, and the GM said it was not.
- **Reopens**: the GM asks to rule on a count himself.

## 2026-11-27: the default goes from three to four (461, commit a3d89dce7a)

- **Weighed**: three, the warm trees the session had run by hand, against four, which it had run by an environment variable for two
  days: memory peaked at 59% of 10 GiB at four and 31% at three, and none ran out.
- **Taken**: four as an interim default, `count_recorded`'s, a GUESS: the reading is of resources and says nothing of throughput, which
  integration bounded that night.
- **Rejected**: staying at three until three, four and five are compared. Why the default moved before that comparison is unexplained:
  the commit says only that four had fit the machine's memory and CPU, and calls it interim until 461 T35 sets the figure.
- **Reopens**: 461 T35's comparison settles another figure.

## 2026-11-28: three, four or five builders (461 T35)

- **Weighed**: whether a fifth builder lands more now that the lane integrates the work, read from what was already recorded.
- **Taken**: four stands and five runs on trial. The record held too few hours at five to settle it.
- **Rejected**: five as settled, on twelve minutes of record; and four as the limit, since nothing recorded says the machine carries no more.
- **Reopens**: a trial at five meets a threshold of the record's section 7, or lands more than four did.
- **Measurements**:
  - `measurements/2026-11-28/t35-builders/`: memory, stalls and hand-ins by trees held.

## 2026-11-29: one recorded count in place of two variables (461 T161)

- **Weighed**: two environment variables, one read by the gate and one by the hooks, which a running session cannot raise for its hooks.
- **Taken**: `count_recorded`, for the reason `why.md` gives; the pool's cap and the count kept filled read the same record.
- **Rejected**: the variables alone: at five trees the hooks kept to four and the sweep kept four trees' caches.
- **Reopens**: a reader of the count is found that does not read the record.

## 2026-11-30: the count kept filled is lowered to the sampler's step, the cap is not (461 T231, commit b384bac6d4)

- **Weighed**: filling to the recorded count, which the session lowered by hand when another container was busy, against filling to a
  count the sampler steps down and back up; and the pool's cap on the recorded count against the stepped one.
- **Taken**: `filled_to_count` fills to the stepped count, read only while its sampler lives and never past the recorded count, and
  `cap_follows_count` stays on the recorded count, for the reasons `why.md` gives.
- **Rejected**: the sampler changing the recorded count itself: a commit in the clone at each step, and the ceiling lost. The cap on
  the stepped count: a step would evict warm trees, whose first cold checks took 166 to 198 s, for a step of about ten minutes.
- **Reopens**: of the last 50 landed tasks (a GUESS), those built while the count was stepped down are no smaller a share held up by
  memory or a build wait than those built at the recorded count.

## 2026-12-02: the build-slot waits' line goes from 3 to 6 minutes a tree-hour (470 T65, commit 5716f7d440)

- **Weighed**: the line of 3 minutes that stood, against 6, a builder waiting a tenth of its time; or another reading.
- **Rejected**: 3: with two trees held the reading's median was 3.9, over the line in 54% of 615 samples of 2026-12-02, 00:00 to 13:38Z
  (470 T65's task line), so the count was held at two.
- **Rejected**: counting the waits other builders caused alone: the sampler cannot see a hold still running. A line of 6.7, or no step
  down on this reading: 6 keeps a guard on a day the slots are full (the commit's message).
- **Taken**: 6, a GUESS, in `stepped_by_sampler`. Replayed on 2026-12-02 the mean count goes from 2.34 to 2.94 (the commit's subject).
- **Reopens**: the count held at its floor by this reading again.

## 2026-12-02: the stepped count bounds the trees held, at the handout (470 T66)

- **Weighed**: where a stepped count is enforced: at the handout, at each build, or by the pool's cap. Nothing held a handout to it:
  of 478 takes of 2026-12-01 and 12-02, 325 found the trees held at or past the count, and at a count of 2 the pool held 3.90.
- **Taken**: `refused_at_count`, an owed repair passing. Replayed over those takes, the trees held at a count of 2 come to 2.13.
- **Rejected**: a bound on builds running: the build slots bound them already, and a gate inside a run would hold a builder mid-task.
  The cap lowered with the step: it refuses only trees not yet made. Briefs on `SCHED_OK` let past: they were 137 of the 325, and
  that escape departs from the policy's pick, not from the count.
- **Reopens**: of the last 50 landed tasks (a GUESS), a lane repair among them waited on the count.

## 2026-12-02: each step down is owed back to the reading that took it (470 T61, T62)

- **Weighed**: a step up only once every reading is calm, against one also where the reading that took the step has cleared.
- **Taken**: both, in `stepped_by_sampler`, for the reason `why.md` gives.
- **Rejected**: the all-calm step up alone: the readings are seldom calm together, and a step could stand for good.
- **Reopens**: of the last 50 landed tasks (a GUESS), any was built while a step was still owed to a reading that had cleared, no other
  reading holding the count down.

## 2026-12-04: a new count is judged on the tasks landed alone (470 T106)

- **Weighed**: a fifth builder judged on tasks landed an hour alone, or on that beside memory, build-slot waits and step-downs, as
  the count of four had been held by a bar on peak memory.
- **Taken**: the tasks landed alone, in `count_recorded`, on the GM's words of that day (`specs/503-top-level-tidy/rulings-2026-12-04.md`,
  "The 5-builder trial, judged on task throughput alone (2026-12-04)"). `why.md` has the reason.
- **Rejected**: the other readings as votes: a trial could show more tasks landed and still end at the old count.
- **Reopens**: a count that landed more tasks an hour is measured to cost more later, in repairs or lost work, than it gained.

## 2026-12-04: two readings may be reported and step nothing (470 T106, T119)

- **Weighed**: whether the build-slot waits and the host's io go on stepping the count, for a trial of five builders judged on task
  throughput alone, and after the host's io was measured against the builders' check and task times.
- **Taken**: a knob for each, `slot-wait-report-only` and `host-io-report-only`, in `stepped_by_sampler`; both are off by default.
- **Rejected**: the host's io line kept for all: over 43.5 hours the io was mostly this container's own, no builder was slower over the
  line, and the step-downs sampled did not lower it.
- **Reopens**: builders' checks or tasks are measured slower while the host's io is high, or a step down is measured to lower it.

## 2026-12-05: the host's io is reported and steps nothing (470 T119)

- **Weighed**: the count, held at 2 by the host's io, against the GM's ask of that day that the line be shown a real and important
  number (`specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`, "The host's io is reported, not deciding; its owed steps given back (2026-12-05)").
- **Taken**: the knob `host-io-report-only` set on, and in `stepped_by_sampler` a reading that tells nothing of the builders' speed only
  reported, its owed steps given back.
- **Rejected**: a higher line: no level of the reading went with a slower builder, so any line would be a GUESS standing in for one.
- **Reopens**: as the entry above on the two readings says.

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
- **Rejected**: one count of 6 for every kind of task, where a full set of Rust builders holds a documents task back.
- **Reopens**: Rust builds wait longer for a build slot with the light builders at work than before them.

## 2026-12-19: what passes a full count (468 T219, 485 T129, 477 T643, 497 T07)

- **Weighed**: which handouts beside an owed repair (470 T66) take a tree at a full count: the lane's runner's own brief (468 T219, the
  GM, 2026-12-05), a close-out's fix round (485 T129), the task that builds its feature's open tooling fix (477 T643); and which of
  them pass the light builders' count (497 T07).
- **Taken**: all three pass the builder count, in `refused_at_count`. An owed repair, the tooling fix's task and the close-out's round pass
  the light count too, in `light_counted_apart`; the runner's own brief does not. `why.md` has the reasons.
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
  found and mended.
- **Rejected**: the kill as an exception because it ends work under way: the one of that morning cost 30 seconds and no builder, and
  the same load had shown three faults.
- **Reopens**: kills by the memory guard are measured to cost more landed tasks than the higher count adds.

## 2026-12-24: a count is raised several builders at once (RN-254, narrowed by RN-255)

- **Weighed**: a lowered count raised one builder at a time, twenty minutes apart, against a return in one change to what the machine
  had carried; and a limit never to be reached, against one reached now and then. After a morning short of memory the session held 4
  builders, against 9 the day before, with 4 GB to spare.
- **Taken**: `raised_quickly`, on the GM's words of that day (`specs/524-lane-builder-followups-15/request.md`, "2026-12-24: limits are
  raised quickly and backed off, a limit never hit being a fault too (RN-254)").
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
  count itself. `idle_pick` points here.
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
