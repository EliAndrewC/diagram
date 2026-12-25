# Conversion: STATIC_RUNS_PER_TASK (526 T50), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/526-T50-sources.md`, `/diagram/.git/l7r-close-out/526-T50-format*.md`. Tokens: `make spent
TASK="526 T50"`, as printed below; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T20:30:34Z to 2026-12-25T04:30:59Z = 480 min, the wait for the round arbiter's scope accept (04:28:05Z) included.

## Tokens

The builder's table and the close-out dispatches by agent type, as `make spent` printed them; this figures step is counted only as
far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light3/b4295f0c-bd05-46ef-bf99-3ab0e81b0388.jsonl | 33 | 190,544 | 4,750,365 | 36,897 | 4,977,806 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 34 | 90 | 164,998 | 660,155 | 39,421 | 864,574 |
| verdict-apply | 6 | 28 | 92,468 | 362,920 | 13,739 | 469,127 |
| fix-reader | 2 | 10 | 98,610 | 308,277 | 6,063 | 412,950 |
| process-drift | 4 | 12 | 114,640 | 155,766 | 14,895 | 285,301 |
| process-format | 4 | 8 | 114,870 | 47,832 | 16,838 | 179,540 |
| claims-triage | 4 | 8 | 41,262 | 32,659 | 4,677 | 78,598 |
| round-arbiter | 1 | 4 | 18,522 | 40,427 | 2,135 | 61,084 |
| total | 55 | 160 | 645,370 | 1,608,036 | 97,768 | 2,351,174 |

Builder plus close-out dispatches = 7,328,980 tokens in 193 calls.

Main-session turns: 1 (this workflow), then one builder resume that ran the record by hand under
`RULED=ask:STATIC_RUNS_PER_TASK-close-scope`. Stages that fell back: none.

## Sites

Cited before the conversion: only `static_runs_hooks.rs`, the ident bare. The sites found, as the source notes list them:

- `static_runs_hooks.rs`: `STATIC_RUNS_A_TASK`, `run_tree` -> `third_run_refused`; `bare_answer` -> `bare_closing_refused`;
  `is_run` -> `reached_runs_counted`; `runs` -> `count_from_landing`, `reached_runs_counted`, `whole_task_counted`
- `static_runs_hooks/order.rs`: `TOKEN`, `told` -> `foreground_closing_refused`; `decide` -> `closing_order_told`
- `event_log_hooks/fields.rs` (`own_t`), `scripts/gates/closing-checks.sh` (launch line), Makefile `closing-checks` ->
  `reached_runs_counted` (Makefile: `closing_order_told` too)
- Makefile `crate-checks` -> `third_run_refused`; `features/marks.rs`, `feature-work/part-3.md` -> `count_from_landing`
- `task_start/bundle.rs`, `feature-work/part-4.md` -> `whole_task_counted`
- `efficiency-tooling/part-4.md` -> `closing_order_told`, `foreground_closing_refused`; `builder/common.md` ->
  `foreground_closing_refused`

Left uncited (the source notes): the guide row in `rust/guard/guide/03-guards.md` (static-runs), to retire with its cluster.
Duplicates: none found (`BUILDER_STOPS_READY_TO_LAND.background_held` is the stop over a live run, another rule).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 13 (reasons_sourced 7, no_duplication 3, quantities_stated, rules_testable, scope_and_reason) |
| format2 | 5 (behavior_named 2, decisions_weighed, task_share_thresholds, reasons_sourced) |
| format3 | 0 |
| format-close | 1 (old_rules_kept) |
| format-close-new | 1 (the same old_rules_kept finding) |
