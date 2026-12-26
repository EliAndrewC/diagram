# Conversion: PYTHON_FUNCTION_STATEMENT_CAP (523 T84), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T84-sources.md`, `/diagram/.git/l7r-close-out/523-T84-format*.md`. Tokens:
`make spent TASK="523 T84"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T14:59:44Z to 2026-12-24T17:22:46Z = 143 min.

## Tokens

Fix rounds briefed to a builder: none in the tables; the fixes were the close-out's `verdict-apply` and `fix-reader` dispatches.
This figures step is counted only as far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light7/38d22a94-6d71-47c8-8ca5-ac9fe89a5de0.jsonl | 17 | 109,030 | 1,499,755 | 15,096 | 1,623,881 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 13 | 29 | 43,194 | 196,785 | 11,867 | 251,846 |
| verdict-apply | 3 | 15 | 36,976 | 192,790 | 7,702 | 237,468 |
| process-format | 3 | 6 | 63,136 | 40,377 | 10,544 | 114,057 |
| fix-reader | 1 | 4 | 31,861 | 59,113 | 3,214 | 94,188 |
| claims-triage | 1 | 2 | 3,607 | 10,267 | 475 | 14,349 |
| total | 21 | 56 | 178,774 | 499,332 | 33,802 | 711,908 |

Builder plus close-out dispatches = 2,335,789 tokens in 73 calls. Main-session turns: 1 (this workflow).

## Stages that fell back

None.

## Sites

Sites: none. No code or instructing document holds a rule of this decision (the source notes). Found and left uncited:

- `checks.rs` lines 116-131 (the path table arm): runs nothing; 524 T35.
- `rust-code.md` "Functions", `clippy.toml`, `rust/Cargo.toml`, `fn_length.rs`: they hold the Rust cap, another rule with no
  owner (524 T34); not cited here.
- 370 T05-T20 (splits, record), 383 T03 (the check's facts cached, its verdicts unchanged), 481 T12 and T16 (text moved): tasks
  holding no rule change.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 8 |
| format2 | 2 (decisions_weighed, why_no_ids) |
| format3 | 0 |
