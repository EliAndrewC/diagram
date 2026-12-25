# SESSION_WRITES_IN_OWN_TREE: conversion figures (524 T56)

- Wall clock: 536.0 min, from 2026-12-24T17:51:04Z to 2026-12-25T02:47:05Z.
- Main-session turns: 1 (this workflow).
- Stages that fell back: none.

## Tokens by agent type (`make spent TASK="524 T56"`)

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light7/2e944670-5f42-4bbd-a4b6-ea4ebb36d348.jsonl | 44 | 257,269 | 8,656,100 | 55,372 | 8,968,741 |
| /home/agent/.claude/projects/-diagram--worktrees-light7/46e0e812-8acb-4767-87fb-dba416235956.jsonl | 14 | 82,823 | 1,025,159 | 8,258 | 1,116,240 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 25 | 63 | 117,814 | 452,973 | 29,747 | 600,534 |
| verdict-apply | 4 | 19 | 83,496 | 303,422 | 12,367 | 399,285 |
| fix-reader | 2 | 8 | 59,022 | 161,002 | 4,964 | 224,988 |
| process-format | 3 | 6 | 136,239 | 28,449 | 20,215 | 184,903 |
| process-drift | 2 | 6 | 53,569 | 61,608 | 9,472 | 124,649 |
| round-arbiter | 1 | 4 | 27,519 | 49,304 | 2,500 | 79,323 |
| claims-triage | 2 | 4 | 21,946 | 11,826 | 2,013 | 35,785 |
| total | 39 | 110 | 499,605 | 1,068,584 | 81,278 | 1,649,467 |

Builder plus close-out dispatches = 11,734,448 tokens in 168 calls.

## Sites found and left uncited (the source notes, `524-T56-sources.md`)

- `efficiency-tooling/part-2.md` (descriptive, no site)
- the `Makefile` `guard` target (a second hold on make in the main tree, not this decision's text)
- `corpus_replayed` (its site is in the suite alone: a test, no citation)

## Duplicates

- `tree/git.rs` also cites `WHO_MAY_WRITE_WHERE.git_writes_placed` (a builder's git write), another rule on the same table.

## Verdicts' findings per run (`524-T56-format*.md`)

| verdict | findings |
|---|---|
| format1 | 11 |
| format2 | 4 |
| format3 | 0 |
