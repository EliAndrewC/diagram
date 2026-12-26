# Conversion trial 18: LANDING_ONLY_IN_LANE (500 T59), 2026-12-22

Sources: `/diagram/.git/l7r-handoffs/500-T59-sources.md`, `/diagram/.git/l7r-close-out/500-T59-*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-22T05:40:30Z to 2026-12-22T07:43:50Z = 123.3 min.

## Tokens

Builder (the one transcript whose task head opens "BUILDER-BRIEF 500 T59 ", `~/.claude/projects/-diagram--worktrees-light1/158bee6d-89a9-4b18-a3ff-6add99c561c3.jsonl`, a top-level session, not a `subagents/agent-*.jsonl`, its head `KIND=fix`; no fix round had a builder of its own):

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| the conversion | 45 | 211,240 | 7,560,495 | 40,289 | 7,812,024 |

Close-out dispatches (31 transcripts whose task head opens "CLOSE-OUT 500 T59 LANDING_ONLY_IN_LANE"), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 21 | 50 | 108,983 | 301,156 | 17,554 | 427,693 |
| verdict-apply | 3 | 22 | 64,480 | 296,341 | 8,136 | 368,957 |
| fix-reader | 1 | 6 | 51,743 | 134,308 | 3,702 | 189,753 |
| process-format | 4 | 8 | 73,851 | 36,305 | 8,286 | 118,442 |
| process-drift | 2 | 6 | 47,716 | 52,002 | 3,598 | 103,316 |
| total | 31 | 92 | 346,773 | 820,112 | 41,276 | 1,208,161 |

Stages that fell back to general-purpose (485 T145): none. The runner row includes this figures step's own transcript, measured before it finished.
Builder plus close-out dispatches = 9,020,185 tokens in 137 turns (45 builder, 92 close-out). Main-session turns: 1 (this workflow); its tokens not measured.

## Sites

Found and cited (from the source notes):
- route.rs: header (bare, before); ESCAPE, rule escape_for_lane_failure; GUARD, record firings_recorded; lane_tree, in_lane tree_from_registry; rule lane_tree_only (new)
- land_run/src/lib.rs main_held: lane_tree_only, tickless_in_lane_alone twice (new)
- Makefile LAND_RUN (make land, land-batch): lane_tree_only (new)
- scripts/container/builder-brief.md, AT A BUILDER'S END: lane_tree_only (new)

Found and left uncited (with why):
- root CLAUDE.md 110 and docs/process/worktrees/part-5.md 33: say `make land` lands and ticks a task, naming neither the lane nor that it ticks nothing; stale text, filed.
- static_runs_hooks/order.rs 192, sync-with-main.sh 405: messages naming the hand-in route (461 T97); they enforce nothing of this decision.
- tree/src/state.rs lane_run: the same reading of the registry for ROUND_ARBITER_RULES_AT_TRIPWIRE's red gate.
- coordinator_hooks.rs carry: COORDINATOR_ONLY_ORCHESTRATES's, this decision named as a likeness.
- land_run/CLAUDE.md, scripts/CLAUDE.md: guide rows, for their retirement.

Duplicates: none. route.rs's hold is LANE_HOLD_RELEASED.hand_landing_holds, cited there before.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 (`500-T59-format1.md`) | 4 (no_duplication 2, rules_testable 1, scope_and_reason 1) |
| format2 (`500-T59-format2.md`) | 1 (no_duplication) |
| format3 (`500-T59-format3.md`) | 0 |
| format-close (`500-T59-format-close.md`) | 0 |

Facts (`500-T59-facts1.md`): 1 finding completed from the code. process-drift: run 1 (`500-T59-drift1.md`) 13 claims, 11 IN-STEP and 2 DRIFTED, each a fault of the code, filed as 500 T77; run 2 (`500-T59-drift2.md`) 1 claim, IN-STEP.

## Main session

Main-session turns: 1 (this workflow).
