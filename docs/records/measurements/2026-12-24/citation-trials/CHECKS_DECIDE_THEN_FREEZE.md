# Conversion: CHECKS_DECIDE_THEN_FREEZE (519 T86), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T86-sources.md`, `/diagram/.git/l7r-close-out/519-T86-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output. The task's line numbers it conversion 34 of the rollout and gives no
trial number, so this is "Conversion".

## Wall clock

2026-12-24T05:31:55Z (the brief the close-out was given, the second build round's) to 2026-12-24T07:12Z = 100 min. The first build
round's transcript opens at 04:48:56Z, before that. The workflow ran 38.6 min and stopped at its record step on a commit held by a
backup ref alone (522 T54); a second close-out builder wrote the record, the ledger rows and these figures by hand, by the
workflow's own commands.

## Tokens

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| builder, first round (36d9c55d, `light4`) | 1 | 48 | 271,323 | 9,765,188 | 52,285 | 10,088,796 |
| builder, second round (e812db84, `light2`) | 1 | 21 | 78,556 | 1,514,978 | 12,105 | 1,605,639 |
| close-out-runner | 31 | 73 | 138,427 | 487,543 | 36,873 | 662,843 |
| fix-reader | 3 | 13 | 124,763 | 418,888 | 12,665 | 556,316 |
| verdict-apply | 5 | 24 | 94,572 | 349,620 | 13,276 | 457,468 |
| process-format | 4 | 9 | 176,809 | 92,611 | 21,058 | 290,478 |
| process-drift | 3 | 9 | 111,045 | 113,404 | 15,798 | 240,247 |
| claims-triage | 2 | 4 | 20,800 | 17,232 | 2,452 | 40,484 |
| total, close-out dispatches | 48 | 132 | 666,416 | 1,479,298 | 102,122 | 2,247,836 |
| total, with both builders | 50 | 201 | 1,016,295 | 12,759,464 | 166,512 | 13,942,271 |

Stages that fell back to general-purpose: none. Main-session turns: 1 (the workflow, `wf_29756895-a39`). Not counted above: the
two close-out builders' own sessions (522 T11), the first 1,258,325 tokens in 20 calls, the second still running when measured.

## Sites

35 citations in 16 files (`refs.json`). Found and left uncited (the source notes):

- the root `CLAUDE.md` line 75: carried by `docs/process/feature-work/part-4.md`;
- the agent files whose EDIT shape is only a format;
- `plan/task.rs` `task_refusal`: `BUILDER_STOPS_READY_TO_LAND`'s question, asked there too.

Faults filed: by the conversion 519 T97, T98 and T99; by the close-out 522 T45 (one call's second held text not put back), T46
(only a command's first `make apply-edits` judged) and T54 (the record step's refusal over a superseded commit).

## Verdicts' findings per run

| run | findings |
|---|---|
| format1 | 13 (no_duplication 6, reasons_sourced 5, history_on_change 1, quantities_stated 1) |
| format2 | 3 (decisions_weighed 2, no_duplication 1) |
| format3 | 0 |
| format-close | 3 (behavior_named 2, old_rules_kept 1) |
| process-drift 1 | 35 claims, 6 DRIFTED |
| process-drift 2 | 5 claims, 0 DRIFTED |
| process-drift 3 | 8 claims, 4 DRIFTED, each a code fault an open task holds (522 T45, T46; 519 T98) |
