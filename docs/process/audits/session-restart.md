---
kind: adopted
title: the coordinating session restarted onto a Claude Code update
for: at session-restart=on the lane's runner restarts the coordinating session onto an installed update at a moment that interrupts nothing, and its start hook tells the session what stopped (494 T91, the GM 2026-12-19) - so an update waits on no one
measured: 2026-12-19
measurement: three throwaway background sessions of 2.1.353 restarted onto the same version, none across two versions: the conversation, flags, a scheduled job and a background shell kept; an attached terminal and the running asyncRewake hook ended; no turn begun by itself, one begun by the start hook in 4 of 4; the command took 1.2 s
command: cat <git common dir>/l7r-lane/respawn.jsonl
falsifier: a try line with no told line after it, a restart that cut a turn, an agent, a workflow or a make run, or a second try of one update
threshold: any one (GUESS)
cost: one `claude --version` a minute while the switch is on; a restart re-reads the session's context in its next turn
last-audited: 2026-12-19
cadence-days: 30
covers: CHECK_S
covers: QUIET_S
covers: LIMIT
---

The switch lands `off`; the first real restart is watched by the GM, and is the first across two versions. `CHECK_S` (60 s),
`QUIET_S` (600 s, the task line's) and `LIMIT` (60 s a `claude` command) are GUESSes, unmeasured.
