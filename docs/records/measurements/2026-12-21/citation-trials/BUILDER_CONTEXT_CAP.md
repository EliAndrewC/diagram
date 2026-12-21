# Conversion trial 13: BUILDER_CONTEXT_CAP (500 T04), 2026-12-21

Sources: `/diagram/.git/l7r-handoffs/500-T04-sources.md`, `/diagram/.git/l7r-close-out/500-T04-format*.md`, `/diagram/.git/l7r-reports/500-T04.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output). Task heads: `make prompt-head`.

## Wall clock

Brief (the builder transcript's first record) 2026-12-21T04:15:45Z to now, 2026-12-21T14:34:47Z = 619.0 min, most of it the close-out standing stopped at step 5. Working time, measured from the transcripts' first and last records: the builder 04:15:45Z to 04:44:36Z = 28.8 min; the close-out workflow 05:25:24Z to 06:25:55Z = 60.5 min; the record step by hand 14:27:40Z to 2026-12-21T14:34:47Z = 7.1 min; 96.4 working min in all.

## Tokens

Builder (the one transcript opening "BUILDER-BRIEF 500 T04 ", `~/.claude/projects/-diagram--worktrees-light2/c4c69215-4bb4-4e79-bb7e-d5385ed7fc89.jsonl`, a top-level session; no fix round had a builder of its own; 500 T17's builder, which took staging's tip into light2 for this close-out, opens "BUILDER-BRIEF 500 T17" and is not counted):

| builder | transcript | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| the conversion | `c4c69215-4bb4-4e79-bb7e-d5385ed7fc89.jsonl` | 92 | 214,909 | 14,464,554 | 61,075 | 14,740,538 |

Close-out dispatches (26 transcripts opening "CLOSE-OUT 500 T04 BUILDER_CONTEXT_CAP", agent type from each one's `.meta.json`), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 18 | 38 | 96,901 | 203,158 | 18,846 | 318,905 |
| verdict-apply | 3 | 23 | 83,536 | 377,830 | 15,521 | 476,887 |
| process-format | 3 | 12 | 140,261 | 258,489 | 21,634 | 420,384 |
| fix-reader | 1 | 16 | 34,170 | 310,263 | 10,030 | 354,463 |
| process-drift | 1 | 3 | 23,994 | 26,429 | 4,247 | 54,670 |
| total | 26 | 92 | 378,862 | 1,176,169 | 70,278 | 1,625,309 |

Stages that fell back to general-purpose (485 T145): none. The record step's own transcript (this hand-run session) is not in the table.
Builder plus close-out dispatches = 16,365,847 tokens in 184 turns (92 builder, 92 close-out). Main-session tokens not measured.

## Sites

Found and cited (from the source notes, 22 citations in refs.json): context.rs CAP_TOKENS (cap, idle_shared), headless (builders_only), usage_of (own_iteration); context_cap_hooks.rs CONTEXT_CAP_TOKENS (cap), builder_of (builders_only), resume (resume_refused), seat and is_handoff (handoff_exit); band.rs CEILING_TOKENS and judge (wrap_up_band); split.rs TOKEN and is_code (stop_point_split), spawn (no_sub_agent); named.rs (handoff_exit); own.rs (resume_refused, handoff_exit); set_down_hooks/stalls.rs Stall.capped (idle_shared); Makefile context-ok (cap). The three backticked citations before were rewritten bare.

Found and left uncited (with why):
- context.rs TAIL_BYTES: citing it drops its row from `docs/settings/process-citation-baseline.jsonl`, outside the conversion's scope; its rule is cited at usage_of.
- `scripts/container/builder/common.md` lines 38 and 158 (stop_point_split, wrap_up_band, no_sub_agent): the three lines took it to 20,153 bytes, over make quick's md-size bar (19,996 at base). Filed as 500 T08.
- builder_stop_hooks.rs line 192: BUILDER_STOPS_READY_TO_LAND's rule reading this cap; that ident's site.
- task_brief builder_brief.rs line 47 and lane builder_brief.rs line 315: BUILDER_BRIEF_FROM_TOOLING's; split.rs is_code is where the rule decides.
- measure_time progress/render.rs line 50: descriptive.
- `docs/process/procedures/process-decision-conversion.md` line 54: procedures/ is refused in a conversion's diff.
- `docs/process/audits/builders-context-cap.md`, `process-decisions/part-3.md`, `rust/guard/guide/03-guards.md` lines 15 and 18: descriptive records and guide rows, no site.
- `make process-history-gaps`: 27 ids called no change.

Sites missed (found later by a check or review): none recorded; process-drift ruled 19 of 19 claims IN-STEP.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 (`500-T04-format1.md`) | 12 by its header (BROKEN lines: decisions_weighed, no_duplication x2, task_share_thresholds x2, quantities_stated, history_on_change, reasons_sourced x2, rules_testable x2, scope_and_reason) |
| format2 (`500-T04-format2.md`) | 4 (decisions_weighed, no_duplication, task_share_thresholds x2) |
| format3 (`500-T04-format3.md`) | 0 |

Facts (`500-T04-facts1.md`, 2 findings) and process-drift (`500-T04-drift1.md`, 19 IN-STEP) ran once each; format3's verdict closed the format runs.

## Main session

Main-session turns: 1 (this workflow), plus the record step (tick, ledger, figures, filing), run by hand from the paperwork tree `/diagram/.worktrees/paperwork-close-out-500-T04` after the workflow stopped at step 5 in the pool tree light2 (make tick refused there; fixed since by 500 T21 and T28).
