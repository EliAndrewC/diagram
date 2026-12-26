# Conversion: HOST_REPO_NO_GIT_WRITES (522 T67), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T67-sources.md`, `/diagram/.git/l7r-close-out/522-T67-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T11:15:31Z to 2026-12-24T12:21Z = 66 min.

## Tokens

The builder's session is a top-level transcript of the `light5` tree, not a subagent one (task head `BUILDER-BRIEF 522 T67
KIND=fix`); no other builder transcript opens with this task.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| c5cfad19 | 27 | 149,718 | 3,246,791 | 28,008 | 3,424,517 |

Close-out dispatches, by agent type, in the one workflow run (`wf_28f67d65-bc6`); this figures step is counted only as far as it
had run when measured. General-purpose stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 21 | 49 | 103,984 | 349,639 | 18,568 | 472,191 |
| verdict-apply | 3 | 14 | 32,131 | 165,828 | 6,463 | 204,422 |
| fix-reader | 2 | 7 | 42,190 | 94,251 | 3,811 | 140,252 |
| process-format | 3 | 6 | 54,101 | 40,153 | 9,081 | 103,335 |
| process-drift | 1 | 2 | 42,953 | 13,617 | 4,281 | 60,851 |
| total | 30 | 78 | 275,359 | 663,488 | 42,204 | 981,051 |

Builder plus close-out dispatches = 4,405,568 tokens in 105 calls. Main-session turns: 1 (this workflow).

## Sites

Cited (the source notes): `rust/guard/tree_rules/src/guards/repo_safety_hooks.rs`, `docs/process/worktrees/part-2.md`,
`part-3.md`, `part-5.md`, `docs/process/feature-work.md`, `scripts/container/builder/common.md` and
`scripts/container/page-session-rules.md`.

Found and left uncited (the source notes):

- root `CLAUDE.md` line 21: its git half is in `worktrees/part-2.md`; its "nothing edited" is no rule of this decision.
- `docs/guidance/research/research-doctrine/part-3.md` row 62: a descriptive table row.
- `rust/guard/guide/03-guards.md` line 66: a descriptive row kept for the guides' retirement.
- `gm_tree_hooks.rs`: `GM_ASSISTANT_TREE_UNWRITTEN`'s own pointer.

Sites missed: none recorded at the time of measuring. Duplicates: none.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 6 (no_always_true, no_duplication 2, quantities_stated, old_rules_kept, rules_testable) |
| format2 | 0 |
| format-close | 2 (no_duplication, reasons_sourced) |

`522-T67-facts1.md` completes 2 of format1's findings (quantities_stated, rules_testable) from the code; it is no further run.

process-drift: one run, 13 claims, 11 IN-STEP, 2 DRIFTED (both fixes to code, filed as 523 T59).

## Changes the run shows the procedure needs

None recorded in the source notes. Filed by the run: 523 T59 (the guard's faults) and 523 T61 (`make doc-checks` red on a stale
baseline row).
