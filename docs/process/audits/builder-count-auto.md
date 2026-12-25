---
kind: adopted
title: the builder count steps itself down while another container is busy, the build slots' waits run high or the containers' shared memory cap has no room for a compile, and back up once none is
for: the builders at once give way when another container on the host contends for disk and CPU, or when the host's build slots keep its builders waiting (461 T244), or when the shared 10.0 GB memory cap every Claude container sits under leaves no room for one more compile (461 T257), and take their trees back when it is done, without the session stepping the count by hand
measured: 2026-11-30
measurement: on 2026-11-30 the session stepped from four builders to three by hand when the GM's other container ran; the host reading of about 06:35Z put that container at io full avg60 16.51 and the two idler ones at 1.64 and 4.07 (the 3% line falls between the idle and the compiling); 461 T159's search settled four builders and its stop at host io full avg300 5%; every threshold below is the GM's task line's, unmeasured as a rule; 461 T242 measured the pool trees' build-slot waits at 429 min in the 14.8 h after the three tiers' switch (about 9.7 min a tree-hour at about 3 trees) against 14.3 in the night's 10 h (about 0.4), which SLOT_LINE (3) falls between; 461 T249 measured a compile's peak anonymous memory at 0.69 GiB (a crate's build), 0.94 (its cover-build) and 2.54 at the most (a wide build, the tool build) - COMPILE_PEAK_GIB, the one measured knob; at 2026-11-30 12:45Z character-sheet's 8.3 GB took the shared cap to 9.8 GB (memwatch) and memguard killed this container's l7r-guard, which neither the io nor the slot reading sees; the cap is claude-containers.slice's memory.max, 10737418240 bytes read through host-diag 2026-11-30 about 15:10Z, its use anon + kernel of the slice's memory.stat as memwatch counts it (461 T256)
command: make sampler (the stepped count, its ceiling, since when and why); grep builders-auto "$(git rev-parse --path-format=absolute --git-common-dir)/l7r-lane/lane.jsonl" (each step with its figures, `slot_wait` among them); grep -o '"slot_wait":{[^}]*}' the samples file (each sample's reading); grep -o '"shared":{[^}]*}' the samples file (the shared cap's max and used, bytes); make sampler-report (its steps in the window); make rust-test CRATE=rust/gate/crates/measure_sampler (measure::sampler::adjust::tests); make rust-test CRATE=rust/guard/shared (builder_auto, builder_queue's count)
falsifier: a step down with no other container busy by make sampler-report's lines and the host under 5% (a false reading), the count stepping more than twice an hour (the rule hunting), hand-ins a clock hour at the stepped-down count no better than at the ceiling while the other container ran (the step costs and buys nothing), the count held under the ceiling for an hour after every other container went quiet, or a step down on slot waits with make sampler-report's slot-wait minutes a tree-hour no lower an hour after it (the step buys no less waiting), a memguard kill or a memwatch LOW MEMORY WARNING with the count above the floor and its sample's shared room over COMPILE_PEAK_GIB + MEM_MARGIN_GIB (the margin too small or the reading stale), or the count held down on the cap for an hour while memwatch reads under 7 GB in use (the margin too large), a fork failing (EAGAIN) or pids.events max rising with the handout line unpassed in the samples (the lines too high), or the count held down on process slots for an hour while no sample's pids.current passed 1,536 (the down line too low), a memguard kill with no handout refused on memory in the hour before it while builders were handed out (the memory line too high, 470 T25), or a handout refused on memory while every sample's `mem_use` of the ten minutes before read under 5 GiB (a stale or wrong reading), or the count held under the recorded one for an hour while a memory step is owed and every sample's shared room is over COMPILE_PEAK_GIB + MEM_MARGIN_GIB with no down reading held (the mirrored up not firing, 470 T61), or a step owed to another reading (the record's `owed`: busy, host, slot, pids) held for an hour while that reading's own up held with no down reading held (its mirrored up not firing, 470 T62), or a climb of two or more undone by a step down on the same reading within twenty minutes, twice in a day (the climb too large: `step-up-builders`, 501 T67)
threshold: any of the falsifier's reopens the knobs: OTHER_CPU_CORES (2; another container's io full avg60 only reported since 470 T144, its 3% line OTHER_IO_FULL60_PCT removed), HOST_DOWN_PCT (5) and HOST_DOWN_S (600), HOST_UP_PCT (3) and HOST_UP_S (1200), QUIET_S (600), STEP_GAP_S (600), the tiers' knob step-up-builders (0, all the way; 501 T67), FLOOR (2), SLOT_LINE (6 min a tree-hour, 470 T65; 3 before), SLOT_RATE_S (600), SLOT_DOWN_S (600), SLOT_UP_S (600), the process slots' DOWN_FRAC (0.7 of pids.max, 499 T09), PIDS_UP_S (600), REFUSE_FRAC (0.75 of pids.max, the handout's hard line), the memory reading's REFUSE_FRAC (0.7 of the cap, the handout's memory line, 470 T25; 0.6 until 470 T69 recalibrated it on the post-T48 samples) and FRESH_S (60) and TOP (5 names a sample) - each a GUESS; the memory steps' knobs (COMPILE_PEAK_GIB, MEM_MARGIN_GIB, MEM_UP_S, MEM_LINE_DOWN_S) retired with those steps and the handout's memory line by 477 T631, REFUSE_FRAC kept for the tier's revive
cost: one read of the stepped count's file and the sampler's pid and /proc stat each time a reader asks the builder count (the pool-idle Stop guard, make builder-next, a handout); a step writes one small file and one line of the lane's log; a builder fewer for at least ten minutes a step; each sample reads only the event logs' lines written since the last (their ends taken at the sampler's start), a few KB; a start or re-run reads the samples file's last 1 MiB (SEED_BYTES) once for its history (470 T61: 111 re-runs in five hours on 2026-12-02 had left the 20-minute up window never filled)
last-audited: 2026-11-30
cadence-days: 7
covers: rust/gate/crates/measure_sampler/src/measure/sampler/adjust.rs
covers: rust/gate/crates/measure_sampler/src/measure/sampler/adjust/slots.rs
covers: rust/guard/shared/lane/src/builder_auto.rs
covers: rust/guard/shared/base/src/pids.rs
covers: rust/gate/crates/task_tree/src/builder_tree/pids.rs
covers: rust/gate/crates/memory/src/memuse.rs
covers: rust/gate/crates/memory/src/mem_limit.rs
covers: rust/gate/crates/measure_sampler/src/measure/sampler/adjust/limit.rs
covers: HEADROOM_MIB
covers: START_STALL_PCT
covers: START_STALL_PCT_UNREAD
covers: START_ROOM_MIB
covers: start-stall-pct
covers: start-room-mib
covers: BACK_MAX_S
covers: FREE_TRIES
covers: MEM_UP_S
covers: OTHER_CPU_CORES
covers: HOST_DOWN_PCT
covers: HOST_DOWN_S
covers: HOST_UP_PCT
covers: HOST_UP_S
covers: QUIET_S
covers: STEP_GAP_S
covers: STEP_UP_BUILDERS
covers: FLOOR
covers: SLOT_LINE
covers: SLOT_RATE_S
covers: SLOT_DOWN_S
covers: SLOT_UP_S
covers: DOWN_FRAC
covers: REFUSE_FRAC
covers: PIDS_UP_S
covers: FRESH_S
covers: TOP
covers: RESERVE_BYTES
covers: SEED_BYTES
---

461 T231 (the GM 2026-11-30, as T230). After each sample the clone's sampler asks the rule over its last twenty minutes of
samples: DOWN one while any other container's io full avg60 is over 3% or its CPU over 2 cores, or while the host's io full
avg300 has stayed over 5% for ten minutes; UP one once no other container has been busy for ten minutes and the host's io full
avg300 has stayed under 3% for twenty; never past the tiers' builders setting (`make builders-set`, the ceiling) nor under two;
no two steps within ten minutes (since 501 T67 the UP goes the whole way: part 2, "A step up goes the whole way"). A step writes `<git common dir>/l7r-builders-auto.json` and a `knob` line of the lane's log
(`builders-auto`, from, to, why, who, the figures), as `make builders-set` writes its knob line, and a line of `sampler.log`.

`START_STALL_PCT_UNREAD` is the setting `START_STALL_PCT`'s default, 10%, used where the setting is not written; it moved with the tiers'
settings in 519 T34 (2026-12-24) and is judged with the setting.

## Parts

This file is split by its own paragraphs' bold leads into 2 parts, each within the 20,000-byte bar (484 T05); a paragraph is read in the part that holds it:

- [part-1.md](builder-count-auto/part-1.md): The build slots' waits (461 T244); The shared memory cap (461 T256, T257); The process slots (463 T108); The containers' memory in use (470 T25)
- [part-2.md](builder-count-auto/part-2.md): The instant reading's blind spot (477 T621); What reads it; A count only while its sampler lives; An unknown reading of the others; Retired by 477 T631; A lowered memory limit steps it again (489 T76); The memory line's reserve and its step down (470 T38, T41); A step up goes the whole way (501 T67)
