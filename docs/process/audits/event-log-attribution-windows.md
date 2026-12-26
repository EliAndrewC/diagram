---
kind: adopted
title: the event log's attribution windows
for: each event-log line is booked to the right task and agent, so make task-time's minutes go where the work went
measured: 2026-11-21
measurement: REPLY_WAIT 1,000 ms: 60 of 83 stops left out the reply's row, stamped 15-52 ms before the stop (2026-11-21); WINDOW_S 300 s: 0 wrong at 2, 5, 30 and 300 s over 4,527 first starts, 910 unmatched at 2 s and 284 at 300 s (2026-11-21; subagent_cache.rs's WINDOW_S 300 is the prompt cache's window); STALE_START_S 72 h (451 T53, a 2026-10-18 start that misfiled 23 lines); START_SLACK 60 s: 322 of 335 task-start calls took 60 s or less, p90 9.4 s (2026-11-20); IDLE_CAP_S 3,600 (a gap past it is the session left alone); BESIDE_S 1.0 s (470 T81, the tools refresh's slot-wait joined to its own tool-build): of the 175 waits whose next build of their clone and session in their log was the refresh's, 167 began within 26 ms, the other 8 15 s or more later - another build's waits (2026-12-02, every log's slot-wait against the nearest later tool-build of its clone and sid); LAUNCH_S 300 s (468 T264, `make fixup-builders`: a transcript in a fix-up builder's tree's project directory first stamped within it after the lane's dispatch line is that builder's): the four headless launches of 2026-12-06 came 2.1 to 5.4 s after their dispatch lines, so 300 s is a wide margin (GUESS) that still leaves out a later builder of the same tree; WAIT_BEFORE 1.5 s and WAIT_AFTER 5.0 s (499 T79, `make tool-builds`: a tool build's slot wait is its tree's `slot-wait` line ending 1.5 s before to 5 s after the build's start, 497 T17's pairing): on T62's window (2026-12-17T21:00Z to 12-18T15:16Z) it gives 253 builds where T62 counted 251, and over T17's day 472 builds and 35,312 s waiting, T17's `output.txt` exactly (docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md)
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a line misbooked by a window (make events-refile DRY=1 lines left that a wider or narrower window books right)
threshold: more than 1% of a day's lines misbooked (GUESS)
cost: REPLY_WAIT holds each SubagentStop hook up to 1 s; make events-refile 8 runs, 18.4 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: REPLY_WAIT
covers: WINDOW_S
covers: STALE_START_S
covers: START_SLACK
covers: IDLE_CAP_S
covers: BESIDE_S
covers: LAUNCH_S
covers: WAIT_BEFORE
covers: WAIT_AFTER
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/guard/shared/event_log/src/guards/event_log_hooks/{fields,dispatches,filed}.rs, rust/gate/crates/measure/src/measure/{events.rs,event_log/refile.rs,event_log/refile/by_tools.rs}, rust/gate/crates/trials/src/measure/subagent_cache.rs; LAUNCH_S in rust/gate/crates/measure_lane/src/measure/fixup_builders/transcript.rs (lane-226 fix-up r277); WAIT_BEFORE and WAIT_AFTER in rust/gate/crates/measure_lane/src/measure/tool_builds/count.rs (499 T79 repair r684).
