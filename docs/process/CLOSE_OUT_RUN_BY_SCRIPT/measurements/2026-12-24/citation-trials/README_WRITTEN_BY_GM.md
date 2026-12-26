# Conversion: README_WRITTEN_BY_GM (523 T87), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T87-sources.md`, `/diagram/.git/l7r-close-out/523-T87-*.md`. Tokens: `make spent
TASK="523 T87"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T15:19:23Z to 2026-12-24T17:15:55Z = 117 min.

## Tokens

The tables as `make spent` printed them; this figures step is counted only as far as it had run when measured. Stages that fell
back: none.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light3/94717dcc-956d-4f3e-9df7-f02292d1933c.jsonl | 26 | 165,708 | 3,547,503 | 26,879 | 3,740,090 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 25 | 62 | 125,495 | 463,265 | 33,754 | 622,514 |
| fix-reader | 2 | 10 | 86,671 | 316,298 | 9,287 | 412,256 |
| verdict-apply | 5 | 20 | 70,297 | 271,295 | 11,845 | 353,437 |
| process-drift | 2 | 6 | 69,234 | 95,324 | 14,112 | 178,670 |
| process-format | 4 | 8 | 109,118 | 53,819 | 14,911 | 177,848 |
| round-arbiter | 1 | 4 | 20,691 | 47,689 | 2,542 | 70,922 |
| claims-triage | 2 | 4 | 10,578 | 20,680 | 2,100 | 33,358 |
| total | 41 | 114 | 492,084 | 1,268,370 | 88,551 | 1,849,005 |

Builder plus close-out dispatches = 5,589,095 tokens in 140 calls.

Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes):

- `wrong_readme_reported`: no site; no code or instructing doc states it (grep of .claude, docs/guidance, docs/process,
  CLAUDE.md, l7r, research)
- `rust/guard/guide/03-guards.md:60`: the guide row that retires with the guides

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 9 (decisions_weighed 1, no_duplication 3, quantities_stated 1, history_on_change 1, old_rules_kept 1, reasons_sourced 2) |
| format2 | 2 (behavior_named 1, scope_and_reason 1) |
| format3 | 1 (no_duplication 1) |
| format3-new | 1 (the same no_duplication finding) |
| format-close | 0 |
