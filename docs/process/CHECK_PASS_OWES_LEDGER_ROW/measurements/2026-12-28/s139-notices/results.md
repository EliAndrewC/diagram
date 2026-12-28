# How often two notices repeat what they said before (S139, 2026-12-28)

Load this file when: you judge whether the commit's `ledger-owed` notice or the prompt's `ARBITER OWED` line is said too often.

Every transcript under `~/.claude/projects` (sessions and agents, none sampled), read by `python3 count.py` on 2026-12-28. A `ledger-owed`
notice is a repeat where its count is that of the one before in the same transcript; an `ARBITER OWED` line where its triggers, their
ages left out, and its count are. Before the change, both were said each time.

| notice | day | said | not a repeat |
|---|---|---|---|
| arbiter | 2026-12-23 | 340 | 45 |
| arbiter | 2026-12-24 | 1017 | 130 |
| arbiter | 2026-12-25 | 533 | 23 |
| arbiter | 2026-12-26 | 2 | 2 |
| arbiter | 2026-12-27 | 1 | 1 |
| arbiter | 2026-12-28 | 1 | 1 |
| ledger | 2026-12-21 | 100 | 39 |
| ledger | 2026-12-22 | 402 | 177 |
| ledger | 2026-12-23 | 972 | 431 |
| ledger | 2026-12-24 | 572 | 190 |
| ledger | 2026-12-25 | 424 | 98 |
| ledger | 2026-12-26 | 82 | 19 |
| ledger | 2026-12-27 | 30 | 8 |
| ledger | 2026-12-28 | 38 | 10 |

Together: `ledger-owed` 2,620 said, 972 not a repeat; `ARBITER OWED` 1,894 said, 202 not a repeat.
