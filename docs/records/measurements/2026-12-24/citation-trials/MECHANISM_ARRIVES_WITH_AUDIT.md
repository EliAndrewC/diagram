# Conversion: MECHANISM_ARRIVES_WITH_AUDIT (523 T09), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T09-sources.md`, `/diagram/.git/l7r-close-out/523-T09-*.md`. Tokens:
`make spent TASK="523 T09"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T12:44:31Z to 2026-12-24T16:14:47Z = 210 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light4/1b71266b-e3f8-4451-b51b-9cefa698648d.jsonl | 33 | 217,971 | 5,725,183 | 38,024 | 5,981,178 |
| /home/agent/.claude/projects/-diagram--worktrees-light8/8e43ac62-b1dc-47d6-9189-c809aea44692/subagents/workflows/wf_bf7064e6-11d/agent-a4a354664b57a6bf1.jsonl (fix round) | 8 | 46,393 | 233,923 | 4,193 | 284,509 |
| /home/agent/.claude/projects/-diagram--worktrees-light8/8e43ac62-b1dc-47d6-9189-c809aea44692/subagents/workflows/wf_bf7064e6-11d/agent-ac6ada37fc85be60e.jsonl (fix round) | 6 | 42,818 | 146,049 | 2,719 | 191,586 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 38 | 94 | 183,955 | 684,846 | 43,332 | 912,133 |
| fix-reader | 2 | 10 | 155,908 | 453,191 | 16,197 | 625,296 |
| verdict-apply | 5 | 27 | 100,819 | 410,924 | 16,171 | 527,914 |
| process-drift | 4 | 13 | 131,534 | 237,772 | 13,969 | 383,275 |
| process-format | 4 | 8 | 141,557 | 42,028 | 22,245 | 205,830 |
| claims-triage | 3 | 6 | 22,622 | 27,100 | 1,873 | 51,595 |
| total | 56 | 158 | 736,395 | 1,855,861 | 113,787 | 2,706,043 |

Builder plus close-out dispatches = 9,163,316 tokens in 205 calls. Main-session turns: 1 (this workflow).

Stages that fell back: none.

## Sites

Found and left uncited (the source notes): `scripts/tool-registry.json` (no comment form). Also noted there: the `declined`
entries and measurements are `DECISION_RECORDED_WHERE_MADE`'s (`declined_recorded`, `measurement_named`), a pointer and not a
duplicate.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 21 |
| format2 | 2 |
| format3 | 0 |
| format-close | 2 (decisions_weighed, scope_and_reason) |
