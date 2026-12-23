# Conversion: CLAIMS_REFUSAL_ROUTED_EARLY (502 T76), 2026-12-23

Sources: `/diagram/.git/l7r-handoffs/502-T76-sources.md`, `/diagram/.git/l7r-close-out/502-T76-*.md`. Tokens: `make spent TRANSCRIPT=<file>`
(in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-22T23:38:49Z to 2026-12-23T04:23Z = 285 min. Idle stretches were not measured, so all of it is counted as working time.
Main-session turns: 1 (this workflow).

## Tokens

Builder: one transcript's task head opens "BUILDER-BRIEF 502 T76 " (`KIND=fix`), a light session's own,
`~/.claude/projects/-diagram--worktrees-light3/cc478878-2d24-49b0-8b3c-13fe6141021d.jsonl`; no `subagents/agent-*.jsonl` has that head.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| cc478878 | 50 | 209,457 | 8,328,733 | 47,485 | 8,585,675 |

Close-out dispatches (heads opening "CLOSE-OUT 502 T76 CLAIMS_REFUSAL_ROUTED_EARLY", on the first or second line), by agent type; this
figures step, still running, is not in them. Stages that fell back to general-purpose: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| verdict-apply | 7 | 46 | 183,951 | 641,695 | 23,233 | 848,879 |
| close-out-runner | 30 | 69 | 145,509 | 431,523 | 29,600 | 606,632 |
| fix-reader | 3 | 15 | 129,957 | 385,272 | 13,086 | 528,315 |
| process-drift | 3 | 11 | 74,192 | 162,757 | 11,239 | 248,188 |
| process-format | 5 | 10 | 141,482 | 46,758 | 18,312 | 206,552 |
| round-arbiter | 1 | 4 | 18,225 | 45,021 | 1,996 | 65,242 |
| claims-triage | 2 | 4 | 13,880 | 18,255 | 808 | 32,943 |
| total | 51 | 159 | 707,196 | 1,731,281 | 98,274 | 2,536,751 |

Builder and close-out together: 11,122,426 tokens.

## Sites

Sites found (from the source notes), none cited before the conversion:

- `rust/gate/crates/land_run/src/claims_wait.rs` (the ident cited for the file; its rules not)
- `rust/gate/crates/land_run/src/cheap.rs`, `cheap_refusals`' claims branch
- `rust/gate/crates/land_run/src/lib.rs`, `CLAIMS_WAIT_S`, `CLAIMS_POLL_S`
- `rust/gate/crates/claims/src/claims/flight.rs`, `MAX_AGE_S`
- `scripts/container/builder/common-end.md`, the hand-in bullet's first-pass refusal

Left uncited:

- `rust/gate/crates/claims/src/claims/commands.rs` lines 349, 499, 619 (calls of `mark` and `clear`; the rule is carried at `flight.rs`)
- `rust/gate/crates/lane_snapshot/src/run/snapshot/claims_owed.rs` and `rust/gate/crates/lane_batch/src/run/again.rs` `claims_stopped`
  (the lane's own behaviors, outside this decision's code, their owner unsettled)
- `scripts/gates/claims-gate.sh` (RESEARCH_CLAIMS_CHECKED's)

## Verdict findings per run (BROKEN)

| run | findings |
|---|---|
| format1 | 12 (decisions_weighed 4, no_duplication 3, reasons_sourced 2, history_on_change 1, rules_testable 1, scope_and_reason 1) |
| format2 | 2 (history_on_change, rules_testable) |
| format3 | 0 |
| format-close | 2 (reasons_sourced, scope_and_reason) |
| format-close-new (the closing run's sort) | 2 (the same two items) |
| format-close2 | 0 |
