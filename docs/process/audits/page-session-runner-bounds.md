---
kind: adopted
title: the page-session runner's retries, stall watch and key cap
for: a detached research page session is retried through a usage limit, a stalled one is resumed or stopped, and a write reserves at most ten new registry keys
measured: unmeasured
first-audit: the page-session runs of the first thirty days after research reopened (2026-11-26): retries used, stalls resumed, and how each run ended
measurement: KEY_CAP 10 is the root CLAUDE.md's rule (feature 274 FR-001); RETRIES 44 and RETRY_EVERY 900 s (11 hours of retries), STALL_AFTER 900 s, STALL_CHECK 60 s and STALL_RESUMES 8, and MAX 80 (coord's lines shown) carry no measurement
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a session given up at its 44th retry that a later one finished, or a stall resumed eight times that never finished
threshold: one of either in thirty days (GUESS)
cost: the runner is detached; its waits hold no session (research open since 2026-11-26T04:22:44Z, docs/settings/switches.json; no page session ran in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed))
last-audited: never
cadence-days: 30
covers: KEY_CAP
covers: RETRIES
covers: RETRY_EVERY
covers: STALL_AFTER
covers: STALL_CHECK
covers: STALL_RESUMES
covers: MAX
covers: STOP_LOOK_S
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/gate/crates/pages/src/runner.rs, runner/{retry,watch}.rs, coord.rs. Research has been open since 2026-11-26, so the first audit waits on nothing but its thirty days.

`STOP_LOOK_S`, 2 s, a GUESS (`runner/work.rs`, S2255): how often a wait looks for a stop, short beside the minute that
`make page-session STOP=` waits. Too long where a stop is said to have failed though the runner then ended.
