# Tasks - feature 502, 500's and 501's successor at their task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [kind: mechanism/tooling] the lane's watchdog notices a research session that is stuck or gone, and wakes the coordinator (the GM, 2026-12-22: 'if there is a problem, then I want the watchdog or whatever to detect it'): rust/gate/crates/lane_watch names no page session today, and only the host's status line does (usage_cap.py: DEAD where a live queue's runner is gone, QUIET past its limit); the watchdog reads the same signs - a queue whose runner is gone before its ALL DONE, or a session that has written nothing for longer than its running command explains - so that a session waiting on a long make (record, glossary: over 7 min on 2026-12-22 under load) is no alarm; one wake a fault, naming the queue and the command that starts it again
      research: rendering
