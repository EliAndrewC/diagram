# EXPENSIVE_RUN_NOT_REPEATED: an expensive measurement is not repeated with nothing changed

## The decision

A second full gate with no engine edit and no commit between is refused once, and so is a full gate within `MEASURE_CADENCE_S` of the tree's last green one; the cheap loop is never blocked. The escape is `MEASURE_OK` with a reason. The row quotes the GM (2026-08-28, 2026-10-08), but no record of his words was found for it, so its label is `CONVENTION`.

## Its guards

| rule | mechanism |
|---|---|
| a repeated EXPENSIVE MEASUREMENT with nothing changed between (GM 2026-08-28: *"that seems really inefficient since you know what lines need to be covered"* - one feature spent about an hour on 20 measurements, almost all redundant): the SECOND `make done FULL=1` in a row with no engine edit and no commit is refused, and the FIRST carries the reminder, so a session is told before it is ever refused. The cheap loop is never blocked; an engine edit or a commit resets it; escape `MEASURE_OK` with a reason. THE CADENCE RULE (GM 2026-10-08, feature 328: a session gated after every small wave, edits and commits resetting the streak each time - *"batch your lengthy tests rather than running them for every pool after every round of changes"*): a `make done` within `MEASURE_CADENCE_S` (3 h) of the tree's last GREEN gate in its run log is refused once, with the quick loop and the batch named; a run after a red goes through, nothing resets it. (Its reminder of a `make perf` outside a pair's legs, feature 328, went with that target, and `make test-full` with pytest: feature 449 T225.) | the measure-hooks guard, [`rust/guard/run_state/src/guards/measure_hooks.rs`](../../../rust/guard/run_state/src/guards/measure_hooks.rs); `tests/hooks/test-measure-hooks.sh` (46 cases, the cadence rule's proved red without it, including the cheap loop staying free and a log that cannot be written not taking the guard down) |
