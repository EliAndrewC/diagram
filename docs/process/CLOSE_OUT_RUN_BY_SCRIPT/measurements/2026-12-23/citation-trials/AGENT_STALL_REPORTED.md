# Conversion trial 23: AGENT_STALL_REPORTED (502 T59), 2026-12-22 to 2026-12-23

Sources: `/diagram/.git/l7r-handoffs/502-T59-sources.md`, `/diagram/.git/l7r-close-out/502-T59-*.md`. Tokens: the usage of each
transcript's calls summed by message id; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-22T22:08:57Z (the builder's brief) to 2026-12-23T02:34Z = 265 min, at a load of 55 to 157. In it: the close-out from 23:03Z,
211 min, of which about 92 with the workflow stopped at the drift step for a coordinator's build older than its arguments (23:31Z to
01:03Z), and the verdict-apply steps 42.8 (4.9, 14.8, 11.2, 11.9).

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 64936417 | 36 | 159,575 | 4,738,108 | 33,639 | 4,931,322 |

Close-out dispatches, by agent type (the workflow's, and the 3 the session made by hand):

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| verdict-apply | 4 | 28 | 86,120 | 389,356 | 13,128 | 488,604 |
| close-out-runner | 19 | 45 | 128,083 | 277,060 | 19,215 | 424,358 |
| round-arbiter | 1 | 11 | 45,590 | 260,233 | 6,243 | 312,066 |
| fix-reader | 2 | 8 | 78,834 | 173,893 | 7,229 | 259,956 |
| process-format | 4 | 8 | 105,657 | 27,842 | 16,190 | 149,689 |
| process-drift | 1 | 3 | 21,285 | 24,848 | 4,327 | 50,460 |
| claims-triage | 1 | 2 | 23,144 | 5,735 | 1,322 | 30,201 |
| total | 32 | 105 | 488,713 | 1,158,967 | 67,654 | 1,715,334 |

Builder plus close-out dispatches = 6,646,656 tokens in 141 calls. The session that ran the workflow is not measured.

## Sites

13 citations (`refs.json`). Found and left uncited (the source notes): `engine_freeze_hooks.rs`, `lane_wake/silent.rs`,
`wakeup_hooks.rs`, `docs/process/iteration-loop/part-2.md`, `guide/03-guards.md`.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 6 (reasons_sourced 3, scope_and_reason 2, task_share_thresholds 1); the bundle held no old decision |
| format2 | 0; no old decision |
| by hand, on a current build, the old decision in its bundle | 1 (no_duplication); every old rule KEPT |
| format-close, the old decision in its bundle | 1 (no_duplication); every old rule it ruled KEPT |

process-drift: 13 claims, 12 IN-STEP and 1 DRIFTED, a fault of the code (502 T62, filed by the builder). The scope refusal of
`research/source-attempts.jsonl` accepted by `ask:502-T59-close-scope`.
