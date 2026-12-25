---
kind: adopted
title: a search of the history for a word runs alone and ends at 60 seconds
for: a builder asking which commit brought a word in held 245 to 280 MB and read 2 GB of a shared disk for over 200 seconds, up to nine at once - `make word-origin` searches the files that hold the word, one search at a time, and stops at a limit
measured: 2026-12-24
measurement: docs/process/SHELL_COMMAND_CHECKED_FIRST/measurements/2026-12-24/word-origin/results.md - the search as run against the files that hold the word, with and without changed-path filters
command: python3 docs/process/SHELL_COMMAND_CHECKED_FIRST/measurements/2026-12-24/word-origin/m.py <label> <command>
falsifier: a `make word-origin` stopped at its limit, or refused because another search held the lock for the whole wait
threshold: 1 such refusal a day; a GUESS
cost: a wait of at most 50 seconds behind another search
last-audited: 2026-12-24
cadence-days: 30
covers: rust/gate/crates/core/src/word_origin.rs
covers: LIMIT_S
covers: WAIT_S
---
The two add up to less than the 120 seconds a Bash call is given, so the command's own words are what a session reads, and not a
timeout. Both are GUESSes: a search of the files that hold a word took under 30 seconds with nothing in the page cache.
