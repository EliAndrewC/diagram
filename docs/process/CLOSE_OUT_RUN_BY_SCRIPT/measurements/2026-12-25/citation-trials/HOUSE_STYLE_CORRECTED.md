# Conversion figures: `HOUSE_STYLE_CORRECTED` (standalone S1010, trial 12)

## Wall clock

216.9 minutes, from 2026-12-25T17:59:10Z to 2026-12-25T21:36:04Z.

Of these, 155.3 minutes no builder worked: the tree stood held for S1554's fix to `make procedure-close`, from the first
close-out session's last record (2026-12-25T18:46:25Z) to the second's first (2026-12-25T21:21:43Z). Worked: 61.6 minutes.

## Tokens (`make spent TASK="standalone S1010"`, as printed)

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light1/0ac61205-764e-48ce-ba58-d44297ae6234/subagents/workflows/wf_27a4199d-440/agent-aa0edb6d7a4b441c2.jsonl (fix round) | 11 | 107,460 | 710,566 | 8,494 | 826,520 |
| /home/agent/.claude/projects/-diagram--worktrees-light1/0ac61205-764e-48ce-ba58-d44297ae6234/subagents/workflows/wf_27a4199d-440/agent-aa0fc75a906e8b335.jsonl (fix round) | 7 | 71,903 | 257,095 | 4,611 | 333,609 |
| /home/agent/.claude/projects/-diagram--worktrees-light1/1efe620e-422d-49be-b650-eb6800161313.jsonl | 16 | 71,445 | 1,104,146 | 7,039 | 1,182,630 |
| /home/agent/.claude/projects/-diagram--worktrees-light2/0ceb078c-4619-4711-ad4c-ae143f320941.jsonl | 27 | 165,646 | 3,362,407 | 26,825 | 3,554,878 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 47 | 130 | 358,237 | 1,141,261 | 77,037 | 1,576,535 |
| fix-reader | 5 | 28 | 260,949 | 992,844 | 24,863 | 1,278,656 |
| verdict-apply | 7 | 39 | 158,270 | 678,229 | 23,213 | 859,712 |
| process-drift | 4 | 12 | 206,858 | 196,570 | 32,123 | 435,551 |
| process-format | 6 | 12 | 241,028 | 47,184 | 28,094 | 316,306 |
| claims-triage | 4 | 9 | 118,126 | 72,809 | 10,009 | 200,944 |
| round-arbiter | 1 | 4 | 17,377 | 45,155 | 2,650 | 65,182 |
| total | 74 | 234 | 1,360,845 | 3,174,052 | 197,989 | 4,732,886 |

Builder plus close-out dispatches = 10,630,523 tokens in 295 calls.

## Stages that fell back

None.

## Sites found and left uncited

The source notes (`standalone-S1010-sources.md`) give no new site: every rule stays cited where 495 T97 and T98 cited it. The
conversion's own notes (`495-T97-sources.md`) list these as left uncited:

- `rust/guard/shared/hooks/src/guards/house_style_words.tsv` (no comment form; the table `american_spellings` reads).
- `rust/guard/src/guards/case_tables/house_style_cases.rs` (the suite's case table, a test; its cases run by
  `tests/hooks/test-house-style-hooks.sh`, which carries the `Asserts` lines).
- `rust/guard/src/suite_tools/bench.rs` (`make hookbench`'s replay is any guard's tool; the Makefile help line is the site).
- The instructions restating the house style (root `CLAUDE.md`, `scripts/container/builder/common.md`,
  `scripts/container/page-session-rules.md`, nine `.claude/agents/` files), filed 495 T99.

Not sites, by the same notes: `verdict-apply.md`, `close-out.js`, `process-decision-conversion.md`, the verdict-apply procedure and
`efficiency-tooling/part-2.md`, which run or describe `check house-style-delta` and do not carry its rule.

## Sites missed, and duplicates

No missed site is recorded in the source notes. Duplicates: none (`495-T97-sources.md`).

## Verdict findings per run

- Run 1 (`standalone-S1010-format1.md`): 13 findings (`no_duplication` 4, `rules_testable` 4, `decisions_weighed` 1,
  `quantities_stated` 1, `history_on_change` 1, `old_rules_kept` 1, `scope_and_reason` 1).
- Run 2 (`standalone-S1010-format2.md`): 5 findings (`old_rules_kept` 2, `scope_and_reason` 2, `no_duplication` 1).
- Run 3 (`standalone-S1010-format3.md`): 2 findings (`no_duplication` 1, `quantities_stated` 1); `standalone-S1010-format3-new.md`
  holds 2 on new ground, the same two rules.
- Closing run (`standalone-S1010-format-close.md`): 0 findings, and 0 in `standalone-S1010-format-close-new.md`. The round
  arbiter's ruling on the closing run (`standalone-S1010-HOUSE_STYLE_CORRECTED-format-close-ruling.md`): `continue`.

## Changes to the procedure the run shows

- A standalone task's conversion could not be handed in until S1505 (its close-out had nowhere to be filed).
- `check house-style-delta` was left red on two `process-drift` notes in `docs/process/claims-index.json`, outside the fix round's
  files: the check pairs backticks over the whole JSON file, and a note cut inside a code span puts the pairing out.

## Main-session turns

1 (this workflow).
