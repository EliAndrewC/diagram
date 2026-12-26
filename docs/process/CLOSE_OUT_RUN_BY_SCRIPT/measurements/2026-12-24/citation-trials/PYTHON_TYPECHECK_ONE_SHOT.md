# Conversion: PYTHON_TYPECHECK_ONE_SHOT (523 T85), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T85-sources.md`, `/diagram/.git/l7r-close-out/523-T85-format*.md`. Tokens: `make spent
TASK="523 T85"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T15:01:34Z to 2026-12-24T17:19:43Z = 138 min.

## Tokens

As `make spent` printed them; this figures step is counted only as far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light8/26b20baa-c302-4c6e-bbce-12d0c7b15023.jsonl | 17 | 111,497 | 1,569,888 | 14,849 | 1,696,234 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 12 | 32 | 47,035 | 222,922 | 11,358 | 281,315 |
| verdict-apply | 3 | 14 | 29,598 | 168,952 | 5,503 | 204,053 |
| fix-reader | 1 | 5 | 41,383 | 93,776 | 4,924 | 140,083 |
| process-format | 3 | 6 | 43,354 | 40,295 | 6,833 | 90,482 |
| claims-triage | 1 | 2 | 3,606 | 10,266 | 511 | 14,383 |
| total | 20 | 59 | 164,976 | 536,211 | 29,129 | 730,316 |

Builder plus close-out dispatches = 2,426,550 tokens in 76 calls.

Main-session turns: 1 (this workflow). Stages that fell back: none.

## Sites

Found and left uncited (the source notes):

- No code site, no test: deleted by ad8097a50b.
- Not sites, stale: `docs/process/iteration-loop/part-2.md` lines 29-37, `efficiency-tooling/part-3.md` line 76, `part-4.md` line
  68 still state pyrefly as run (filed).
- Label CONVENTION -> RULED: the GM asked for the trial and accepted it (142 T10); the old file knew no ruling.
- Dropped from `history.md`: 481 T10's note of the move, no decision weighed.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 3 (no_always_true, rules_testable, scope_and_reason) |
| format2 | 1 (old_rules_kept) |
| format3 | 0 |
