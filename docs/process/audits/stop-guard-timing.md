---
kind: adopted
title: each Stop guard's seconds, and any other event's guard past SLOW_SECS, kept as a row of the guard log's stop-timing.tsv, rolled past ROLL_BYTES
for: a Stop guard grown slow shows in the rows without a hand measurement - T249 found pool-idle-hooks at 22-60 s a Stop against 1.2 s for the other six only by timing each guard by hand (477 T258; rust/guard/shared/hooks/src/protocol/timing.rs, called from protocol::run); a PreToolUse or prompt guard past SLOW_SECS too - a commit's 9-14 s were two PreToolUse guards no row named, found by hand (477 T284)
measured: unmeasured
first-audit: the rows' file size and roll rate over a week of sessions (ls -l ~/.claude/guard-log/stop-timing*.tsv), and the write's share of a Stop's wall (one append of about 700 bytes)
measurement: files of 4 MiB held 13.7 h and 14.6 h of rows to 2026-12-25T06:40Z, under the threshold, so S1476 set ROLL_BYTES to 12 MiB, about 41 h (GUESS)
command: make rust-test CRATE=rust/guard/shared/hooks ONLY="protocol::"; sort -t$'\t' -k4,4nr ~/.claude/guard-log/stop-timing.tsv | head
falsifier: the file rolls in under a day (the previous file no longer covers the regression it was kept to show), or the append is a measurable share of a Stop
threshold: a roll in under 24 h; the append over 5 ms of a Stop (GUESS)
cost: in every Stop's hook, one file append, booked nowhere (no task of its own)
last-audited: 2026-12-25
cadence-days: 30
covers: ROLL_BYTES
covers: SLOW_SECS
---

477 T258, filed by 477 T249 ("record each Stop guard's seconds in a timing row so the next regression shows"). One row a guard
that decides a `Stop` or `SubagentStop`: UTC, event, guard, seconds, session id, cwd; a suite's run (`L7R_MESSAGE_CORPUS` named)
writes none, so a suite's Stops never read as a session's.

Why a roll and not an unbounded file: every Stop of every session appends, and nothing else prunes the guard log's directory.
One previous file is kept, so a regression is compared against the days before it.

477 T284 times every event's guards and keeps a guard of any other event (a PreToolUse, a prompt) only at or past `SLOW_SECS`
(1 s, GUESS): a row for each of some 60 guards on every tool call would fill the file in hours, and the slow ones are the rows
read. Its falsifier: a guard over 1 s on a commit or an edit, found by hand, that no row named.

Weighed and not taken: a row in the guard log's own `.json` entries (one file a row, and `make audit` would count them as firings);
a reader command (a sort over the TSV answers it until a reader is asked for).
