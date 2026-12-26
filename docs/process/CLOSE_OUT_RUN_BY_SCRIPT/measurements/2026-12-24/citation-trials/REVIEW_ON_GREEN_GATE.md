# Conversion: REVIEW_ON_GREEN_GATE (524 T51), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/524-T51-sources.md`, `/diagram/.git/l7r-close-out/524-T51-*.md`. Tokens:
`make spent TASK="524 T51"`, its tables as printed; in = fresh, cached = cache read, out = output. Stages that fell back: none.

## Wall clock

From: not logged. No start time was logged, so the wall-clock minutes are not taken.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light3/a07c44b5-9c8e-4bc6-a15b-0a7ad23edb27/subagents/workflows/wf_f6508ac8-2f0/agent-a338cad3180c58216.jsonl (fix round) | 11 | 100,099 | 647,488 | 10,922 | 758,509 |
| /home/agent/.claude/projects/-diagram--worktrees-light5/c86ebed1-b8d0-4148-9e61-be222b30b4e2.jsonl | 31 | 230,591 | 5,560,805 | 36,349 | 5,827,745 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 5 | 29 | 365,852 | 1,401,432 | 31,363 | 1,798,647 |
| close-out-runner | 36 | 98 | 245,109 | 860,667 | 55,654 | 1,161,430 |
| verdict-apply | 9 | 47 | 185,745 | 776,989 | 28,039 | 990,773 |
| process-drift | 3 | 9 | 121,054 | 145,590 | 18,425 | 285,069 |
| process-format | 4 | 8 | 137,951 | 55,270 | 25,623 | 218,844 |
| round-arbiter | 2 | 8 | 33,949 | 115,031 | 5,543 | 154,523 |
| claims-triage | 1 | 2 | 12,695 | 6,376 | 600 | 19,671 |
| total | 60 | 201 | 1,102,355 | 3,361,355 | 165,247 | 4,628,957 |

Builder plus close-out dispatches = 11,215,211 tokens in 243 calls.

Main-session turns: 1 (this workflow).

## Sites

31 citations (`refs.json`). Found and left uncited (the source notes): `docs/process/reviews/part-1.md` cites `green_first`
and `gate_as_typed` only, `snapshot_judged` and `verify_prepares` being left uncited there because the file stands near its
20,000-byte bar. `prerequisites` in `pair_hooks/review.rs`, first left bare (no rule, filed), was cited as `prerequisites_met`
by fix round 524 T90; at the hand-in 524 T85, landed meanwhile, had split it into `findings_answered`, `map_current`,
`figures_recorded` and `prereq_escape`, which stand.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 14 |
| format2 | 6 |
| format3 | 3 |
| format-close | 2 (history_on_change, scope_and_reason); `accept` by the round arbiter |
