# What the coordinator's tree was checked out off, 2026-12-26 to 12-28 (S1981)

By `count.sh 1798261200` over the tree's reflog, 2026-12-26 00:00 to 2026-12-28 03:49 EST, 478 checkouts; `rows.txt` holds the 21 kept.

| what the checkout left | checkouts |
|---|---|
| nothing: the new HEAD holds the old one | 263 |
| commits the new HEAD holds by change, under another id | 194 |
| commits it lacked, the checkout naming `refs/heads/staging` | 7 |
| commits it lacked, the checkout naming an id, as a filing's own does (a replay resolved otherwise) | 14 |

- The two losses S1981 names are the rows of 10:27:21 (its title says 10:28:14) and 10:31:33.
- What ran the second: the job `20261226T153132Z-curve` ran `curve.sh`, which ran the session's `adds.sh`, whose line 7 is `git checkout -q
  --detach refs/heads/staging`; the reflog has that checkout one second after the job began. A filing names an id and never the branch.
- For the hook: caught 7 of 7, and of the 194 that lost nothing it would have stopped or named 0. A filing drops the ref of its own 14.
