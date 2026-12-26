# Conversion trial: BUILDER_TREES_FROM_POOL (490 T81), 2026-12-19

The builder's report: `/diagram/.git/l7r-reports/490-T81.md`. Sources: `/diagram/.git/l7r-handoffs/490-T81-sources.md`,
`/diagram/.git/l7r-close-out/490-T81-format*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-19T00:56:50Z to 2026-12-19T03:27:45Z = 150.9 min (builder brief 00:57:01Z; close-out workflow wf_9e6eda47-211 first agent 01:29:15Z;
a gap 02:10:36Z to 03:20:11Z of 69.6 min between the naming round's file step and its brief; last close-out agent 03:27Z).

## Tokens

The builder (transcript `~/.claude/projects/-diagram--worktrees-b4/855b62ce-7a6f-41cf-914d-ae9de1e6f97f.jsonl`, the one first prompt opening
"BUILDER-BRIEF 490 T81 "; no `subagents/agent-*.jsonl` carried one; one round, no fix round):
30 calls, 289,755 in / 6,438,975 cached / 42,032 out = 6,770,762.

Close-out dispatches (37 transcripts opening "CLOSE-OUT 490 T81 BUILDER_TREES_FROM_POOL"), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 27 | 72 | 239,140 | 736,813 | 29,968 | 1,005,921 |
| fix-reader (facts1) | 1 | 9 | 137,922 | 726,603 | 10,043 | 874,568 |
| verdict-apply | 3 | 17 | 74,282 | 260,736 | 8,393 | 343,411 |
| process-drift | 2 | 7 | 116,479 | 157,300 | 9,397 | 283,176 |
| process-format | 3 | 6 | 84,889 | 28,749 | 10,677 | 124,315 |
| round-arbiter | 1 | 5 | 36,505 | 122,580 | 2,771 | 161,856 |
| total | 37 | 116 | 689,217 | 2,032,781 | 71,249 | 2,793,247 |

Stages that fell back to general-purpose (485 T145): none. The runner row includes this figures step's own transcript
(a7caf4c9bbeb96277), measured before it finished: 13 calls, 381,022 total. Without it the runner row is 26 dispatches, 624,899.
Builder plus close-out dispatches = 9,564,009 tokens. Main-session tokens: 1 turn (this workflow), not measured.

## Sites

Found and cited (from the source notes): cited before, now by rule: `rust/guard/src/guards/builder_pool_hooks.rs`, `rust/gate/crates/task/src/builder_brief.rs`
(both rules each). Cited now, none before (8 files): `rust/gate/crates/task/src/builder_tree.rs` (made_by_pool), `builder_tree/standing.rs`
(removed_by_pool), `rust/guard/shared/src/builder_pool.rs` (removed_by_pool), `Makefile`, `docs/process/worktrees/part-3.md`,
`scripts/sync-with-main.sh`, `rust/gate/crates/land/src/land/parity.rs` (both rules each), `scripts/container/builder-brief.md` (made_by_pool).

Found and left uncited (with why):
- `docs/process/process-decisions/part-4.md`, `audits/builder-pool.md`, `rust/guard/guide/03-guards.md`: descriptive.
- `scripts/land-tooling.sh`, `scripts/gates/review-tree.sh`, `builder_tree/check.rs`, `builder_tree/layout/`: the tools' own trees, which the rules pass.
- `rust/guard/src/guards/scratch_sweep_hooks/sweep/evict.rs`: what the cache's budget keeps, DISK_SWEPT_BY_AGE's.
- `scripts/container/builder/common.md`, `.claude/agents/builder.md`: no instruction on making or removing a tree.
- root `CLAUDE.md`: its full text is `worktrees/part-3.md`.

Sites missed (found later by a check or review): none recorded in the source notes.

## Duplicates and pointers

Pointer rule WHO_MAY_WRITE_WHERE.pool_trees cited after the owner at the Makefile, part-3.md, builder-brief.md, sync-with-main.sh, parity.rs and
standing.rs (builder_pool_hooks.rs and builder_brief.rs had it); not at `builder_tree.rs` and `shared/src/builder_pool.rs` (their tests would owe entries
outside the scope). No new duplicate; LANE_STOPPED_BY_COMMAND's old decision.md still holds this ident's whole table row, dropped by its own conversion.
Filed: 490 T82 (a plain `mv` of a pool tree or its cache, and an `rm` inside the cache, pass the guard).

## Verdicts' findings per run

| run | process-format findings | process-drift |
|---|---|---|
| format1 (`490-T81-format1.md`) | 9 (decisions_weighed, no_always_true, no_duplication, task_share_thresholds, quantities_stated, history_on_change, rules_testable x2, scope_and_reason) | |
| format2 | 1 (decisions_weighed: the 461 T135 entry's Reopens) | |
| format3 | 0 | |
| facts1 | 4 findings (the facts check's bundle) | |
| drift1 | | 16 claims: 14 IN-STEP, 2 DRIFTED |
| drift2 | | 16 claims: 12 IN-STEP, 3 DRIFTED, 1 CANNOT-TELL |

The round-arbiter's drift ruling: accept; the one CANNOT-TELL claim (whether the guard refuses `git worktree remove` or `move` given a bare last path
component) is a question of code a test settles, so 490 T81 closed on the second drift run with no further round.

## Main-session turns

1 (this workflow).
