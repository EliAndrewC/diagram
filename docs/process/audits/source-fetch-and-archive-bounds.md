---
kind: adopted
title: the source fetch and archive bounds
for: a cited page is fetched again after a week, read politely, captured into the private archive under GitHub's limits, and a shell or bot-check page is not mistaken for the page
measured: unmeasured
first-audit: the archive's capture log and the page cache's ages over the first thirty days after research reopened (2026-11-26)
measurement: measured only in part: RECYCLE_EVERY 25 (two lanes' browsers had grown to 1.8 GB, observed 2026-10-02; 3 in the tests, 140 ms of git, 2026-11-17); SHELL_CHARS 600 (observed shells, 2026-10-02); fixed facts: GITHUB_FILE_LIMIT 100 MB, PUSH_EVERY 200 MiB (under GitHub's 2 GB push limit, plan D9), N 624 (the Mersenne Twister's state size in uncited/src/random.rs, no knob); GUESS or the plan's: MAX_AGE_DAYS 7 (feature 288 R1), PENDING_DAYS 7 (plan D5), CACHE_ANY_AGE_DAYS (any age), LOCK_WAIT 600 s, RETRY_WAIT 30 s, TIMEOUT 20 s, BOT_CHECK_MAX 4,000, LIMIT 30,000 (source_pages.rs) and 15 (semantic search's sources a call)
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a citation checked against a copy past its age, a capture lost to a push limit, or a real page read as a shell
threshold: one of any in thirty days (GUESS)
cost: fetching and extracting sources: 0.0 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed) (research open since 2026-11-26T04:22:44Z, docs/settings/switches.json)
last-audited: never
cadence-days: 30
covers: MAX_AGE_DAYS
covers: BOT_CHECK_MAX
covers: LIMIT
covers: TIMEOUT
covers: CACHE_ANY_AGE_DAYS
covers: LOCK_WAIT
covers: GITHUB_FILE_LIMIT
covers: PUSH_EVERY
covers: RECYCLE_EVERY
covers: RETRY_WAIT
covers: PENDING_DAYS
covers: SHELL_CHARS
covers: N
covers: ERROR_MAX
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/gate/crates/research/src/{pages,source_pages}.rs, research/src/verbatim/fetch.rs, research/src/record/archive.rs, rust/gate/crates/archive/src/{manifest,ops,backfill,client}.rs, rust/gate/crates/uncited/src/{lib,random}.rs, rust/gate/crates/semantic/src/search.rs.

`ERROR_MAX`, 700 characters, a GUESS (`rust/gate/crates/archive/src/fetch.rs`, S2255): the longest text read as a site's error page. It stands above the
longest error page met, 108, and far below the shortest real page that opens with such a number, 18,770 (that file's comment, 2026-12-26). A real page
refused as an error page meets the falsifier above.
