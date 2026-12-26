# Conversion: AGENT_MODEL_BY_WORK_KIND (502 T57), 2026-12-23

Sources: `/diagram/.git/l7r-handoffs/502-T57-sources.md`, `/diagram/.git/l7r-close-out/502-T57-*.md`. Tokens: `make spent TRANSCRIPT=<file>`
(in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-22T21:54:46Z to 2026-12-23T01:54Z = 239 min. Idle stretches were not measured, so all of it is counted as working time.

## Tokens

Builder: one transcript's task head opens "BUILDER-BRIEF 502 T57 " (`KIND=fix`), a light session's own,
`~/.claude/projects/-diagram--worktrees-light1/b7e3847f-1971-4236-a51b-279114ca3ed8.jsonl`; no `subagents/agent-*.jsonl` has that head.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| b7e3847f | 29 | 218,789 | 4,905,578 | 32,349 | 5,156,716 |

Close-out dispatches (heads opening "CLOSE-OUT 502 T57 AGENT_MODEL_BY_WORK_KIND"), by agent type; this figures step, still running, is
not in them:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| verdict-apply | 3 | 26 | 150,344 | 459,181 | 14,475 | 624,000 |
| close-out-runner | 24 | 54 | 111,892 | 323,306 | 23,584 | 458,782 |
| fix-reader | 1 | 7 | 71,920 | 223,327 | 8,964 | 304,211 |
| process-format | 4 | 8 | 121,201 | 34,360 | 16,312 | 171,873 |
| process-drift | 2 | 6 | 61,109 | 80,510 | 6,895 | 148,514 |
| claims-triage | 2 | 4 | 31,189 | 14,185 | 2,318 | 47,692 |
| total | 36 | 105 | 547,655 | 1,134,869 | 72,548 | 1,755,072 |

Stages that fell back to general-purpose (485 T145): none.
Builder plus close-out dispatches = 6,911,788 tokens in 134 turns (29 builder, 105 close-out). Main-session turns: 1 (this workflow).

Outside those totals, two transcripts that name 502 T57 and whose heads do not open so, dispatched by the session for the old-rules run:
`agent-ac5f0c5a3f3c14758` (process-format, 2 calls, 52,764 tokens) and `agent-a01000edca4192107` (verdict-apply, 6 calls, 123,424 tokens).

## Sites

Every site but the guard's header was uncited before (source notes). Found and left uncited:
- `agent_model_rule.txt`: no comment form, printed whole in the refusal.
- Root CLAUDE.md line 78: full text in docs/process/feature-work/part-4.md.
- `.claude/agents/builder.md`, `decision-quiz-writer.md`, `decision-quiz-grader.md`: say what they run on, instruct nothing.
- `close-out.js` (uses the line); `builder_brief.rs` line 891 (BUILDER_BRIEF_FROM_TOOLING's note); `agent_models.rs` SESSION_TIER (a test).
- docs/process/research-doctrine/part-3.md row 55 and docs/process/guard/guide/03-guards.md line 66: descriptive.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 12 |
| format2 | 4 |
| format3 | 0 |
| old-rules run (`502-T57-oldrules.md`, the bundle holding the old decision.md) | 6 |
| format-close | 0 |

`502-T57-facts1.md` holds 6 findings. process-drift, `502-T57-drift1.md`: 9 claims, 9 IN-STEP.
