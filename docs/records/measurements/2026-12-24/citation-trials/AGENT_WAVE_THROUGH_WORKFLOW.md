# Conversion: AGENT_WAVE_THROUGH_WORKFLOW (519 T85), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T85-sources.md`, `/diagram/.git/l7r-close-out/519-T85-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T04:44:09Z to 2026-12-24T07:31Z = 167 min.

## Tokens

The builder's session is a top-level transcript of the `light1` tree, not a subagent one; its brief line reads `KIND=fix`. It is
the one builder transcript found whose task head opens `BUILDER-BRIEF 519 T85 `.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 601dff55 | 29 | 202,373 | 4,623,601 | 38,367 | 4,864,341 |

Close-out dispatches, by agent type, in the 1 workflow run (`wf_811a6c55-f00`); this figures step is counted only as far as it
had run when measured. Stages that fell back to general-purpose: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 32 | 82 | 158,679 | 669,737 | 38,157 | 866,573 |
| fix-reader | 2 | 13 | 132,019 | 408,022 | 13,595 | 553,636 |
| verdict-apply | 7 | 33 | 98,833 | 434,413 | 14,762 | 548,008 |
| process-format | 4 | 8 | 142,518 | 35,835 | 18,314 | 196,667 |
| process-drift | 2 | 6 | 63,003 | 68,610 | 9,967 | 141,580 |
| round-arbiter | 1 | 4 | 28,410 | 49,465 | 4,047 | 81,922 |
| claims-triage | 1 | 2 | 12,495 | 6,013 | 530 | 19,038 |
| total | 49 | 148 | 635,957 | 1,672,095 | 99,372 | 2,407,424 |

Builder plus close-out dispatches = 7,271,765 tokens in 177 calls. Main-session turns: 1 (this workflow).

## Sites

30 citations in 9 files (`refs.json`, as the close-out left it). Found and left uncited (the source notes):

- `.claude/workflows/check-wave.js`: no comment form is read for `.js` (`comment_form/opener.rs`).
- The root `CLAUDE.md`'s "ONE check-wave Workflow call": carried by `docs/process/reviews/part-1.md`.
- Feature-work `part-2` and `part-4`: descriptive.
- `handle.rs` `concerns`: a caller of `wave_waits`.

Sites missed: none found in the close-out's verdicts read for these figures. Duplicates: the source notes name none. History gaps
with no rule changed (source notes): 405 T131, 451 T240, T334, T335, 483 T14.

Faults: 522 T55 (`WAVE_ESCAPE` and `waved` in `agent_prefix_hooks.rs` disagree with the text, which stands).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 9 (decisions_weighed, no_duplication, quantities_stated, history_on_change 2, rules_testable 2, scope_and_reason 2) |
| format2 | 3 (history_on_change, reasons_sourced, rules_testable) |
| format3 | 1 (no_duplication), on new ground |
| format-close | 3 (decisions_weighed, no_duplication, old_rules_kept); round arbiter: `accept`, findings waived for this close |

Process-drift: run 1, 30 claims, 27 IN-STEP and 3 DRIFTED; run 2, 2 claims, both IN-STEP.

## Changes to the procedure

None read from the source notes or the hand-in. Owed by the session on the arbiter's ruling
(`519-T85-AGENT_WAVE_THROUGH_WORKFLOW-format-close-ruling.md`): one task row, in 519 or 522, for two text repairs to the directory.
