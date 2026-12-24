# Conversion: FEATURE_CLOSES_WITH_REPORT (519 T95), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T95-sources.md`, `/diagram/.git/l7r-close-out/519-T95-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T06:07:10Z to 2026-12-24T07:49Z = 102 min. It is elapsed time, idle time between the runs included.
Main-session turns: 1 (this workflow).

## Tokens

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| builder | 1 | 44 | 227,503 | 7,968,445 | 39,505 | 8,235,453 |
| close-out-runner | 15 | 33 | 46,520 | 204,759 | 12,912 | 264,191 |
| verdict-apply | 3 | 16 | 44,580 | 202,263 | 7,696 | 254,539 |
| fix-reader | 1 | 6 | 61,123 | 158,406 | 5,519 | 225,048 |
| process-format | 3 | 6 | 69,840 | 34,213 | 9,900 | 113,953 |
| process-drift | 1 | 3 | 50,620 | 58,630 | 3,392 | 112,642 |
| claims-triage | 1 | 2 | 7,888 | 5,900 | 705 | 14,493 |
| total, close-out | 24 | 66 | 280,571 | 664,171 | 40,124 | 984,866 |
| total, with builder | 25 | 110 | 508,074 | 8,632,616 | 79,629 | 9,220,319 |

The builder is a light builder's session of its own (tree light4), with no subagent transcripts. This figures dispatch is not
counted. Stages that fell back to general-purpose: none.

## Sites

From the source notes. Cited before the conversion: `closing.rs` and `archive/report.rs`, both bare. Found:

- reviews `closing.rs`: header (`every_route_asks`); `GRANDFATHERED` and `reasons()` (`earlier_closed_exempt`); `carries()` and
  `first_reasons()` (`carried_key_held`); `first_reasons()` (`report_stands`);
- cohort `close_check.rs` `push_reasons` (`every_route_asks`) and `write_grandfathered` (`earlier_closed_exempt`); `push.rs`, the
  closing row (`every_route_asks`, `push_escape`);
- task_tick `tick.rs` `closing()`, reviews `gm_review.rs` `close_reasons()`, records `features.rs` `state_parts`, the GM-box arm
  (`every_route_asks`);
- land_run `cheap.rs` `push_refusal` and `scripts/sync-with-main.sh` `push_cmd` (`push_escape`);
- records `archive/report.rs` `INLINE` (`large_report_cut`);
- `docs/process/feature-work/part-3.md`, "Every feature ends with" (`every_route_asks`, `report_stands`, `carried_key_held`).

Found and left uncited:

- land_hand_in `closing_report.rs` (the tools write the report at a closing tick, 468 T148, 486 T15): a behavior no card rule
  names, its owner unsettled;
- `file_staged/held/closing.rs`: `LANDING_TAKES_FINISHED_WORK.filing_holds_back`'s, cited there;
- the Makefile's `feature-report` help line for `WRITE=1`: descriptive.

Missed sites (found later by a check or a review): none found; `process-drift` run 1 judged every claim it was given IN-STEP.
Duplicates: none.

## Verdicts' findings per run

The saved verdicts, `/diagram/.git/l7r-close-out/519-T95-format*.md`.

| verdict | process-format findings |
|---|---|
| format1 | 6 (decisions_weighed, no_always_true, quantities_stated, history_on_change, reasons_sourced, rules_testable) |
| format2 | 2 (task_share_thresholds, history_on_change) |
| format3 | 0 |

## Changes the run shows the procedure needs

None named in the source notes. The notes record one open tooling fix, `ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held`'s.
