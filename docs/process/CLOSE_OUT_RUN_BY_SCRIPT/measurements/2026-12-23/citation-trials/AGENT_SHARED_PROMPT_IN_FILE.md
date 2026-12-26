# Conversion trial 22: AGENT_SHARED_PROMPT_IN_FILE (502 T58), 2026-12-22 to 2026-12-23

Sources: `/diagram/.git/l7r-handoffs/502-T58-sources.md`, `/diagram/.git/l7r-close-out/502-T58-*.md`. Tokens: the usage of each
transcript's calls summed by message id, the sum `make spent TRANSCRIPT=<file>` gives (checked on the builder's: 7,310,488 both ways);
in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-22T22:01:17Z (the builder's brief) to 2026-12-23T01:43Z = 222 min, at a load of 55 to 98. In it: the hand-in about 50 min (the
builder's report); the close-out from 23:27Z, 136 min, of which the paperwork tree's making about 13, the verdict-apply steps 63.7
(9.6, 11.9, 10.3, 10.7, 4.5, 16.7), nearly all of it whole-repository checks and filings, and about 28 with the workflow stopped at
the drift step for a coordinator's build older than its arguments (00:36Z to 01:04Z), the drift run made by hand meanwhile.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 51653ff3 | 42 | 208,663 | 7,062,242 | 39,583 | 7,310,488 |

Close-out dispatches, by agent type (the workflow's and the 6 the session made by hand while the workflow was stopped or refused):

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| verdict-apply | 6 | 48 | 155,913 | 772,047 | 20,562 | 948,522 |
| close-out-runner | 19 | 46 | 116,995 | 283,740 | 18,364 | 419,099 |
| fix-reader | 1 | 7 | 85,719 | 303,573 | 7,537 | 396,829 |
| process-drift | 2 | 8 | 76,864 | 148,257 | 9,813 | 234,934 |
| process-format | 5 | 10 | 129,350 | 34,852 | 18,412 | 182,614 |
| claims-triage | 2 | 4 | 34,659 | 10,908 | 2,338 | 47,905 |
| total | 35 | 123 | 599,500 | 1,553,377 | 77,026 | 2,229,903 |

Stages that fell back to general-purpose (485 T145): none. Builder plus close-out dispatches = 9,540,391 tokens in 165 calls. The
session that ran the workflow is not measured.

## Sites

18 citations (`refs.json`). Found and left uncited, mentions alone (the source notes): `task_brief/src/builder_brief.rs`,
`builder_brief/procedure.rs`, `review_round_hooks.rs`, `.claude/agents/{claims-triage,modal-triage,research-pass}.md`,
`checks/documents/agent_models.rs`.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 6 (quantities_stated 3, scope_and_reason 2, behavior_named 1); the bundle held no old decision |
| format2 | 2 (no_duplication, why_no_ids); no old decision |
| format3 | 1 (no_duplication); no old decision |
| by hand, on a current build, the old decision in its bundle | 2 (history_on_change, old_rules_kept) |
| format-close, the old decision in its bundle | 2 (behavior_named, no_duplication); every old rule it ruled KEPT |

process-drift: run 1, 18 claims, 13 IN-STEP and 5 DRIFTED, all faults of the code; run 2, 5 claims, 1 IN-STEP and 4 DRIFTED, all known
(502 T60).
