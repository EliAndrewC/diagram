# Conversion: MODAL_ENTRY_DRIFT_CHECKED (523 T10), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T10-sources.md`, `/diagram/.git/l7r-close-out/523-T10-*`. Tokens:
`make spent TASK="523 T10"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T12:48:10Z to 2026-12-24T14:30Z = 102 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light2/35496925-a9c9-4aea-8b6e-d7cf98c76b0e/subagents/workflows/wf_41bc817b-4d9/agent-aec121ffac2df81ea.jsonl (fix round) | 5 | 48,087 | 134,076 | 2,568 | 184,731 |
| /home/agent/.claude/projects/-diagram--worktrees-light7/778e6c0d-9320-48ce-8787-42dd96f6700a.jsonl | 39 | 260,620 | 7,729,179 | 45,286 | 8,035,085 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 24 | 53 | 114,483 | 366,086 | 29,261 | 509,830 |
| fix-reader | 1 | 6 | 78,122 | 230,358 | 6,216 | 314,696 |
| verdict-apply | 3 | 14 | 56,296 | 208,643 | 10,014 | 274,953 |
| process-drift | 1 | 4 | 76,713 | 152,450 | 7,830 | 236,993 |
| process-format | 4 | 8 | 121,868 | 54,047 | 21,570 | 197,485 |
| total | 33 | 85 | 447,482 | 1,011,584 | 74,891 | 1,533,957 |

Builder plus close-out dispatches = 9,753,773 tokens in 129 calls.

Main-session turns: 1 (this workflow). Stages that fell back: none. This figures step is counted only as far as it had run
when measured.

## Sites

Found and cited (the source notes):

- `rust/gate/crates/owed/src/record/`: `entry.rs`, `owed.rs`, `modals.rs`, `modals/labeled.rs`, `triage.rs`, `triage/change.rs`
- `rust/gate/crates/bundle/src/record/bundle/modal.rs`, `rust/gate/crates/registry/src/headings.rs`,
  `rust/gate/crates/cohort/src/push.rs`
- `scripts/gates/entry-gate.sh`
- `.claude/agents/`: `entry-drift.md`, `modal-form.md`, `modal-research.md`, `modal-triage.md`
- `docs/guidance/maps/modals/page-moved.md`, `research/record-checks.md`, `research/editing-the-record.md`

Left uncited, with why (the source notes): `page_check_reports` has no site (the Makefile's `page-check` does not do it);
`scripts/sync-with-main.sh` (line 510) and `land_run/src/cheap.rs` only list the gate;
`research-record-rules/part-3.md` keeps the why and names `page-moved.md` as operative.

Duplicates: `scripts/gates/entry-gate.sh` (`reason_covers_sweep`, `push_refuses`) cites `RECORD_CHECKS_OWED_BY_WORDS` first.

Missed: none seen; the 4 DRIFTED claims of process-drift run 1 stand in files listed above. Changes to the procedure: none
identified by this step.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 18 (no_duplication 5, old_rules_kept 3, quantities_stated 2, history_on_change 2, rules_testable 2, scope_and_reason 2, decisions_weighed, no_always_true) |
| format2 | 2 (reasons_sourced, why_no_ids) |
| format3 | 0 |
| format-close | 0 |
