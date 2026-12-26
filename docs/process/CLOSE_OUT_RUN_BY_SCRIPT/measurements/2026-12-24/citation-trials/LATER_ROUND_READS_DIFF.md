# Conversion: LATER_ROUND_READS_DIFF (523 T07), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T07-sources.md`, `/diagram/.git/l7r-close-out/523-T07-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T12:26:44Z to 2026-12-24T13:34Z = 67 min. It is elapsed time, idle time included.

## Tokens

The builder's session is a top-level transcript of the `light6` tree, not a subagent one; its brief line reads `KIND=fix`. It is
the one builder transcript found whose task head opens `BUILDER-BRIEF 523 T07 `. No fix round was a `builder` dispatch: the
findings were applied by the workflow's `verdict-apply` and `fix-reader` stages, counted below.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 73cb6344 | 31 | 215,620 | 5,037,707 | 40,768 | 5,294,095 |

Close-out dispatches, by agent type, in the 2 workflow runs (`wf_d0b99414-816`, its take step alone, and `wf_abe307fb-f4d`); this
figures step is counted only as far as it had run when measured. Stages that fell back to general-purpose: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 22 | 51 | 110,846 | 404,004 | 25,450 | 540,300 |
| fix-reader | 1 | 7 | 84,253 | 253,192 | 6,255 | 343,700 |
| verdict-apply | 4 | 18 | 52,964 | 241,243 | 9,113 | 303,320 |
| process-drift | 2 | 9 | 76,978 | 159,631 | 9,029 | 245,638 |
| process-format | 4 | 8 | 136,592 | 41,446 | 16,411 | 194,449 |
| claims-triage | 1 | 2 | 5,571 | 10,345 | 533 | 16,449 |
| total | 34 | 95 | 467,204 | 1,109,861 | 66,791 | 1,643,856 |

Builder plus close-out dispatches = 6,937,951 tokens in 126 calls. Main-session turns: 1 (this workflow).

## Sites

The citations are listed in `docs/process/LATER_ROUND_READS_DIFF/refs.json`. Found and left uncited (the source notes):

- `docs/process/efficiency-tooling/part-2.md:26`, `docs/process/feature-work/part-4.md:52`, `docs/process/audits/`: descriptive.
- the `REQUEST_AT` sites: they stay `PROCESS: GUESS` (492 T26).
- in `review_round_hooks.rs`, which stands at its 1,000-line bar: `take_snapshot`, `diff_since`, `verdict`, `accepted_pass`,
  `verdict_of`, `is_reviewer`, `review_history`, `preamble`; filed with the file's split (523 T96).

## Verdicts' findings per run

| run | verdict file | findings |
|---|---|---|
| process-format 1 | `523-T07-format1.md` | 12 |
| process-format 2 | `523-T07-format2.md` | 2 |
| process-format 3 | `523-T07-format3.md` | 0 |
| closing run | `523-T07-format-close.md` | 0 |

`523-T07-facts1.md` holds 5 of the first run's findings, completed from the code, and is not a further run.
`523-T07-drift1-text.md` holds 1 finding on the text, from the claims' `process-drift` run.
