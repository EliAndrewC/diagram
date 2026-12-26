---
kind: adopted
title: a map-work switch leaves the map engine's crates and checks out while the process work runs (477 T651 measured, T697 builds it)
for: process tooling work stops paying for compiling, testing and counting the map engine while the GM has it switched off
measured: 2026-12-16
measurement: 2 of 35 workspace crates are map-only, rust/building_maps and rust/phases (51,072 source lines, 12%); rust/browser, rust/embed and the gate crates pool, registry, research and core are shared and stay; 424 of 1,415 .rs commits on develop from 2026-12-02 to 2026-12-15 moved building_maps's check key through its dependencies alone (407 of them through rust/guard/shared), 8 through its own files; about 60 machine-minutes a day, a GUESS from the cited per-build figures
command: cargo metadata --no-deps in rust/; git log --no-merges --since=2026-12-02 --until=2026-12-16 --name-only develop, sorted by path; git grep for each map binary's callers
falsifier: a gate or builder run while the switch is off that compiles or tests rust/building_maps or rust/phases, or a process command (record archive, uncited, search, task-add, builder-checks) that fails because a map crate was skipped
threshold: one such run or failure reopens it
cost: a process change that breaks the map engine through a shared crate (core, pool, registry, research, l7r_shared) is found only when the switch goes back on
last-audited: 2026-12-16
cadence-days: 30
covers: docs/settings/switches.json
---

The GM, 2026-12-16 (`F489/request.md`), asked for "the map code switched off while the process
work runs", and for "map code kept apart from the process tooling". 477 T651 measured which code and checks are map-only, and
where map and process code depend on each other, in `docs/process/MAP_CHECKS_WAIT_ON_SWITCH/measurements/2026-12-16/477-t651-map-split/results.md`. Its
section 3 is the inventory for extracting the process tooling later. 477 T697 builds the switch: the rows of the record's section
2 marked "skip", each skip naming the switch, plus the stale Python engine paths dropped.
