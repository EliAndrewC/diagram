---
kind: declined
title: the pool-idle Stop's ranking keyed finer - the lane's housekeeping lines left out of its print, or kept in parts
for: the options 477 T339's task line named for the Stops whose inputs moved - a print (or a generation counter its writers bump) that passes over the lane runner's housekeeping lines, and a ranking of parts each kept by its own inputs
measured: 2026-12-10
measurement: 477 T339: of 258 consecutive coordinator Stop pairs (2026-12-09 12:00-24:00Z) 84 saw no input class move, 87 with the lane's housekeeping lines left out; the pool log or a ref moved in 155; a fresh ranking 1.93-5.71 s (median 3.24, test profile, load 31-41) spread over six reads of 0.2-0.8 s, every one but open_unqueued fed by the pool's held trees or a ref (docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-10/477-t339-pool-idle-miss/results.md)
command: the probe and the pair count described in docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-10/477-t339-pool-idle-miss/results.md
falsifier: a day whose Stop pairs show the pool log and the refs still while the lane log moves (housekeeping lines a larger share of the misses), or one ranking step grown to most of a fresh ranking with inputs that move on few Stops
threshold: a lever serving under a tenth more of the day's Stops, or cutting under a quarter of a miss, is not built (GUESS)
cost: none: not built
last-audited: 2026-12-10
cadence-days: 30
---

Declined 2026-12-10 (`docs/process/process-decisions.md`, "Declined so far"). Leaving the housekeeping lines out serves 3 more
Stop pairs of 258. Kept in parts, the steps that read the pool or a ref rank afresh on 60% of Stops; the one step that reads
neither, `open_unqueued`, is 0.2-0.8 s of the ranking. A generation counter bumped by every writer moves on the same writes the
print already stats, so it serves no more Stops. What is left is structural: the ranking reads what moves on most Stops, and
the choice between restating the bar for this rule and taking the ranking off the Stop's path is filed as its own task.
