---
kind: adopted
title: a SCHED_OK set-aside lapses after a bound, and builder-next lists the old ones
for: work a SCHED_OK set aside is offered again once its reason has ended, not hours later by hand - each set-aside outliving its reason idles a pool tree the pick could have used
measured: unmeasured
first-audit: over a week of the pool log and sched-pass.json, each lapse that named a pick again (the Stop's forced turn) against the passes whose pick was briefed within an hour of lapsing, and the time a pick sat set aside after its brief could run (477 T193's ~12 h the before figure)
measurement: none yet; the before figure is 477 T193, T197 and T206, set aside at 15:07Z, 16:03Z and 18:12Z on 2026-12-08 and passed over until the session cleared them by make pool-hold CLEAR=1 at ~03:30Z on 2026-12-09
command: make builder-next (its "set aside by a SCHED_OK over an hour" lines); make pool-hold (the passes kept); grep '"take"' <git common dir>/builder-pool.log for when a lapsed pick was taken
falsifier: lapses that name a pick again only for the session to set it aside once more on the same ground (a forced turn each, the cost 468 T163 removed) outnumbering the picks a lapse frees for a brief
threshold: more than 3 re-set-asides on the same ground per pick freed, over a week (GUESS)
cost: a Stop's forced turn for each lapse whose reason still stands; one line of make builder-next per pass kept over an hour
last-audited: never
cadence-days: 30
covers: LAPSE_SECS
covers: STALE_SECS
---

477 T240. `LAPSE_SECS` is 4 hours (GUESS, `PROCESS: GUESS` in the code): longer than a builder's usual task, so a pass on a job in flight is seldom named
again before that job ends, and a third of the ~12 hours 477 T193 sat. `STALE_SECS` is the task line's own hour: a pass kept that
long is listed by `make builder-next` whatever its pick, so a session sees it before the bound. A pass whose line names a held pool
tree, or a task one holds, also ends when that tree frees (`builder_queue::remember::Waits`), with no wait for the bound. Weighed
and not built: reading other reasons (the sampler's count, an arbiter's ruling) from the free text of the line, which would be
guessing; those end at the bound.
