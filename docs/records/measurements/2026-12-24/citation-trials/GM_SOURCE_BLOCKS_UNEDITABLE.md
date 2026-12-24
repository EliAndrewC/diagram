# Conversion: GM_SOURCE_BLOCKS_UNEDITABLE (522 T09), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T09-sources.md`, `/diagram/.git/l7r-close-out/522-T09-*.md`, the transcripts. Tokens:
`make spent` on each transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T08:14:13Z to 2026-12-24T11:01:01Z = 167 min.

## Tokens

The builder's session is a top-level transcript of the `light5` tree (b5a7a790, 08:15Z to 08:40Z), not a subagent's. It is the
only transcript whose task head opens `BUILDER-BRIEF 522 T09 `; that head reads `KIND=fix`.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| b5a7a790 | 27 | 157,639 | 3,342,115 | 26,469 | 3,526,223 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none. The dispatches stand under two sessions (8a327a85, 8bded5d5) and four workflow runs.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 59 | 145 | 263,009 | 1,156,015 | 54,542 | 1,473,566 |
| verdict-apply | 7 | 29 | 87,512 | 329,050 | 13,580 | 430,142 |
| fix-reader | 2 | 9 | 92,160 | 211,602 | 7,792 | 311,554 |
| process-format | 7 | 14 | 144,101 | 76,460 | 19,480 | 240,041 |
| process-drift | 4 | 12 | 81,804 | 128,168 | 12,052 | 222,024 |
| round-arbiter | 1 | 5 | 15,322 | 56,216 | 3,436 | 74,974 |
| claims-triage | 3 | 6 | 22,900 | 25,101 | 2,538 | 50,539 |
| total | 83 | 220 | 706,808 | 1,982,612 | 113,420 | 2,802,840 |

Builder plus close-out dispatches = 6,329,063 tokens in 247 calls. Main-session turns: 1 (this workflow).

## Sites

13 citations (`refs.json`). Found and left uncited (the source notes):

- `rust/guard/guide/08-guards-end.md` line 25: a guide row, retired per cluster.
- Root `CLAUDE.md` line 32, `builder/common.md` line 14, `page-session-rules.md` line 12 and the house-style readers
  (`house_style_hooks.rs`, `house_style_delta.rs`): `HOUSE_STYLE_CORRECTED.quotations_held`'s.
- Other readers of the marker, carrying no rule of this decision: gate core `quoted.rs`, coverage `words.rs` and `notes.rs`,
  `research_pointers.rs`, `spec_paths.rs`.

Faults filed, by the source notes and the held-faults step: 522 T95 (the escape read in text that touches no block).

## Verdicts' findings per run

The closing run was dispatched four times; its counts are read from each dispatch's transcript.

| run | process-format findings |
|---|---|
| format1 | 7 |
| format2 | 2 (no_always_true, no_duplication) |
| format3 | 0 |
| format-close, first | 2 (task_share_thresholds, scope_and_reason) |
| format-close, second | 1 (scope_and_reason) |
| format-close, third | 1 (no_duplication) |
| format-close, fourth | 0 |

process-drift: run 1, 13 claims, 3 DRIFTED; run 2, 5 claims, 2 DRIFTED; run 3, 4 claims, 2 DRIFTED; run 3 dispatched again,
2 claims, 1 DRIFTED (`shell`, known as 523 T37). The round arbiter ruled `accept` on the drift question
(`522-T09-GM_SOURCE_BLOCKS_UNEDITABLE-drift-ruling.md`).
