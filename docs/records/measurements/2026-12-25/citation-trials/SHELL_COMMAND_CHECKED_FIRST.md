# Conversion: SHELL_COMMAND_CHECKED_FIRST (524 T58), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/524-T58-sources.md`, `/diagram/.git/l7r-close-out/524-T58-*`. Tokens: `make spent TASK="524 T58"`;
in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T17:53:32Z to 2026-12-25T03:38Z = 584 min.

## Tokens

The tables as `make spent` printed them at 2026-12-25T03:38Z; this figures step is counted only as far as it had run then. Stages
that fell back: none.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light4/624407fb-d0fa-44dc-b4c8-c1a4c16600c7.jsonl | 38 | 220,767 | 6,411,643 | 46,574 | 6,678,984 |
| /home/agent/.claude/projects/-diagram--worktrees-light4/a45e7d5e-3882-43e1-b28b-2af6a07e7271.jsonl | 14 | 87,635 | 1,080,053 | 7,964 | 1,175,652 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 35 | 96 | 243,652 | 844,415 | 60,785 | 1,148,852 |
| verdict-apply | 4 | 23 | 104,485 | 424,605 | 16,312 | 545,402 |
| process-drift | 3 | 9 | 157,859 | 169,749 | 27,163 | 354,771 |
| fix-reader | 4 | 13 | 119,002 | 213,957 | 10,682 | 343,641 |
| process-format | 4 | 8 | 150,781 | 35,983 | 22,606 | 209,370 |
| claims-triage | 3 | 6 | 44,073 | 17,826 | 3,824 | 65,723 |
| total | 53 | 155 | 819,852 | 1,706,535 | 141,372 | 2,667,759 |

Builder plus close-out dispatches = 10,522,395 tokens in 207 calls.

Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes): `shared/tree_walk/src/tree/carried.rs` `fed_by` (a general walk);
`docs/process/efficiency-tooling/part-2.md` line 24 (descriptive, and stale: "four rules"); `spec_lint/appended.rs` (500 T17's check
of written lines, not this decision); guides 06 lines 24-25 and 08 line 41 (index rows, for their retirement);
`guard_file_hooks.rs` (its own ident's use of the shared walk).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 18 |
| format2 | 5 |
| format3 | 0 |
| format-close | 3 (behavior_named, no_duplication, rule_names) |

process-drift: run 1, 26 claims, 9 DRIFTED; run 2, 12 claims, 9 DRIFTED; run 3, 5 claims, 5 DRIFTED.
