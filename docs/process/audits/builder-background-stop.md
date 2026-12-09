---
kind: adopted
title: a builder's stop held on its own background shell, and the 170 s wait it names
for: a builder that started a check in the background does not end its turn on it - each such stop woke the coordinating session for nothing and the run's notice woke the builder again - so its SubagentStop is held while a shell it launched still runs, the refusal naming a foreground `timeout 170 tail --pid=<pid> -f /dev/null` repeated until it returns before 170 s (464 T83; rust/guard/src/guards/builder_stop_hooks/background.rs)
measured: 2026-11-29
measurement: over the session's last 400 subagent transcripts, 93 foreground Bash calls moved to the background by the harness, every one at 180 s, 79 of them with a Bash timeout of 600000 ms (464 T83's Decisions, commit 61734172dd) - so WAIT_S = 170 s is a wait under that cap, which a 600000 ms foreground call alone is not; the live-shell signal read on one live background call (its bash -c, timeout and tail held fd 1 or 2 of the output file, the claude process none)
command: make rust-test CRATE=rust/guard ONLY=builder_stop_hooks; bash tests/hooks/test-builder-stop-hooks.sh
falsifier: a wait the rule named moved to the background itself (the harness's cap fell below 170 s), or builders' stops held on a shell that had already ended (a stale /proc reading), or BACKGROUND_STOP_OK taken (make guard-log GUARD=builder-stop-hooks) on most holds, the hold costing more turns than the interim stops it replaced
threshold: one 170 s wait moved to the background; more than a third of a week's holds escaped with BACKGROUND_STOP_OK (GUESS)
cost: in the builder's own turn - the foreground waits, booked to the builder's task by make task-time - and one /proc scan per builder stop
last-audited: 2026-11-29
cadence-days: 30
covers: WAIT_S
---

464 T83. The GM, 2026-11-30: "I'm still seeing a LOT of chatter in this session for stuff like > Agent ... is waiting on its own
background work ... Is that not a change we've made yet?" 464 T68 had put the checks in the foreground by the brief alone, and
builders still started a check in the background and ended their turn on it (that night's T617, T214, T219, r58 and T621).

Why 170 s and not a longer `timeout`: the harness moves a subagent's foreground call to the background at 180 s whatever its Bash
timeout (the 93 moves above), so a longer wait would become background work of its own; 170 s leaves 10 s under the cap. A change
of the harness's cap moves the number.

Weighed and not taken: a new guard beside `order.rs` (the rule reuses builder_stop_hooks' builder test, cap and escape plumbing);
reading the harness's completion notice (it comes after the shell ends, so `/proc` alone decides); `STOP_OK` as the escape (a
live run takes its own token, `BACKGROUND_STOP_OK`, so the not-ready rule's escape never passes it).

Entry written by 464 T94: lane-28's first pass (attempt log lane-28-1.log) refused the batch's push-checks on `WAIT_S`, a numeric
constant T83 added that no entry covered.
