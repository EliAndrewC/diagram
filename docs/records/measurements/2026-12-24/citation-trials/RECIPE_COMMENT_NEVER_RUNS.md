# Conversion: RECIPE_COMMENT_NEVER_RUNS (523 T88), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T88-sources.md`, `/diagram/.git/l7r-close-out/523-T88-format*.md`. Tokens:
`make spent TASK="523 T88"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T15:23:10Z to 2026-12-24T17:12Z = 109 min.

## Tokens

The tables as printed; this figures step is counted only as far as it had run when measured. The source notes also record a
format fix round 2 under 524 T57.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light5/cd71a06f-dc46-4452-866c-31720724eb18.jsonl | 25 | 130,067 | 2,632,829 | 26,309 | 2,789,205 |
| /home/agent/.claude/projects/-diagram--worktrees-light8/145c106c-42ef-498f-989c-d14404c59b9d/subagents/workflows/wf_cd447332-c2b/agent-af6f60e1681592c97.jsonl (fix round) | 9 | 56,254 | 331,197 | 5,420 | 392,871 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 21 | 56 | 104,551 | 413,788 | 25,568 | 543,907 |
| verdict-apply | 4 | 20 | 55,454 | 263,114 | 10,134 | 328,702 |
| fix-reader | 3 | 11 | 76,328 | 156,471 | 7,429 | 240,228 |
| process-drift | 2 | 6 | 55,802 | 91,247 | 5,887 | 152,936 |
| process-format | 4 | 8 | 75,252 | 53,891 | 12,408 | 141,551 |
| claims-triage | 2 | 4 | 10,566 | 18,853 | 1,570 | 30,989 |
| total | 36 | 105 | 377,953 | 997,364 | 62,996 | 1,438,313 |

Builder plus close-out dispatches = 4,620,389 tokens in 139 calls.

Stages that fell back: none. Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes): none. The notes name no other instructing doc that states the rule, and no duplicate.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 8 (no_duplication 3, reasons_sourced 1, rules_testable 1, scope_and_reason 3) |
| format2 | 2 (old_rules_kept 2) |
| format3 | 1 (reasons_sourced) |
| format3-new | 1 (reasons_sourced, the format3 finding again) |
| format-close | 0 |
