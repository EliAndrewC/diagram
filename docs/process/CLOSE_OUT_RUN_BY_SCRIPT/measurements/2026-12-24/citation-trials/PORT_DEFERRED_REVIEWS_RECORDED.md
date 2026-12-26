# Conversion: PORT_DEFERRED_REVIEWS_RECORDED (523 T82), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T82-sources.md`, `/diagram/.git/l7r-close-out/523-T82-*.md`. Tokens:
`make spent TASK="523 T82"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T14:46:08Z to 2026-12-24T17:34:56Z = 169 min.

## Tokens

This figures step is counted only as far as it had run when measured. Stages that fell back: none.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light3/f8ef12c1-901c-42be-a23c-db39e92824f8.jsonl | 21 | 187,597 | 3,041,082 | 27,065 | 3,255,744 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 2 | 15 | 184,443 | 650,665 | 16,180 | 851,288 |
| close-out-runner | 21 | 50 | 88,377 | 360,088 | 26,949 | 475,414 |
| verdict-apply | 5 | 22 | 68,780 | 297,016 | 12,156 | 377,952 |
| process-drift | 2 | 7 | 63,324 | 130,024 | 9,178 | 202,526 |
| process-format | 3 | 6 | 82,500 | 34,511 | 16,740 | 133,751 |
| claims-triage | 2 | 4 | 10,771 | 20,760 | 1,844 | 33,375 |
| total | 35 | 104 | 498,195 | 1,493,064 | 83,047 | 2,074,306 |

Builder plus close-out dispatches = 5,330,050 tokens in 125 calls. Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes): `.gitattributes` line 13 (`merge=union`), a file `opener` reads no comment form of.
Judged no sites: `core/src/cohort.rs` `port_mode` (reads the switch), the Makefile's port targets, `docs/process/switches.md`.
The bare citation in `rust/guard/run_state/src/guards/pair_hooks.rs` was taken out, as it holds none of the rules.

## Duplicates

- An escaped push still records: `REVIEW_OWED_ON_OCCASION.escape_skips_refusal` and `units_recorded`, one site, the owner first.
- 449 T238, T220, T221: change none of these rules.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 9 |
| format2 | 5 |
| format3 | 0 |
