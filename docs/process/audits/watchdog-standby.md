---
kind: adopted
title: the watchdog's restart stand-by - a Stop that finds the watchdog's lock still held waits for it to free, then starts the watchdog again if its log ends on a wake
for: the watchdog is running after every wake it delivers; on 2026-12-15 the session found it not running at least four times after 477 T560 and started it by hand each time
measured: unmeasured
first-audit: the pool-idle Stop hold's 'no watchdog of this clone runs' lines over a week after 477 T569 landed - each one a restart the stand-by missed - and how long each stand-by waited before the lock freed
measurement: none of the bound. Derived: the lock was found held by a watchdog that had just woken the session and was exiting (477 T569's report, 13:33Z 2026-12-15); a watchdog's exit takes well under a second
command: make rust-test CRATE=rust/guard ONLY="pool_idle_hooks::autostart"
falsifier: a pool-idle hold finding no watchdog running after a wake, once in a week (the bound too short, or the restart missed); or a Stop delayed by the full stand-by more than once a day (too long)
threshold: either (GUESS)
cost: at a Stop that finds the lock held, a wait of up to STANDBY_S polling every 100 ms
last-audited: never
cadence-days: 14
covers: STANDBY_S
---
477 T569. STANDBY_S (60 s, UNRESEARCHED, knob L7R_WATCHDOG_STANDBY_S) bounds how long a Stop waits for the exiting watchdog's lock;
the builder took AUDIT_ENTRY_OK as a correctness bound, and lane-511's push-checks asked for the entry anyway, so this is it.
