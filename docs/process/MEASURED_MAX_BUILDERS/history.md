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

## 2026-12-17: the count no longer holds a Stop (477 T633)

- **Weighed**: the coordinating session's Stop, held while fewer trees than the count were in use, against leaving a free tree to the
  lane's runner and the watchdog.
- **Taken**: `filled_to_count` keeps the count as target and limit; no Stop is held for it. What fills a tree is
  `POOL_TREES_KEPT_BUSY`'s `idle_pick` and `wake_elsewhere`.
- **Rejected**: the held Stop, for the figures in `docs/process/POOL_TREES_KEPT_BUSY/history.md`'s entry on 477 T633.
- **Reopens**: as that entry says.

## 2026-12-19: builders that compile nothing have their own count (497 T07, 497 T09)

- **Weighed**: the GM's proposal of 2026-12-19 (497 T07; `specs/497-lane-builder-followups-6/request.md`): the builder count was held
  down by the memory and CPU of Rust builds, which a documents task never runs.
- **Taken**: `light_counted_apart`, at none until nothing could build in such a tree (497 T07), then at two (497 T09).
- **Rejected**: one count of 6 for every kind of task, where a full set of Rust builders holds a documents task back.
- **Reopens**: Rust builds wait longer for a build slot with the light builders at work than before them.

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

## 2026-12-24: the decision in the new layout (523 T08)

- **Weighed**: which of the old decision's guard row is this decision's: the count, or also the queue, the pick, the escapes and the lane's hold.
- **Taken**: the count's four rules here; the rest stands with the owners the card names. Two behaviors of the count that no decision
  records, the handout's refusal at the builder count and the sampler's steps, are left to 523 T94, which rules on their owner.
- **Rejected**: writing those two as rules here: a conversion captures recorded rules and settles no owner.
- **Reopens**: 523 T94 gives either behavior to this decision.
- **Measurements**:
  - `measurements/results/2026-12-24T12-41-55Z/`: 2026-12-23T01:03Z to 2026-12-24T12:41Z, the recorded count at 5 when it ended. Hand-ins an hour 14.16 at
    five trees held, 14.96 at six, 10.48 at seven and 7.78 at nine; memory peaked at 74%, 87%, 93% and 95% of the 10 GiB cap.
