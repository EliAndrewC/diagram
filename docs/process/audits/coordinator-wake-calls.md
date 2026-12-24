---
kind: adopted
title: the coordinator's calls per wake, counted and noticed by a guard
for: the coordinating session batches a routine wake's reads, brief and dispatch into one call, so each wake re-reads its 430-590k tokens of context fewer times; and every wake's count lands in the event log, so the reviewer sees calls per wake fall or not
measured: 2026-12-02
measurement: the baseline is the reviewer notes' fiftieth entry (specs/449-rust-codebase/port-talk-gm-goal.md, from the coordinating session's own transcript): 8.6-10.1 model calls per builder or lane notification, 75-87% of the session's calls, each re-reading 430k (day) to 590k (night) tokens. The guard's own cost, 2026-12-02 on the live main transcript (536 MB): three PreToolUse runs through tests/hooks/wake-calls-hooks.sh, 37 and 51 ms once built, against 40 ms for the same call through a clone that does not resolve (no transcript read) - within noise; that live run named turn 20 since the session's last task-notification
command: bash tests/hooks/test-wake-calls-hooks.sh (9 cases); make rust-test CRATE=rust/guard ONLY=wake_calls_hooks; the count: grep '"src":"coordinator-wake"' <git common dir>/l7r-events/*.jsonl (turns and calls a wake, by step = its kind)
falsifier: a week of coordinator-wake lines whose median turns per task-notification wake has not fallen below the baseline's 8.6, or the guard adding more than 100 ms to a main-session call
threshold: median turns per task-notification wake 8.6 (the baseline) over 7 days; 100 ms a call (GUESS); WAKE_CALLS_BAR 4 is a GUESS knob
cost: one backward read of the main transcript to its last wake on every main-session tool call of a clone with a pool (measured within noise), one more at each Stop; a notice of 168 characters on a turn's first call past the bar
last-audited: 2026-12-02
cadence-days: 7
covers: rust/guard/questions/src/guards/wake_calls_hooks.rs
covers: WAKE_CALLS_BAR
---

470 T60. The GM, 2026-12-02, on the session's "I can start this now; no tooling needed": "doesn't that require you to remember to do
it right?" - the fiftieth entry found the coordinator's cost is context size times calls per wake.

Weighed and not taken: a refusal past the bar (a long wake can be right - a GM question that needs reading - and a refusal costs a
turn of its own, the thing it counts); a count kept as hook state across calls (it can drift from what happened; the transcript is
the record, and the asked call is already written there before its PreToolUse, observed 2026-12-02). Not yet built: `make
task-time` reading the lines into a per-window figure, filed as 470 T77.

The decision that owns the notice and the log line: `docs/process/TOOL_CALLS_BATCHED/` (`wake_turns_noticed`, `wake_count_logged`; 519 T61).
