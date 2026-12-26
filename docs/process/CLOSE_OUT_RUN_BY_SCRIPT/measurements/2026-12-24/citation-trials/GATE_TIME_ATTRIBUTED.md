# Conversion: GATE_TIME_ATTRIBUTED (522 T04), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T04-sources.md`, `/diagram/.git/l7r-close-out/522-T04-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T06:58:39Z to 2026-12-24T09:14Z = 136 min.

## Tokens

The builder's session is a top-level transcript of the `light4` tree, not a subagent one.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 092f887d | 36 | 176,397 | 4,897,287 | 30,342 | 5,104,026 |

Close-out dispatches, by agent type, in the one workflow run (`wf_4139023d-b5a`); this figures step is counted only as far as it
had run when measured. General-purpose stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 27 | 65 | 146,472 | 585,514 | 28,548 | 760,534 |
| fix-reader | 2 | 11 | 118,948 | 467,796 | 9,664 | 596,408 |
| verdict-apply | 4 | 20 | 55,443 | 241,182 | 9,772 | 306,397 |
| process-format | 4 | 8 | 85,274 | 47,723 | 13,426 | 146,423 |
| process-drift | 1 | 2 | 21,859 | 13,708 | 2,977 | 38,544 |
| claims-triage | 1 | 2 | 3,422 | 10,384 | 751 | 14,557 |
| total | 39 | 108 | 431,418 | 1,366,307 | 65,138 | 1,862,863 |

Builder plus close-out dispatches = 6,966,889 tokens in 144 calls. Main-session turns: 1 (this workflow).

## Sites

Found, none citing a rule before the conversion (`ran.rs`'s constant cited the ident), each cited since (the source notes):

- `measure_where` `where_time.rs`: `window_class` (between_turns_apart), `carry` (time_by_piece).
- `where_time/columns.rs`: `PHASE_COLUMNS` (compile_by_crate), `category` (time_by_piece).
- `where_time/columns/ran.rs`: `NOOP_BELOW_S` and `Ran::worked` (noop_told).
- `where_time/columns/flight.rs`: `Flight::book` (between_turns_apart).
- `measure_time` `task_time/listed.rs`: `listing` (compile_by_crate).
- `rustc` `phase.rs`: `compiled` (noop_told).

Left uncited: `docs/process/measurement/` (it describes the reports and instructs on no rule) and the Makefile's `where-time`
line (a description). Missed: none recorded. Duplicates: none recorded. Changes to the procedure: none recorded.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 13 (no_duplication, task_share_thresholds 2, old_rules_kept, reasons_sourced 6, rules_testable, scope_and_reason 2) |
| format2 | 2 (decisions_weighed, no_duplication) |
| format3 | 0 |
| format-close | 1 (task_share_thresholds) |

process-drift: one run, 9 claims, 1 DRIFTED (`Ran::worked`, the code's fault, filed as 523 T04).
