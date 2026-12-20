# Conversion trial: LANE_HOLD_RELEASED (495 T68), 2026-12-20

Sources: `/diagram/.git/l7r-handoffs/495-T68-sources.md`, `/diagram/.git/l7r-close-out/495-T68-format*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-20T07:36:13Z to 2026-12-20T08:12:40Z = 36.5 min (builder brief 07:36:41Z; first close-out agent 07:54:22Z; last before this step 08:10:44Z).

## Tokens

The builder (transcript `~/.claude/projects/-diagram--worktrees-light1/f8d890d0-8ba1-4994-a613-b00d59295ebb.jsonl`, the one first prompt opening
"BUILDER-BRIEF 495 T68 "; no `subagents/agent-*.jsonl` carried one, so no fix round had a builder of its own; the format fix round 1 was applied by the close-out's verdict-apply):
29 calls, 238,607 in / 5,254,270 cached / 39,533 out = 5,532,410.

Close-out dispatches (26 transcripts opening "CLOSE-OUT 495 T68 LANE_HOLD_RELEASED"), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 19 | 48 | 149,239 | 420,019 | 18,052 | 587,310 |
| fix-reader | 1 | 6 | 57,758 | 162,306 | 3,699 | 223,763 |
| verdict-apply | 2 | 10 | 43,950 | 145,000 | 4,552 | 193,502 |
| process-drift | 1 | 3 | 59,298 | 59,589 | 4,144 | 123,031 |
| process-format | 3 | 6 | 74,747 | 29,050 | 8,054 | 111,851 |
| total | 26 | 73 | 384,992 | 815,964 | 38,501 | 1,239,457 |

Stages that fell back to general-purpose (485 T145): none. The runner row includes this figures step's own transcript, measured before it finished.
Builder plus close-out dispatches = 6,771,867 tokens. Main-session tokens: 1 turn (this workflow), not measured.

## Sites

Found and cited (from the source notes): cited before by bare ident, now in the rule form: `clone_sync_hooks.rs` header and prompt (named_at_prompt, 2),
`pool_idle_hooks.rs` stale_s and the Stop, `pool_idle_hooks/deliberate.rs`, shared `deliberate.rs` (REMIND_S, bound, due, remind_once). Cited now, none before:
`lane_hold.rs` (STALE_S, stale, line). Taken out: `pool_idle_hooks/lane.rs` (enforces nothing of this decision).

Found and left uncited (with why):
- `lane_watch/src/wake.rs` held_stale: COORDINATOR_KEPT_AWAKE.lane_wait_running's.
- `land/route.rs`, `land/stop.rs`, `lane/src/hold.rs`, the Makefile's lane-hold and lane-release: the hold itself, owned by no ident (filed).
- `rust/guard/guide/03`, `05`, `06` rows: an index, for the guide retirement.
- `tests/hooks/test-clone-sync-hooks.sh`: asserts named_at_prompt but is no suite the check finds for this ident.
- Named by the citing code, no change to a rule: 451 T170, 461 T20 and T143, 470 T141 and T143, 477 T633, 477 T751; the rest of `make process-history-gaps`'s 80 are the two guards' other rules.

Sites missed (found later by a check or review): none recorded in the source notes.

## Duplicates and pointers

Duplicates: none. The pool-idle row of the old decision.md was dropped whole (T05), its lane-hold half kept as rules. `measurements.jsonl` (the 28.5-minute line) taken out for 495 T71: a light tree's hand-in refuses it; both ident.json measurements null till then.

## Verdicts' findings per run

| run | process-format findings | process-drift |
|---|---|---|
| format1 (`495-T68-format1.md`) | 5 (behavior_named, no_duplication x2, reasons_sourced, measurement_recorded) | |
| facts1 (`495-T68-facts1.md`) | 1 (measurement_recorded, ident.json values) | |
| drift1 (`495-T68-drift1.md`) | | 16 claims: 12 IN-STEP, 4 DRIFTED (all code: any session read as the coordinator's in clone_sync_hooks.rs claimed/prompt and pool_idle_hooks.rs decide/file) |
| format2 (`495-T68-format2.md`) | 0 | |
| format-close (`495-T68-format-close.md`) | 0 | |

## Main session

Main-session turns: 1 (this workflow).
