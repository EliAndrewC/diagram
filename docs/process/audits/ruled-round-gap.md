---
kind: adopted
title: the ruled round - a check round the round arbiter ruled is the latest dispatch before the ruling and every one within a gap of it
for: a page-session queue's units an arbiter ACCEPT or continue closed are recorded as answered at the queue's end, so the lane's RECORD GATE does not refuse the next batch on them
measured: unmeasured
first-audit: the record-owed log over a week of page-session queues - each ruled round's dispatches, the gap between them, and any unit the gap left out or took in wrongly
measurement: none yet of the knob. A round's dispatches arrive together: 487's source-reader rounds on q:0361 at 12:52:07-12:55:33 and 15:16:57-15:17:26, 2026-12-14 (the dispatch log); 487's queues 1 and 2 left 4 and 22 ruled units unrecorded by hand before this (477 T534)
command: make rust-test CRATE=rust/gate/crates/owed ONLY="ruled"
falsifier: a ruled unit the gap left unrecorded (the RECORD GATE refused a batch on it), or a unit from a different round taken in, once in a week (resize the gap)
threshold: once in a week of page-session queues (GUESS)
cost: at a queue's end, one read of the dispatch log for the feature's rounds
last-audited: never
cadence-days: 14
covers: ROUND_GAP_S
---
477 T534 and its repair r522. ROUND_GAP_S (600 s) groups a round's dispatches: they arrive within minutes of each other, and a
later round starts after a ruling. A GUESS knob: no measured bound set it.
