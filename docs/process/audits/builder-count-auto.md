---
kind: adopted
title: the builder count steps itself down while another container is busy, the build slots' waits run high or the containers' shared memory cap has no room for a compile, and back up once none is
for: the builders at once give way when another container on the host contends for disk and CPU, or when the host's build slots keep its builders waiting (461 T244), or when the shared 10.0 GB memory cap every Claude container sits under leaves no room for one more compile (461 T257), and take their trees back when it is done, without the session stepping the count by hand
measured: 2026-11-30
measurement: on 2026-11-30 the session stepped from four builders to three by hand when the GM's other container ran; the host reading of about 06:35Z put that container at io full avg60 16.51 and the two idler ones at 1.64 and 4.07 (the 3% line falls between the idle and the compiling); 461 T159's search settled four builders and its stop at host io full avg300 5%; every threshold below is the GM's task line's, unmeasured as a rule; 461 T242 measured the pool trees' build-slot waits at 429 min in the 14.8 h after the three tiers' switch (about 9.7 min a tree-hour at about 3 trees) against 14.3 in the night's 10 h (about 0.4), which SLOT_LINE (3) falls between; 461 T249 measured a compile's peak anonymous memory at 0.69 GiB (a crate's build), 0.94 (its cover-build) and 2.54 at the most (a wide build, the tool build) - COMPILE_PEAK_GIB, the one measured knob; at 2026-11-30 12:45Z character-sheet's 8.3 GB took the shared cap to 9.8 GB (memwatch) and memguard killed this container's l7r-guard, which neither the io nor the slot reading sees; the cap is claude-containers.slice's memory.max, 10737418240 bytes read through host-diag 2026-11-30 about 15:10Z, its use anon + kernel of the slice's memory.stat as memwatch counts it (461 T256)
command: make sampler (the stepped count, its ceiling, since when and why); grep builders-auto "$(git rev-parse --path-format=absolute --git-common-dir)/l7r-lane/lane.jsonl" (each step with its figures, `slot_wait` among them); grep -o '"slot_wait":{[^}]*}' the samples file (each sample's reading); grep -o '"shared":{[^}]*}' the samples file (the shared cap's max and used, bytes); make sampler-report (its steps in the window); make rust-test CRATE=rust/gate/crates/measure_time (measure::sampler::adjust::tests); make rust-test CRATE=rust/guard/shared (builder_auto, builder_queue's count)
falsifier: a step down with no other container busy by make sampler-report's lines and the host under 5% (a false reading), the count stepping more than twice an hour (the rule hunting), hand-ins a clock hour at the stepped-down count no better than at the ceiling while the other container ran (the step costs and buys nothing), the count held under the ceiling for an hour after every other container went quiet, or a step down on slot waits with make sampler-report's slot-wait minutes a tree-hour no lower an hour after it (the step buys no less waiting), a memguard kill or a memwatch LOW MEMORY WARNING with the count above the floor and its sample's shared room over COMPILE_PEAK_GIB + MEM_MARGIN_GIB (the margin too small or the reading stale), or the count held down on the cap for an hour while memwatch reads under 7 GB in use (the margin too large), a fork failing (EAGAIN) or pids.events max rising with the handout line unpassed in the samples (the lines too high), or the count held down on process slots for an hour while no sample's pids.current passed 1,536 (the down line too low), a memguard kill with no handout refused on memory in the hour before it while builders were handed out (the memory line too high, 470 T25), or a handout refused on memory while every sample's `mem_use` of the ten minutes before read under 5 GiB (a stale or wrong reading), or the count held under the recorded one for an hour while a memory step is owed and every sample's shared room is over COMPILE_PEAK_GIB + MEM_MARGIN_GIB with no down reading held (the mirrored up not firing, 470 T61), or a step owed to another reading (the record's `owed`: busy, host, slot, pids) held for an hour while that reading's own up held with no down reading held (its mirrored up not firing, 470 T62)
threshold: any of the falsifier's reopens the knobs: OTHER_CPU_CORES (2; another container's io full avg60 only reported since 470 T144, its 3% line OTHER_IO_FULL60_PCT removed), HOST_DOWN_PCT (5) and HOST_DOWN_S (600), HOST_UP_PCT (3) and HOST_UP_S (1200), QUIET_S (600), STEP_GAP_S (600), FLOOR (2), SLOT_LINE (6 min a tree-hour, 470 T65; 3 before), SLOT_RATE_S (600), SLOT_DOWN_S (600), SLOT_UP_S (600), the process slots' DOWN_FRAC (0.7 of pids.max, 499 T09), PIDS_UP_S (600), REFUSE_FRAC (0.75 of pids.max, the handout's hard line), the memory reading's REFUSE_FRAC (0.7 of the cap, the handout's memory line, 470 T25; 0.6 until 470 T69 recalibrated it on the post-T48 samples) and FRESH_S (60) and TOP (5 names a sample) - each a GUESS; the memory steps' knobs (COMPILE_PEAK_GIB, MEM_MARGIN_GIB, MEM_UP_S, MEM_LINE_DOWN_S) retired with those steps and the handout's memory line by 477 T631, REFUSE_FRAC kept for the tier's revive
cost: one read of the stepped count's file and the sampler's pid and /proc stat each time a reader asks the builder count (the pool-idle Stop guard, make builder-next, a handout); a step writes one small file and one line of the lane's log; a builder fewer for at least ten minutes a step; each sample reads only the event logs' lines written since the last (their ends taken at the sampler's start), a few KB; a start or re-run reads the samples file's last 1 MiB (SEED_BYTES) once for its history (470 T61: 111 re-runs in five hours on 2026-12-02 had left the 20-minute up window never filled)
last-audited: 2026-11-30
cadence-days: 7
covers: rust/gate/crates/measure_time/src/measure/sampler/adjust.rs
covers: rust/gate/crates/measure_time/src/measure/sampler/adjust/slots.rs
covers: rust/guard/shared/lane/src/builder_auto.rs
covers: rust/guard/shared/base/src/pids.rs
covers: rust/gate/crates/task_tree/src/builder_tree/pids.rs
covers: rust/guard/shared/base/src/memuse.rs
covers: rust/guard/shared/base/src/mem_limit.rs
covers: rust/gate/crates/measure_time/src/measure/sampler/adjust/limit.rs
covers: HEADROOM_MIB
covers: MEM_UP_S
covers: OTHER_CPU_CORES
covers: HOST_DOWN_PCT
covers: HOST_DOWN_S
covers: HOST_UP_PCT
covers: HOST_UP_S
covers: QUIET_S
covers: STEP_GAP_S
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
no two steps within ten minutes. A step writes `<git common dir>/l7r-builders-auto.json` and a `knob` line of the lane's log
(`builders-auto`, from, to, why, who, the figures), as `make builders-set` writes its knob line, and a line of `sampler.log`.

**The build slots' waits (461 T244).** Under the three tiers the host sits at its build-slot ceiling (461 T242), and a builder
past it adds waiting, not throughput. Each sample carries `slot_wait`: the pool trees' `slot-wait` minutes (not a scratch
hold, not the lane's nor the correctness tier's tree - `make sampler-report`'s column's waits) in the last ten minutes, over the
tree-hours its samples held. DOWN one when it has stayed over 3 min a tree-hour for ten minutes; an UP also needs it under the
line for ten. No tree held is no reading, never over. A wait's line is written at its end, so a long wait counts once it ends.
The tiers' knob `slot-wait-report-only` (470 T106; `off` the rule above, `on` set for the GM's 5-builder trial, judged on task
throughput alone: "slot waits and step-downs are reported, not deciding") makes the reading report only - still on each row and
in `make sampler-report`'s slot-wait column - stepping nothing down and holding no up, so an owed slot step is given back at the
next sample past the step gap; memory, the process slots, the host's io and a busy container still step the count down. Its
falsifier is the trial's own: tasks reaching develop an hour at 5 no better than the 32.6 h before at 4.
The tiers' knob `host-io-report-only` (470 T119; `off` the rule above, `on` set from 470 T118's measurement,
`docs/records/measurements/2026-12-04/470-t118-host-io-line/`) makes the host's io full avg300 report only - still on each row and in the
step-up's words - stepping nothing down and holding no up, so an owed host step is given back at the next sample past the step
gap; memory, the process slots and a busy container still step the count down. Why: over 43.5 h the host's avg300 was this
container's own io (0.93 of it where over 5%), over 5% 4.0% of the time, mostly under the lane's gate and the tier; builder check
spans ran 0.98 of their group's median over the line against 1.00 under it, task minutes did not follow it (Spearman 0.02 over 170
tasks), and the three step-downs sampled left as many builders at work or more and the io at 10-12% with none at work. Its
falsifier: builder check spans or task minutes measured slower while the host's io is high, or a step-down measured lowering it.

**The shared memory cap (461 T256, T257).** Every Claude container sits in one slice whose `memory.max` is the 10.0 GB cap the
laptop's memwatch warns at and memguard kills at; each sample reads it through host-diag as `shared` (`max`, and `used`: the
slice's anon + kernel, never `memory.current`, which counts file cache the kernel frees - this container read 9.84 GB by it
against 2.19 by anon + kernel at about 15:10Z). DOWN one at once while `max - used` is under a compile's measured peak (2.54 GiB,
a wide build, 461 T249) plus a 0.5 GiB margin (a GUESS); an UP also needs that room held for ten minutes. An unread cap is no
reading, never short. Not weighed per builder: a step is one builder fewer, the gap of ten minutes between steps lets the cap's
use show it.

**The process slots (463 T108).** At 2026-12-01 17:24Z the container reached its cgroup's `pids.max` of 2,048 (`pids.events`
max=317): five hook suites failed to fork and an unbounded backup push then deadlocked the correctness tier for 77 minutes, and no
sample said what filled it (346 at rest at 19:10Z; 463 T069's suites alone peak at about 450 tasks, an 8-way fan-out of its 21
suites at 497). Each sample now carries `pids` (`current`, `max`) and `pid_top`, the five command names holding the most threads
(a task is a thread), from `l7r_base::pids`. DOWN one at once while `pids.current` is past `DOWN_FRAC`, 0.7 of `pids.max`
(1,433: one largest burst of 499 T09's measurement under the limit, a GUESS, measured; 0.5 before); an UP also needs it under that line for `PIDS_UP_S`, ten minutes. Past
`REFUSE_FRAC`, 0.75 (1,536: one more builder's fan-out of about 500 before the limit, a GUESS), `make builder-tree` hands no NEW
tree out (`builder_tree/pids.rs`; a tree the task already holds comes back), naming the top names - the floor the stepped count
cannot give while no sampler runs. No escape: the reading clears as runs end. Unread or unlimited (`max`) is no reading, never short.
`grep -o '"pids":{[^}]*}' the samples file` reads each sample's. MEASURED 2026-12-20 (499 T09,
`docs/records/measurements/2026-12-20/499-t09-pids-line/results.md`): over 44,408 samples from 12-15 to 12-20, the full load (6 to 8
trees held) peaked at 1,261 (99th 773 to 822), every pass of 1,024 a `bash`/`git` burst gone within 20 to 40 s, the largest rise
between two samples 548, and `pids.events` max 0 since 12-17 13:15Z; the 0.5 line stepped 6 -> 5 three times on 12-20 for bursts
already over, a builder lost 10 minutes each. The record sets `DOWN_FRAC` at 0.7 (1,434: one largest burst under the limit, no
sample past it), set in the code by 499 T11; `REFUSE_FRAC` 0.75 stays.

**The containers' memory in use (470 T25).** At 2026-12-02 about 01:40Z six builders and the correctness tier's runner (1.6 GB)
took the containers to 9.3 GB in use against the 10 GB cap and memguard killed the tier runner, halting promotion; the session
set the builders to three by hand. The step down above (the shared room under a compile's peak plus margin) moves one builder in
ten minutes and only while the sampler reads the slice; the handout read nothing of memory. `make builder-tree` now hands no NEW
tree out while the memory in use - anon + kernel (never `memory.current`: the same night the session misread 10 GB of mostly page
cache as pressure) - is past `l7r_base::memuse::REFUSE_FRAC`, 0.6 of its cap (6.0 GiB of 10: a wide compile's 2.54 GiB peak
and the 0.5 GiB margin still land under the 9.3 GB of the kill, a GUESS; this container's anon read 2 to 4 GB with the gate quiet
and peaked at 6.95 GB with four to five builders compiling, so a handout waits out a compile peak and goes ahead between them).
470 T69 moved it to 0.7 (5.19 GiB with both runners idle): after 470 T48 no sample passed 7.82 GiB, and from every reading up to
7.0 GiB the next 15 minutes' peak plus one tree stayed at or under 8.61 (`docs/records/measurements/2026-12-02/470-t69-refuse-frac/`).
The reading is the containers' shared slice where the sampler's newest row holds `shared` and the samples file was written within
`FRESH_S` (60 s, a GUESS: six samples), else this container's own cgroup (a floor: the other containers left out). Each sample
records the same reading as `mem_use` (`used`, `max`, `from` shared or own, `line`); `grep -o '"mem_use":{[^}]*}' the samples
file` reads it. A tree the task already holds comes back; unread or uncapped is no reading. No escape: the reading clears as
compiles end.

**The instant reading's blind spot (477 T621).** At 2026-12-16 14:18:28Z the slice read 3.77 GiB with 2 trees held and the
handout passed; within four minutes compiles in five lanes (two wide, the room slot, the small lane, an overflow) ran 19 rustc and
9.05 GiB, and memguard killed a builder's rustc and the lane's runner. Over 37.8 h of samples memory followed rustc (0.235 GiB
each on the mean), not trees held (0.10), and from any reading the next five minutes rose up to 6.02 GiB, so no line on an instant
reading bounds a handout (`docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`); the before figures, 105 memory refusals in 7 days
and 7 memguard kills on 12-16 with the line refusing, are `docs/records/measurements/2026-12-16/477-t631-memory-gate/results.md`. Left standing until its
replacements land: compiles bounded in rustc by the slots (477 T628), then the builder count by non-compile memory and this
reading retired (477 T631).

**What reads it.** `l7r_queue::builder_queue::builders` - the count `make builder-next`, the pool-idle Stop guard and a
handout keep filled - takes the recorded count lowered to the stepped one, `L7R_BUILDERS` still over both. NOT the pool's cap nor
the trees the cache sweep keeps warm (`builder_pool::cap`, `builder_queue::recorded`): a step is a builder fewer for a while, and
a tree's warm cache (7 to 13 GB, its first cold checks 166 to 198 s) is not thrown away for it.

**A count only while its sampler lives.** The stepped count is read only while the clone's sampler pid file names a living
process with its start time; the sampler removes it at its end. A sampler started or rebuilt has no history, so it waits a
window out before a step up or a host step (a busy other container still steps it down at once).

**An unknown reading of the others** (host-diag absent or failing, `docs/process/audits/host-contention.md`) is no other container seen:
the host's pressure, which holds theirs, still steps the count down, and nothing holds the count low on a reading it cannot make.

Weighed and not taken: setting the tiers' `builders` knob itself (a commit in the clone a step, and the ceiling lost); lowering
the pool's cap (the sweep would evict warm trees); holding the count low on an unknown reading (a broken door would hold the pool
at two for good).

**Retired by 477 T631 (2026-12-16):** the handout's memory line (its refusal, the yield to a lane repair, a measurement's share), the
sampler's two memory steps (the shared cap's room, 461 T257, and the handout's reading past its line, 470 T38) and their mirrored up
(470 T61) - a builder held adds 0.10 GiB on the mean and a reading's next five minutes rose up to 6.02 GiB, so no line on it bounds a
handout; the compiles that fill the cap are bounded by the build slots' fixed -j (477 T628)
(`docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`); the before figures, 105 memory refusals in 7 days
and 7 memguard kills on 12-16 with the line refusing, are `docs/records/measurements/2026-12-16/477-t631-memory-gate/results.md`. A memory step a record still owes is given back at once.
The reserve below stays for the tier's revive alone (the lane crate's `lane_runner/src/runner/check/revive.rs`). The paragraph below is the record.

**A lowered memory limit steps it again (489 T76, 2026-12-18).** T631's ruling stands at the 10 GiB every count was measured under.
Under a lower limit (the GM's words: `specs/489-lane-builder-followups-2/request.md`, "the container's memory limit lowered from time
to time") the count steps down one at once, with no gap waited, and one more each `STEP_GAP_S` while the slice's memory in use is
over the limit less `HEADROOM_MIB` (3 GiB); the first comes back once the limit is whole, a further one once use has stayed under that
margin for `MEM_UP_S` (600 s). The limit is the lower of the container's `memory.max` and the slice's. The larger lever is the
compiles: `mem_limit.rs` cuts the wide slots to one under 8.91 GiB (two lane builds peaked at 5.91, 489 T57) and the tokens to those
477 T621's fit leaves under the margin (4 at 8 GiB). Not measured: work under a lowered limit; every figure is carried over from
10 GiB. Falsifier: an OOM or memguard kill with the limit lowered for ten minutes or more (the margin too small), or use under half the
lowered limit for an hour with builds waiting on a slot (too large); either reopens `HEADROOM_MIB`. Read: the lane log's `owed` lines
with `"why":"memory-limit"` and each sample's `limit`.

**The memory line's reserve and its step down (470 T38, T41).** The handout's memory line reserves `RESERVE_BYTES` (0.97e9, 0.90 GiB,
`rust/guard/shared/base/src/memuse.rs`) for each of the lane's gate and the correctness tier's runner - MEASURED by 470 T40
(`docs/records/measurements/2026-12-02/470-t40-mem-peaks/results.md`; `docs/process/process-decisions.md`, "The memory line reserves less than the
runners' whole peaks; the count is not the peak's lever": the sampler's trailing 180 s read past the line on 0.9% / 2.1% of
2026-12-01..02's samples at 2 / 3 trees, against 25.6% / 30.6% at 470 T38's first 1.6e9). The count steps down once the reading has
stayed past that line for `MEM_LINE_DOWN_S` (180 s, `rust/gate/crates/measure_time/src/measure/sampler/adjust.rs`, a GUESS: eighteen
samples, longer than one crate's compile peak). Their falsifier and threshold are this entry's memory lines (a memguard kill with no
step or refused handout in the hour before it, the reserve too small; a step down on a passing peak, the wait too short). Covered
here by 474 T40 (2026-12-02), after both reached main with no entry by the staged route.
