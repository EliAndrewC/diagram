---
kind: adopted
title: a builder's builds and tests yield the CPU to promotion's
for: promotion's checks, which every builder's next task waits on, got a level share of the cores with 8 builders' builds - a run in a builder's tree lowers its own CPU priority (501 T37, `L7R_BUILDER_NICE`)
measured: 2026-12-24
measurement: docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-24/501-t40-builder-nice/results.md - 8 builders before and after, the same crates at like load: promotion's builds 35% faster (90% range 27% to 42%), the builders' 4% slower (-17% to +30%); the autogroup half has no effect in the container, so 10 gave promotion 3 times a builder's share of a core and 15 gives 9.3
command: python3 docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-24/501-t40-builder-nice/load.py, then detail.py beside it; share.py <core> for the shares
falsifier: promotion's builds no faster against the builders' at like load over a day at one builder count
threshold: 15 goes back to 10 where the builders' builds slow by more than promotion's speed up; a GUESS
cost: the builders' own builds, 4% slower at like load and within the noise
last-audited: 2026-12-24
cadence-days: 30
covers: rust/gate/crates/rustc/src/rustc/nice.rs
---
<!-- PROCESS: COMPILER_PLACES_SHARED.builders_yield_cpu -->

Decided by 501 T40, 2026-12-24: the priority stays. Its setting goes from 10 to 15 on trial, and the autogroup half is taken out,
both by S1329 (2026-12-26), whose own run of the shares gave the same figures
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-26/standalone-s1329-niceness-share/results.md`). S1954 compares the
builds at 15. Backing it out at 0 is declined: promotion gained and the builders' loss is within the noise.

The window before is 4.4 hours at 8 builders, not a day, because the count was cut to 6 that afternoon. The size of the gain is
therefore unsure; against a longer before at 4 to 8 builders it is 7%, within the noise.
