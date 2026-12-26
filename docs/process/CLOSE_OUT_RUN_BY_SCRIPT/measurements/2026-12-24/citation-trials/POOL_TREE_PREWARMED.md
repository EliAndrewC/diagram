# Conversion: POOL_TREE_PREWARMED (523 T79), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T79-sources.md`, `/diagram/.git/l7r-close-out/523-T79-*.md`. Tokens:
`make spent TASK="523 T79"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T14:44:30Z to 2026-12-24T17:10:47Z = 146 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| bed8d642 (conversion, light2) | 18 | 137,873 | 1,893,263 | 18,782 | 2,049,918 |
| agent-a9bb5df534decd248 (fix round, light7) | 6 | 51,563 | 180,126 | 3,014 | 234,703 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 5 | 36 | 337,849 | 1,298,971 | 32,447 | 1,669,267 |
| verdict-apply | 10 | 50 | 172,435 | 716,162 | 23,898 | 912,495 |
| close-out-runner | 27 | 65 | 143,905 | 504,977 | 33,301 | 682,183 |
| process-format | 6 | 12 | 331,375 | 74,473 | 31,467 | 437,315 |
| claims-triage | 2 | 4 | 17,154 | 16,207 | 2,360 | 35,721 |
| total | 50 | 167 | 1,002,718 | 2,610,790 | 123,473 | 3,736,981 |

Builder plus close-out dispatches = 6,021,602 tokens in 191 calls. Main-session turns: 1 (this workflow). Stages that fell back:
none.

## Sites

From the source notes:

- Found: none. The code, tests, knobs and make target went with 519 T77 (run in `measurements/results/`). A citation of a
  retired ident is listed as owed.
- Not sites: `docs/process/audits/build-slot/part-3.md:47` and `audits/measurement-doc-reading/part-2.md:93` (past records);
  `builder_tree.rs:287` BASE `prewarm-base` (the last handout's commit, another decision's).
- Duplicates: none. The heal is `COMPILER_RUNS_SUPERVISED.heal_lock_bounded`'s.

Fix round 1 (524 T29) took the finding set aside on `task_share_thresholds`: no source gives the numbers, so the builder chose
each, marked GUESS. `docs/process/audits/builder-prewarm.md`'s `threshold:` line keeps its older wording; the finding does not
name it.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 7 |
| format2 | 1 (decisions_weighed) |
| format3 | 0 |
| format3-new | 1 (history_on_change) |

The `format3-new` file is dated 15:38Z, before this `format1` (16:58Z).
