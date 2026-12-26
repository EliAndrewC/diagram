# Conversion: TARGET_TIME_RATCHETED (526 T51), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/526-T51-sources.md`, `/diagram/.git/l7r-close-out/526-T51-*`. Tokens: `make spent
TASK="526 T51"`, as printed below; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T20:32:29Z to 2026-12-25T05:26:38Z = 534 min.

## Tokens

The builder's table and the close-out dispatches by agent type, as `make spent` printed them; this figures step is counted only as
far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light2/8880fe11-4788-4b7e-8a1b-234f3b3decf8/subagents/workflows/wf_2304eb68-092/agent-ab966bdb8266c3ba9.jsonl (fix round) | 11 | 85,549 | 607,534 | 7,148 | 700,231 |
| /home/agent/.claude/projects/-diagram--worktrees-light4/229a1f43-a1a7-4e6c-9a1b-6fbe7dcb0e49.jsonl | 33 | 196,523 | 5,279,918 | 37,189 | 5,513,630 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 29 | 80 | 158,144 | 597,428 | 35,886 | 791,458 |
| verdict-apply | 5 | 27 | 99,132 | 419,002 | 16,768 | 534,902 |
| fix-reader | 3 | 12 | 112,371 | 348,142 | 12,366 | 472,879 |
| process-drift | 4 | 12 | 73,359 | 122,501 | 15,506 | 211,366 |
| process-format | 4 | 8 | 110,739 | 48,137 | 19,951 | 178,827 |
| claims-triage | 4 | 8 | 37,563 | 35,608 | 3,701 | 76,872 |
| total | 49 | 147 | 591,308 | 1,570,818 | 104,178 | 2,266,304 |

Builder plus close-out dispatches = 8,480,165 tokens in 191 calls.

Main-session turns: 1 (this workflow). Stages that fell back: none.

## Sites

Found and left uncited (the source notes): `docs/settings/ratchets.json` (`baseline_pinned`, `target_is_a_row`; JSON has no
comment); `run_plausible.rs` (it reads a baseline for its own floor, no rule of this decision).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 15 (no_duplication 5, decisions_weighed 2, reasons_sourced 2, task_share_thresholds, quantities_stated, history_on_change, old_rules_kept, rules_testable, scope_and_reason) |
| format2 | 5 (decisions_weighed 2, no_duplication 2, why_no_ids) |
| format3 | 0 |
| closing run (format-close) | 2 (no_duplication, reasons_sourced); both sorted as new ground (format-close-new) |
