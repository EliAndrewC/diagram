---
kind: declined
title: compiling ahead in a builder's tree (the pre-warm), taken out
for: the option - the crates others moved are built in the background in a builder's tree, at its handout and while it stands idle, so that the builder's first run of the checks compiles its own edit alone
measured: 2026-12-23
measurement: on 2026-12-23 155 pre-warms started and 14 built anything, about an hour of compiling with the tool builds; of the logs that state a reason, 8 of 1,507 test builds were warm at a release and 2 of 1,126 at a handout; the coverage builds of a fix-up's handout warmed 21, 34 and 2 builds on 2026-12-06 (468 T257), with no time saved ever measured
command: none now - the pre-warm and its reports are deleted (519 T77); the method was a count of the event logs' `prewarm` Phase lines and of the reasons its logs gave
falsifier: what would reopen it - builders are measured waiting long on the first test build after a handout, and builds made ahead would be found warm by most of them
threshold: both shown on a day's handouts: the first test build's minutes a named share of a builder's time, and more than half of those builds warm in a trial (GUESS: at 2 of 1,126 it was far below any useful share)
cost: none: not built (each builder's first run compiles what moved)
last-audited: 2026-12-23
cadence-days: 30
covers: rust/gate/crates/rustc/src/rustc/stale.rs
covers: LOCK_S
---

Taken out whole by 519 T77 on the GM's word, 2026-12-23 ("We should definitely remove that"). It was adopted on 2026-11-26 (451 T316);
its process ident is `POOL_TREE_PREWARMED`, now retired, and this entry's earlier text, with every measurement, is in git before 519 T77.

**What was tried.** Three forms, each started detached and waited on by nobody:

- at a handout (451 T316): the test builds of the moved crates, then their lint passes, while the builder read;
- at a release (468 T240): the same while the freed tree stood idle;
- at a fix-up's handout (468 T229, T235, T257): the coverage builds too, the gate's red crates first.

**Why it warmed so little.** It started a crate only while one build slot was free and a second spare, and a builder's first run of
the checks ended it. On a day with many builders neither lasted long. On a quiet machine it did work: on 2026-11-26 a first run's test
build took 0.1 s after a finished pre-warm and 7.7 s without one, but that pre-warm had built 34 crates in 402 s.

**What it taught, still in force.** Do not kill a build in flight to free its slot sooner. A test build killed while its rustc is past
the front end can leave the crate's last finished incremental session written into, and every later link of that crate then fails
(`rust-lld: error: undefined hidden symbol`) until its incremental directories are removed. Of 54 tries with a build cut, 29 then
failed to link; of 20 left to finish, none did (`docs/process/POOL_TREE_PREWARMED/measurements/2026-11-26/prewarm-link/`). The gate's test build heals such
a link once (`rust/gate/crates/rustc/src/rustc/stale.rs`), waiting at most `LOCK_S`, 120 s, for cargo's lock: past the longest single
crate's build measured, 82.7 s.
