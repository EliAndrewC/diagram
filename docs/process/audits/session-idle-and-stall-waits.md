---
kind: adopted
title: the session's idle, stall and poll bounds
for: a session that stops with live work is woken, a silent builder is named within minutes, a wait checks often enough to see an idle agent, and a task runs make static at most twice between landings
measured: 2026-11-23
measurement: STALL_SECS 600 (and LIVE_SECS, 477 T489: the same bound, the window in which a builder whose transcript moved reads as alive to make builder-status and make builder-brief): the longest working silence of 479 subagent transcripts of 2026-11-23 was 280.6 s (p99.9 181 s, 20,003 gaps); the rest are GUESS: IDLE_SECS 300 (the GM's "every 5 minutes", 2026-11-23), RECHECK_SECS 60, WAIT_SECS 86,040 (S1794: the hook's timeout of a day, less IDLE_SECS and a minute), POLL_CHECK_S 60 (451 D13), WAIT_CEILING_S 5,400, RETRY_SLACK 300, ASK_LIMIT 40 s (under the hook's 60 s), CACHE_S 300, PARALLEL_SPAN_S 60 (a definition), STATIC_RUNS_A_TASK 2 (451 D11), ALLOW_MINUTES 10 (make phase-read's allowance), GONE_S 60 (477 T543: how long after its output file's last write a lane-wait the transcript reads as running, none in /proc, still counts - 470 T33's notice came 7 s after the make exited), LEAK_AGE 21,600 (477 T753: how old a process under a session's shell or the tests' scratch directory is before the stall watchdog names it leaked, once, killing nothing - past a Bash background run's 2 h cap and a gate run's 1,300 s; the two leaks found were 20 h and 3 d 18 h old)
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a builder named stalled that was working (a false name in the set-down log), or a stall found later by hand that the bound missed; a third make static that would have found a real red
threshold: one of either in thirty days (GUESS); STATIC_RUNS_A_TASK retuned from SC-005's runs per task
cost: wait loops 199.2 min (32.7 blocking) and make static 6 runs, 18.8 min, in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed); the hook's own wait is held under settings.json's 86,400 s timeout, a look about 0.1 s each minute while a builder's run goes on (S1794)
last-audited: never
cadence-days: 30
covers: IDLE_SECS
covers: RECHECK_SECS
covers: WAIT_SECS
covers: STALL_SECS
covers: LIVE_SECS
covers: POLL_CHECK_S
covers: WAIT_CEILING_S
covers: RETRY_SLACK
covers: ASK_LIMIT
covers: CACHE_S
covers: PARALLEL_SPAN_S
covers: STATIC_RUNS_A_TASK
covers: ALLOW_MINUTES
covers: GONE_S
covers: LEAK_AGE
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/guard/shared/set_down/src/guards/set_down_hooks/{idle,stalls}.rs, no_poll_hooks/pace.rs, shared/src/wait.rs, stall_watchdog_hooks/pass.rs (and pass/leaked.rs, 477 T753), builder_stop_hooks.rs, clone_sync_hooks/solo.rs, pair_hooks/state.rs, static_runs_hooks.rs, rust/gate/crates/task_tick/src/phase_sources.rs. The plan review named STATIC_RUNS_A_TASK and POLL_CHECK_S and "451's background-run guard, its 60 s poll" (RECHECK_SECS).
