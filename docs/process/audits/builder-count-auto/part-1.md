# builder-count-auto - part 1 of 2

Part 1 of [builder-count-auto.md](../builder-count-auto.md), which lists every part; split by its own paragraphs' bold leads within the 20,000-byte bar (484 T05).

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
The tiers' knob `host-io-report-only` (470 T119; `off` the host rule of [builder-count-auto.md](../builder-count-auto.md), `on` set from 470 T118's measurement,
`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-04/470-t118-host-io-line/`) makes the host's io full avg300 report only - still on each row and in the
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
`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-20/499-t09-pids-line/results.md`): over 44,408 samples from 12-15 to 12-20, the
full load (6 to 8 trees held) peaked at 1,261 (99th 773 to 822), every pass of 1,024 a `bash`/`git` burst gone within 20 to 40 s, the
largest rise between two samples 548, and `pids.events` max 0 since 12-17 13:15Z; the 0.5 line stepped 6 -> 5 three times on 12-20 for
bursts already over, a builder lost 10 minutes each. The record sets `DOWN_FRAC` at 0.7 (1,434: one largest burst under the limit, no
sample past it), set in the code by 499 T11; `REFUSE_FRAC` 0.75 stays.

**The containers' memory in use (470 T25).** At 2026-12-02 about 01:40Z six builders and the correctness tier's runner (1.6 GB)
took the containers to 9.3 GB in use against the 10 GB cap and memguard killed the tier runner, halting promotion; the session
set the builders to three by hand. The step down above (the shared room under a compile's peak plus margin) moves one builder in
ten minutes and only while the sampler reads the slice; the handout read nothing of memory. `make builder-tree` now hands no NEW
tree out while the memory in use - anon + kernel (never `memory.current`: the same night the session misread 10 GB of mostly page
cache as pressure) - is past `l7r_gate_memory::memuse::REFUSE_FRAC`, 0.6 of its cap (6.0 GiB of 10: a wide compile's 2.54 GiB peak
and the 0.5 GiB margin still land under the 9.3 GB of the kill, a GUESS; this container's anon read 2 to 4 GB with the gate quiet
and peaked at 6.95 GB with four to five builders compiling, so a handout waits out a compile peak and goes ahead between them).
470 T69 moved it to 0.7 (5.19 GiB with both runners idle): after 470 T48 no sample passed 7.82 GiB, and from every reading up to
7.0 GiB the next 15 minutes' peak plus one tree stayed at or under 8.61 (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-02/470-t69-refuse-frac/`).
The reading is the containers' shared slice where the sampler's newest row holds `shared` and the samples file was written within
`FRESH_S` (60 s, a GUESS: six samples), else this container's own cgroup (a floor: the other containers left out). Each sample
records the same reading as `mem_use` (`used`, `max`, `from` shared or own, `line`); `grep -o '"mem_use":{[^}]*}' the samples
file` reads it. A tree the task already holds comes back; unread or uncapped is no reading. No escape: the reading clears as
compiles end.
