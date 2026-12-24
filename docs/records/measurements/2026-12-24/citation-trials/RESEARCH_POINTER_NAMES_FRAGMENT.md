# Conversion: RESEARCH_POINTER_NAMES_FRAGMENT (524 T46), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/524-T46-sources.md`, `/diagram/.git/l7r-close-out/524-T46-format*.md`. Tokens:
`make spent TASK="524 T46"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T16:22:33Z to 2026-12-24T18:37:24Z = 135 min.

## Tokens

The tables as printed; this figures step is counted only as far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light2/c3c2c400-e415-4d06-887a-5e47f7ff3487/subagents/workflows/wf_ffb38119-cf9/agent-aa7fbad0fa5f70b82.jsonl (fix round) | 7 | 58,301 | 245,761 | 4,319 | 308,381 |
| /home/agent/.claude/projects/-diagram--worktrees-light2/c3c2c400-e415-4d06-887a-5e47f7ff3487/subagents/workflows/wf_ffb38119-cf9/agent-af7ce6ee428e111e9.jsonl (fix round) | 6 | 46,209 | 184,695 | 2,931 | 233,835 |
| /home/agent/.claude/projects/-diagram--worktrees-light3/5aa180c2-ba64-4024-99a1-f068ca94af53.jsonl | 28 | 196,682 | 4,041,763 | 34,718 | 4,273,163 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 31 | 82 | 205,519 | 647,193 | 40,094 | 892,806 |
| verdict-apply | 6 | 29 | 89,850 | 408,451 | 14,571 | 512,872 |
| fix-reader | 4 | 16 | 120,496 | 242,454 | 9,379 | 372,329 |
| process-drift | 2 | 7 | 102,696 | 165,265 | 13,579 | 281,540 |
| process-format | 4 | 8 | 112,361 | 48,104 | 16,407 | 176,872 |
| claims-triage | 1 | 2 | 11,852 | 8,686 | 1,794 | 22,332 |
| total | 48 | 144 | 642,774 | 1,520,153 | 95,824 | 2,258,751 |

Builder plus close-out dispatches = 7,074,130 tokens in 185 calls.

Stages that fell back: none. Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes):

- Makefile's fragment-move: it only calls `fragment_move.rs`, which is cited.
- land_filing's `held/rows.rs`: it calls `spec_rows.rs`, cited, and carries `LANDING_TAKES_FINISHED_WORK`'s.
- `claims/report.rs` line 71: a claim's own question path, the claims index's check.
- `.claude/agents`' "never a built page": what a reviewer opens, not what a pointer names.
- `research-doctrine.md` line 64 and `part-3.md` rows 41-44: descriptive tables, the full text cited in `part-4.md`.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 7 (no_duplication 2, old_rules_kept 2, reasons_sourced 1, rules_testable 1, scope_and_reason 1) |
| format2 | 4 (behavior_named 2, no_duplication 1, old_rules_kept 1) |
| format3 | 2 (behavior_named 1, reasons_sourced 1) |
| format3-new | 2 (the format3 findings again) |
| format-close | 1 (no_duplication) |
| format-close-new | 1 (the format-close finding again) |
