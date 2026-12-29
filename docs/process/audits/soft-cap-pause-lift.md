---
kind: adopted
title: the soft cap's pool pause lifts itself once the cap in force passes its figure
for: handouts start again as soon as the GM raises the weekly soft cap, not when the session notices a pause whose free-text reason names an old cap - each hour a stale pause stands idles every pool tree while the GM wants work
measured: unmeasured
first-audit: over the first two weeks of `make pool-pause SOFT_CAP=1` pauses, each `soft-cap-lifted` line in the event log against the cap raise in `caps.json` that caused it (the lift's delay), and each pause lifted where the hook's wind-down fired again within the hour (a lift the live figure had already outrun)
measurement: none yet; the before figure is 477 T400's report, the pause of 2026-12-10T00:18:39Z still reading "the weekly soft cap (60%) is reached" on 2026-12-12 with `caps.json`'s cap raised to 85% (observed 2026-12-12, method: `pool-hold.json`'s reason and `caps.json` read)
command: make pool-hold (the pause and its `soft_cap` record); grep soft-cap-lifted in the event log for each lift and its time; cat ~/.claude/usage-cap/caps.json for the cap in force
falsifier: lifts followed within the hour by the hook's wind-down and a fresh `SOFT_CAP=1` pause (the live figure already past the raised cap), outnumbering the lifts that let handouts run
threshold: more than 1 re-pause within an hour per lift that let a builder be briefed, over two weeks (GUESS)
cost: a read of `caps.json` by each reader of the pause (the pool-idle Stop, the lane's offers, a filing's hold, make pool-hold), booked nowhere; one coordinator Stop line when it lifts
last-audited: never
cadence-days: 30
covers: DEFAULT_CAP
---

477 T401. `DEFAULT_CAP` (90) is not a setting of this project's: it is the cap the user's own hook, `~/.claude/hooks/usage_cap.py`,
holds in force for an account `caps.json` names no cap for (its own `DEFAULT_CAP`), read here as the hook reads it so the pause
lifts against the cap the hook itself enforces (`rust/guard/shared/base/src/soft_cap.rs`, `PROCESS: NONE`). Should the hook's
default change, this copy must follow it. A pause made with `REASON=` alone (the GM's own stop) records no cap and never lifts
itself. Weighed and not built: a `CAP=<pct>` the session types at the pause (a typed figure can be wrong; the hook's own state is
the source), and lifting on the live figure rather than the figure the pause was made at (the task's literal rule; a live figure
past a raised cap fires the hook's wind-down again, and the session pauses again). The week's reset lifts the pause too (S916,
moved from 477 T404).
