# RESEARCH_WAITS_ON_SWITCH: conversion figures (524 T48)

- Wall clock: 130.5 min, from 2026-12-24T16:27:21Z to 2026-12-24T18:37:49Z.
- Main-session turns: 1 (this workflow).
- Stages that fell back: none.

## Tokens by agent type (`make spent TASK="524 T48"`)

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light5/49582f5b-72ba-4c80-8899-994ad3457041.jsonl | 23 | 151,372 | 2,727,482 | 23,315 | 2,902,169 |
| /home/agent/.claude/projects/-diagram--worktrees-light6/8d6c6a2b-29ba-419f-bfb6-598d4efca4d7/subagents/workflows/wf_6a85855f-212/agent-a72363dee148040f9.jsonl (fix round) | 6 | 40,287 | 166,318 | 4,329 | 210,934 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 3 | 17 | 160,866 | 467,609 | 13,385 | 641,860 |
| verdict-apply | 8 | 39 | 94,465 | 473,043 | 20,628 | 588,136 |
| close-out-runner | 22 | 57 | 115,010 | 422,636 | 28,387 | 566,033 |
| process-drift | 2 | 6 | 74,522 | 109,251 | 7,460 | 191,233 |
| process-format | 4 | 8 | 84,962 | 53,976 | 16,014 | 154,952 |
| round-arbiter | 1 | 4 | 25,893 | 52,956 | 2,316 | 81,165 |
| claims-triage | 1 | 2 | 6,919 | 10,489 | 1,795 | 19,203 |
| total | 41 | 133 | 562,637 | 1,589,960 | 89,985 | 2,242,582 |

Builder plus close-out dispatches = 5,355,685 tokens in 162 calls.

## Sites found and left uncited (the source notes, `524-T48-sources.md`)

- root `CLAUDE.md:48` (its full text is `part-4.md`)
- `rust/guard/guide/02-shared.md:41` and `03-guards.md:20` (table rows, to retire with the guides)
- `docs/settings/switches.json` (no comment form)

## Verdicts' findings per run (`524-T48-format*.md`)

| verdict | findings |
|---|---|
| format1 | 16 |
| format2 | 3 |
| format3 | 1 |
| format3-new (the third run's finding, classed) | 1 |
| format-close | 1 |
| format-close-new (the closing run's finding, classed) | 1 |
