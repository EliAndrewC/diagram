# The review ledger - is each review subagent pulling its weight?

One row per FINDING of a review pass (and "caught nothing" as its own row), with what the session did about it. The SESSION
writes it, never the reviewer (the GM, 2026-08-26), and it records what went to the GM that should not have (2026-09-12): the
whole intro, with both quotes, is the one file's opening at commit 62e0a9b7d8 (`git show 62e0a9b7d8:docs/records/review-ledger.md`).

THE FILES (484 T04, plan D7): one a month, `<YYYY-MM>.md`, then `<YYYY-MM>-2.md` and on where the next row would cross 20,000
bytes. A row goes to the last file of its own date's month: `make append FILE=.tooling/logs/review-ledger LINE="<row>"` and `make
ledger-owed WRITE=` put it there; every reader reads the month files joined in order (`l7r_shared::ledger::folder`).

<!-- PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply -->
THE TWO TABLES: the rows of 2026-08-26 to 2026-10-01 are the table before feature 294 (found / author had missed? / acted on),
classified once, as data, in `.tooling/logs/review-ledger-r0.json`. From feature 294 on, a pass is a row of the MEASURED table
(`## Review checks, measured (feature 294 on)`, repeated in each month file), totaled by `make review-census`: the CHECK, one row
per finding with its CLASS (`geometric`, `judgment`, `paperwork`, `nothing`), author missed? (`yes`, `no`, `-`), and WALL and
TOKENS from `make review-cost AGENT=<id>`, never typed. Since 489 T88 a plan review's SUBJECT names each task it judged with its
kind (`task T88 (489 T88, local/tooling)`); the CLEAR rows before it that say `judgment` are counted as `nothing`. On 2026-12-26 S2096
put right the verdict and class of 463 older rows that called a pass with findings clean, and on 2026-12-27 S2157 those of 33 rows
whose reply gave no verdict: they say `no verdict`, class `nothing`. A commit staging a month file is refused while a row is short of a cell
(`l7r-gate reviews ledger-lint`, the ledger guard).
