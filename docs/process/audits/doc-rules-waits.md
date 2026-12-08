---
kind: adopted
title: the waits the CLAUDE.md files and docs/ tell a session to keep
for: a session, builder or agent waits only where a wait buys a correct result - on a notification instead of polling, on a ruling at a tripwire, on a check in flight, on the GM where the work is his - and each such standing wait is weighed against the minutes it holds
measured: unmeasured
first-audit: over thirty days of make task-time, the blocking minutes booked to each wait below (waiting-on rows and the make targets each names), against the defects or rework the wait is there to stop (a red gate, a stale verdict, a lost edit), read from the review ledger and the lane's log
measurement: read 2026-12-02 by 474 T24 (agenda item 13's sources no detector reads): grep -nEi '\bwait|one at a time|serializ|\balways\b|\bnever\b|\bonly\b|\bbefore\b' over every CLAUDE.md (but those under .clones/, target/ and legacy-hand-authored-pool/) and docs/*.md, 1,202 hits each read, 142 kept as standing process rules (62 from the CLAUDE.md files and the process docs, 80 from guards.md, process-decisions.md, the research docs and the drawing docs), the rest map, research-content or no-cost rules; this entry holds the WAIT ones, each a covers: line; the guard or target each names is covered by its own entry, so what is audited here is the rule, not its enforcement
command: the grep above over the same files (a new hit that is a standing wait gets a covers: line here); make task-time SINCE=24h for the waiting rows; make guard-log GUARD=no-poll, finished-run, pair, research-switch for the enforced ones
falsifier: a wait whose booked minutes exceed the rework it prevents, or one that never once caught the thing it waits for over the audit's window
threshold: a wait holding more than 30 min a day of blocking time with no prevented defect named in thirty days (GUESS)
cost: the blocking minutes make task-time books to each wait; a rule line's reading in every session that loads its file
last-audited: never
cadence-days: 30
covers: rule: background make done and never poll it; act on the completion notification (CLAUDE.md, docs/guidance/process/iteration-loop.md, docs/guidance/process/efficiency-tooling.md, l7r/diagram/CLAUDE.md, docs/guidance/process/guards/CLAUDE.md, docs/guidance/maps/migration-plan.md)
covers: rule: never busy-wait on a review agent; act on its notification (docs/guidance/process/reviews.md, docs/guidance/process/iteration-loop.md)
covers: rule: a main-session wait slower than POLL_CHECK_S is refused; a file wait needs a writer-alive check (rust/guard/CLAUDE.md, docs/guidance/process/iteration-loop.md)
covers: rule: a turn may not end while the session's own make run is still going (docs/guidance/process/guards/CLAUDE.md)
covers: rule: the coordinator wakes on a backgrounded make lane-wait until an owed line appears (rust/gate/CLAUDE.md)
covers: rule: a third check round on one unit, a second red gate in a row or the sixth plan round waits for the round arbiter's ruling (CLAUDE.md, docs/guidance/process/reviews.md, docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: make tick waits at the hourly checkpoint for make step-back and the arbiter's ruling (docs/guidance/process/reviews.md)
covers: rule: glyph checks are due only an hour into a feature; an early dispatch is refused (docs/guidance/process/reviews.md)
covers: rule: a landing waits for its claims round, run beside the gate; a check in flight is waited on, a refusal no wait cures stops at once (CLAUDE.md, rust/gate/CLAUDE.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a killed runner's gate holding the lane's tree is waited out before the tree is brought (rust/gate/CLAUDE.md)
covers: rule: an idle session waits a staggered 60 to 120 min, then runs make idle-tests behind one host-wide runner lock (docs/guidance/process/iteration-loop.md, docs/records/idle-log.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a dispatching agent waits in its own turn for its nested agent's reply (rust/gate/CLAUDE.md)
covers: rule: a parked stage waits for the GM before any work starts (rust/parked/CLAUDE.md, docs/gm-rulings.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: while the research switch is deferred no search pass or page session starts unasked (docs/guidance/process/guards/CLAUDE.md, docs/guidance/research/research-doctrine.md)
covers: rule: no engine edit while a map review this session launched is running (docs/guidance/process/guards/CLAUDE.md, l7r/diagram/CLAUDE.md)
covers: rule: a page or pop-up is frozen while a check on it runs, and its checks wait for the decide verdict (docs/guidance/process/guards/CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: work proceeds past a running plan review only to build; the review still gates the tick and the landing (docs/process/process-decisions.md)
covers: rule: the direct route does not wait for an open fix-up; it is folded into the next (docs/process/process-decisions.md)
covers: rule: a compiling cargo call waits for one of the machine's build slots (docs/process/process-decisions.md)
---

474 T24, written 2026-12-02 from the reading above: the rule lines that tell a session to wait, one line each with the files
that state it (the same rule in several files is one line). Two readers (Sonnet, read-only) read the hits and classed each
WAIT, SERIAL or STEP; the serializations are `doc-rules-serializations.md`, the standing steps `doc-rules-process-steps.md`,
`doc-rules-research-steps.md` and `doc-rules-engine-and-map-steps.md`. A long line of `docs/guidance/process/guards/CLAUDE.md` or the research docs was
judged from its first 300 to 420 characters, as the second reader said. A wait found later is added here as found (the GM
2026-11-25: "we can backfill as we go, as we find things that we missed").
