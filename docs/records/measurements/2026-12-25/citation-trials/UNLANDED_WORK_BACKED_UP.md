# Conversion: UNLANDED_WORK_BACKED_UP (526 T54), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/526-T54-sources.md`, `/diagram/.git/l7r-close-out/526-T54-*`. Tokens: `make spent
TASK="526 T54"`, as printed below; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T20:39:20Z to 2026-12-25T05:11:20Z = 512 min.

## Tokens

The builder's table and the close-out dispatches by agent type, as `make spent` printed them; this figures step is counted only as
far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light7/4d78d1c7-4dfe-4c20-9df2-9ace5a07e266.jsonl | 35 | 185,310 | 5,351,254 | 35,936 | 5,572,500 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 4 | 23 | 141,064 | 563,479 | 15,417 | 719,960 |
| verdict-apply | 7 | 35 | 106,266 | 519,582 | 17,618 | 643,466 |
| close-out-runner | 21 | 53 | 111,026 | 413,988 | 29,145 | 554,159 |
| process-drift | 2 | 7 | 112,247 | 189,517 | 11,988 | 313,752 |
| process-format | 4 | 8 | 132,182 | 47,924 | 17,642 | 197,748 |
| claims-triage | 1 | 2 | 11,328 | 10,265 | 1,085 | 22,678 |
| total | 39 | 128 | 614,113 | 1,744,755 | 92,895 | 2,451,763 |

Builder plus close-out dispatches = 8,024,263 tokens in 163 calls.

Main-session turns: 1 (this workflow). Stages that fell back: none.

## Sites

Found and left uncited (the source notes): the root `CLAUDE.md`'s stop-work line (its full text is
`docs/process/worktrees/part-3.md`); `NO_LOCAL_BRANCHES/` (another ident's).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 6 by its header, 7 BROKEN entries (terse_card, decisions_weighed, no_duplication, history_on_change, old_rules_kept 2, measurement_recorded) |
| format2 | 3 (terse_card, decisions_weighed, history_on_change) |
| format3 | 2 (decisions_weighed, no_duplication); `format3-new` holds the same 2 |
| format-close | 0 |
