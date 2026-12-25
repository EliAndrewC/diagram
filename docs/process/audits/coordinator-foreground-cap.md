---
kind: adopted
title: the seconds a foreground Bash call of the coordinating session holds its turn
for: a foreground Bash call of the coordinating session has its timeout lowered to the knob coordinator-foreground-s, past which Claude Code moves it, still running, to the background and wakes the session at its end; a call that runs a known-slow make target (file-staged, task-add, prioritize, owe, wait-for) starts in the background, its timeout dropped - rust/guard/session/src/guards/foreground_hooks.rs (501 T30), the knob read by l7r_lane::tiers::foreground_s and set by make tiers SET=coordinator-foreground-s=<s> REASON=
measured: 2026-12-21
measurement: the coordinating session's own transcript, 2026-12-18 to 12-21 23:00Z, each Bash call's use paired with its result: 3,978 foreground calls, 1,456 past 5 s holding the turn 962.3 minutes beyond it (936 past 15 s, 772.9 minutes); 23 moved to the background by their timeout, none killed; file-staged past 15 s in 273 of 347 calls, task-add in 186 of 234, prioritize in 96 of 178; background runs with no timeout ended whole after up to 14 hours. A probe under a 15 s timeout (Claude Code 2.1.354) was moved at 15 s and ended whole, exit 0
first-audit: after a week live, the same pairing over the week's transcript
command: make guard-log GUARD=foreground; make tiers
falsifier: a foreground call of the session holding its turn more than 5 s past the cap, a moved call killed, or a moved call's work run a second time
threshold: any one over the week (GUESS); the cap's 5 s is a GUESS, the GM's own ("even longer than, like, five seconds probably", 2026-12-21), tuned by guess and check on their word
cost: one more wake for each call moved or backgrounded (about 1,456 in the four days measured, were the calls the same), each re-reading the session's context; a notice once a session and at each backgrounded target
last-audited: never
cadence-days: 7
covers: rust/guard/session/src/guards/foreground_hooks.rs
covers: coordinator-foreground-s
covers: COORDINATOR_FOREGROUND_S
covers: FOREGROUND_S
---

<!-- PROCESS: COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn -->
501 T30. The GM, 2026-12-21, `F501/request.md`, "2026-12-21: long-running calls keep the orchestrator
from answering (501 T30)", asked for tooling and not a habit - a `make file-staged` had held the turn 7
min 45 s under a 500 s timeout, the GM's questions behind it.

A backgrounded call's `timeout` is dropped because it would there be the call's life, not its wait. Weighed and not taken: a refusal
of a long timeout (it costs a turn for a call the guard can rebuild), and an escape (nothing is refused; 0 lifts the cap).
