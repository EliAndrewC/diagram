Work that broke something is not done and does not land until the break is mended, taken out or waived

- `regression_blocks`: anything that passed before a change and fails after it - a test, a map, a seed, a rate - keeps the work from
  being called done and from landing, however small and though the change mends more than it breaks.
- `baseline_measured`: what passed before is measured on the unchanged code, in a detached worktree. It is not remembered, and not
  found by stashing.
- `older_failure_apart`: a failure that stood before the change does not block it. It is still mended or filed
  (`DEFECTS_FIXED_WHERE_FOUND`).
- `three_exits`: mend it; take the change out, with a written account of why it cannot be mended; or ask the round arbiter for a waiver
  of that one regression (`make arbiter-ask`), after a real attempt. Until then the work stays committed in its tree, unpushed.

**Refused** by `scripts/gates/cohort-gate.sh`, on gated pushes alone:

- `cohort_required`: with the port switch at `integrated`, engine work lands only with a cohort rolled on it: seeds 1 to 48 (the GM's
  number) and the pinned rows. A seed that newly fails, fails worse, or fails with no baseline is refused. A push changing `rust/` has
  these as notes and needs a passing Rust stage gate record. Nothing writes either record now.
- `fresh_rate_printed`: 48 seeds from a start that moves with the engine are rolled too; their failure rate is printed, never refused.
- `off_at_rust_only`: at `rust-only`, as now (`make switches`), no landing owes a cohort.
- `cohort_escape`: `COHORT_OK="<reason>"` passes this gate; it waives no regression (`three_exits`).

**Asked, not refused**, with no escape:

- `regression_asked`: item 10 of part C of `docs/process/approach-checklist.md`. A red test is refused by `PUSH_NEEDS_GREEN_GATE`.
