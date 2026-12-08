---
kind: adopted
title: a restarted repair builder's stopped run awaited at most ten seconds before its new brief
for: a repair builder restarted on its joined entry (468 T201) starts in a tree its stopped run no longer writes, and the correctness tier's runner never waits long on a run that does not end
measured: unmeasured
first-audit: the restarts' waits - each `owed` line naming a restart (468 T201) beside the time its stopped builder's pid left /proc - once 468 T201 has landed
measurement: none yet - no restart has run on a landed 468 T201
command: jq -c 'select(.event=="owed" and ((.line // "") | contains("was stopped and restarted")))' "$(git rev-parse --git-common-dir)"/l7r-lane/lane.jsonl
falsifier: a restart whose stopped builder was still alive past the wait, its new brief moving the tree under it
threshold: 1 such restart (GUESS)
cost: at most ten seconds of the correctness tier's runner, at each restart
last-audited: never
cadence-days: 30
covers: ENDED_MS
---
`dispatch/builder/tier.rs`'s restart (468 T201) stops the runner's builder of a repair a later ejection joined, then waits for it
to end before the new brief reads and moves its tree (`ended`, polled each 20 ms). `ENDED_MS` = 10,000 is a GUESS: a `claude -p`
ends at once on TERM, so the wait is a bound on a run that does not, never the usual cost. Weighed: no wait (the new brief could
move the tree while the stopped run still wrote it); no bound (a run that ignored TERM would hold the tier's runner forever).
Written by batch lane-214's fix-up (repair r255) after the gate's audit-register check named the constant.
