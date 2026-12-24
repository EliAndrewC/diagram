## 2026-12-24: the card states what was decided, and the guard's wider refusal is a fault (522 T72)

- **Weighed**: the guard refuses a `pkill -P $$`, which cannot reach a runner. Either `kill_refused` is written as the guard behaves,
  or as it was decided, a kill reaching a live runner.
- **Taken**: as it was decided. The guard's difference is a fault, filed as 523 T67.
- **Rejected**: keeping the builder-tree half of the old guard table's row here: 490 T81 gave it to `BUILDER_TREES_FROM_POOL`.
- **Reopens**: once 523 T67 has landed, more than 1 refusal (a GUESS) of a kill that could not have reached a runner or its gate, in the
  span of the last 50 landed tasks.
- **Measurements**:
  - `results/2026-12-24T11-50-00Z/` - the guard log's refusals under this decision: 2, both `pkill -P $$`; no escape used.

## 2026-12-22: a pattern reaching the runner's gate is refused too (501 T77)

- **Weighed**: `kill_refused` guarded the runner and not the gate under it. At 05:23:29Z that day a research session's
  `pkill -f 'wages\?|paid|pay|fee|earn'`, meant for its own job, matched the text of lane-648's `make hooks-test` recipe and ended its
  shell, so five red suites were in no list its fix-up read.
- **Taken**: `gate_pattern`, for a pattern alone; `why.md` says why a pid passes.
- **Reopens**: a gate ended by a kill the rule passes.

## 2026-12-21: a runner is known by any of the gate's programs (501 T45)

- **Weighed**: the runner known by the program name `l7r-gate` alone, or by the names of the gate's area programs as well.
- **Taken**: all of them, in `kill_refused`: a comparison with `l7r-gate` alone took a runner started by `l7r-gate-lane` for none.
- **Reopens**: a runner started by a program of another name.

## 2026-12-20: the command ends the one runner named (497 T86)

- **Weighed**: one command stopped both runners, so ending validation's batch threw away promotion's check-3369 after 23 minutes. The GM
  asked that day why it did (his question stands in 497 T86's line). Either both still end, or the caller names one.
- **Taken**: `stopped_by_command` acts on the runner `TIER=` names, and `tier_named` asks for it under `NOW=1`.
- **Rejected**: asking for the runner without `NOW=1` too: each runner then ends after what it has in flight, and nothing is lost.
- **Reopens**: the two runners made one process.

## 2026-11-30: a hand kill of a runner is refused, and a TERM ends its group (464 T89)

- **Weighed**: the session's `kill 1387051` of the lane's runner at 01:27Z left its `make land` gate running in the lane's tree. Either
  a guard refuses such a kill, naming `make lane-stop NOW=1`, or the runner ends its own group on a TERM.
- **Taken**: both, `kill_refused` and `term_ends_group`, for both runners. The refusal is a rule of the builder-pool guard, since the
  lane's tree is a pool tree. No ruling of the GM's is behind it: its label is `CONVENTION`.
- **Rejected**: a guard of its own, which would need a registration of its own.
- **Reopens**: a runner whose gate can no longer outlive it.
