# Conversion: DOWNLOAD_COPY_MARKED_BY_GM (519 T92), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T92-sources.md`, `/diagram/.git/l7r-close-out/519-T92-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T05:57:20Z to 2026-12-24T08:18Z = 141 min.

## Tokens

The builder's session is a top-level transcript of the `light2` tree, not a subagent one.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 69c22c12 | 32 | 165,913 | 4,218,892 | 33,512 | 4,418,317 |

Close-out dispatches, by agent type, in the one workflow run (`wf_a7989ca2-a01`); this figures step is counted only as far as it
had run when measured. General-purpose stand-ins: none (the stages that fell back: none).

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 24 | 59 | 107,298 | 433,314 | 23,269 | 563,881 |
| verdict-apply | 3 | 15 | 28,886 | 173,540 | 5,198 | 207,624 |
| process-drift | 1 | 3 | 47,873 | 63,262 | 4,525 | 115,660 |
| process-format | 3 | 6 | 64,535 | 34,268 | 8,768 | 107,571 |
| fix-reader | 1 | 4 | 31,830 | 65,834 | 2,105 | 99,769 |
| claims-triage | 1 | 2 | 3,361 | 10,323 | 731 | 14,415 |
| total | 33 | 89 | 283,783 | 780,541 | 44,596 | 1,108,920 |

Builder plus close-out dispatches = 5,527,237 tokens in 121 calls. Main-session turns: 1 (this workflow).

## Sites

Found and cited (the source notes): the guard's module `download_copy_hooks.rs`; `downloads/ingest.rs`, `check.rs`, `add.rs`;
`cohort/src/push.rs`'s `downloads` row; the Makefile's `downloads-sync` and `download-add`; `research/downloads.md`, `citing.md`,
`money-requests.md`; `scripts/container/page-session-rules.md`; `docs/guidance/research/research-doctrine.md`, its parts 3 and 4,
`research-record-rules/part-2.md`.

Found and left uncited (the source notes): `research/STYLE.md` line 148 (at its md-size baseline, may not grow); the root
`CLAUDE.md`'s line (carried by `research/downloads.md`); `research/CLAUDE.md` line 31 (an index row); `gate_write_hooks.rs`'s
"download-add" (another decision's list, no site); `rust/guard/guide/03-guards.md` line 61 (for the guides' retirement).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 3 (reasons_sourced 2, rules_testable) |
| format2 | 0 |
| format-close | 2 (no_duplication, reasons_sourced) |
