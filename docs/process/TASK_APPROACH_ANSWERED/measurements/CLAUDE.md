- What triggers owed, by kind and part, and the stamp of the last: `approach-owed.json`, counted by the last run's `count.sh`. A row is
  kept once answered, so the count is of all that was ever owed, less what was withdrawn.
- The gate's own verb, by month and outcome, and the headings written in `specs/`: the same script. The refusals `make tick` and
  `make decide` print are in no log, so how often a task was held is not known.
- The owings withdrawn: the `approach-withdraw` rows of `make guard-log GUARD=plan-gate`.
