Three commands, their output kept whole in the run's directory:

- `make tiers`: the lines of `builders`, `builders-light` and `tree-spare`, each with its value, who set it and why.
- `make sampler-report SINCE=<UTC>`: a row for each number of trees held, with memory, stalls, hand-ins an hour and slot waits.
  Read the hand-ins an hour against the memory's peak: a higher count that lands no more is too high. One that
  meets the memory cap is not for that alone: find what grew.
- `make pool-count SINCE=<UTC>`: the trees held at each count in force, against `filled_to_count`.

Limits: the sampler's rows leave out the light builders' trees and count the lane's repairs' and fix-ups'; `make pool-count` counts
both. So a tree held above the count does not by itself show the rule broken. The rows are hours of a changing day, not a trial: the
tasks and the load differ from row to row.
