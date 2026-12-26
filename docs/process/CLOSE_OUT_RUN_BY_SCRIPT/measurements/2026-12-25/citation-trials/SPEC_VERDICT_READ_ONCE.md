# Conversion: SPEC_VERDICT_READ_ONCE (524 T59), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/524-T59-sources.md`, `/diagram/.git/l7r-close-out/524-T59-*`. Tokens: `make spent
TASK="524 T59"`, as printed below; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T17:47:51Z to 2026-12-25T01:37Z = 470 min.

## Tokens

The builder's table and the close-out dispatches by agent type, as `make spent` printed them; this figures step is counted only as
far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light1/054b753c-e3d4-40b2-a758-9f267e6285f5.jsonl | 12 | 82,191 | 852,497 | 6,358 | 941,046 |
| /home/agent/.claude/projects/-diagram--worktrees-light1/a59c1b33-a247-42ca-9b70-7d710bccae55.jsonl | 23 | 182,527 | 3,169,609 | 29,875 | 3,382,011 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 20 | 50 | 106,151 | 335,258 | 20,788 | 462,197 |
| process-drift | 2 | 7 | 84,379 | 145,641 | 7,267 | 237,287 |
| verdict-apply | 3 | 14 | 36,034 | 155,161 | 4,802 | 195,997 |
| fix-reader | 1 | 5 | 39,967 | 85,374 | 2,246 | 127,587 |
| process-format | 3 | 6 | 69,767 | 28,340 | 9,311 | 107,418 |
| claims-triage | 2 | 4 | 33,653 | 11,760 | 2,657 | 48,070 |
| total | 31 | 86 | 369,951 | 761,534 | 47,071 | 1,178,556 |

Builder plus close-out dispatches = 5,501,613 tokens in 121 calls.

Main-session turns: 1 (this workflow). Stages that fell back: none.

## Sites

Found and left uncited (the source notes): `review_round_hooks.rs` and `unqueued.rs` (they refuse no push, landing or filing);
the Makefile's `arbiter-ask` help line (it describes); the root `CLAUDE.md` has none.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 4 (no_duplication 3, quantities_stated) |
| format2 | 1 (old_rules_kept) |
| format3 | 0 |

process-drift: run 1, 17 claims, 1 DRIFTED; run 2, 4 claims, 1 DRIFTED (the same claim, its code fix filed as 527 T08).
