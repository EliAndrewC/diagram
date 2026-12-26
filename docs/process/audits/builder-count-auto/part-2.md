# builder-count-auto - part 2 of 2

Part 2 of [builder-count-auto.md](../builder-count-auto.md), which lists every part; split by its own paragraphs' bold leads within the 20,000-byte bar (484 T05).

**The instant reading's blind spot (477 T621).** At 2026-12-16 14:18:28Z the slice read 3.77 GiB with 2 trees held and the
handout passed; within four minutes compiles in five lanes (two wide, the room slot, the small lane, an overflow) ran 19 rustc and
9.05 GiB, and memguard killed a builder's rustc and the lane's runner. Over 37.8 h of samples memory followed rustc (0.235 GiB
each on the mean), not trees held (0.10), and from any reading the next five minutes rose up to 6.02 GiB, so no line on an instant
reading bounds a handout (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-16/477-t621-compile-memory/results.md`); the before figures, 105 memory refusals in 7 days
and 7 memguard kills on 12-16 with the line refusing, are `docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-16/477-t631-memory-gate/results.md`. Left standing until its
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
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-16/477-t621-compile-memory/results.md`); the before figures, 105 memory refusals in 7 days
and 7 memguard kills on 12-16 with the line refusing, are `docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-16/477-t631-memory-gate/results.md`. A memory step a record still owes is given back at once.
The reserve below stays for the tier's revive alone (the lane crate's `lane_runner/src/runner/check/revive.rs`). The paragraph below is the record.

**Its after (494 T01, 2026-12-25).** Over 12-18 to 12-24 against 12-10 to 12-16: hand-ins 163 a day against 61 (101 without the light
trees), memory refusals 0 against 105, memguard kills 37 against 8. Of the 37, 3 came in the first four days and 34 from 12-22,
five days after the retirement, which stands. The builder count does not explain that rise by itself (0.34 kills an hour at a count of 6
from 12-22, 0.03 before, mostly at 6 too) and its cause is not shown (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-25/494-t01-memory-gate-after/results.md`).

**A lowered memory limit steps it again (489 T76, 2026-12-18).** T631's ruling stands at the 10 GiB every count was measured under.
Under a lower limit (the GM's words: `F489/request.md`, "the container's memory limit lowered from time
to time") the count steps down one at once, with no gap waited, and one more each `STEP_GAP_S` while the slice's memory in use is
over the limit less `HEADROOM_MIB` (3 GiB); the first comes back once the limit has been whole for `MEM_UP_S` (501 T67; at once before), a further one once use has stayed under that
margin for `MEM_UP_S` (600 s). The limit is the lower of the container's `memory.max` and the slice's. The larger lever is the
compiles: `mem_limit.rs` cuts the wide slots to one under 8.91 GiB (two lane builds peaked at 5.91, 489 T57) and the tokens to those
477 T621's fit leaves under the margin (4 at 8 GiB). Not measured: work under a lowered limit; every figure is carried over from
10 GiB. Falsifier: an OOM or memguard kill with the limit lowered for ten minutes or more (the margin too small), or use under half the
lowered limit for an hour with builds waiting on a slot (too large); either reopens `HEADROOM_MIB`. Read: the lane log's `owed` lines
with `"why":"memory-limit"` and each sample's `limit`.

**The memory line's reserve and its step down (470 T38, T41).** The handout's memory line reserves `RESERVE_BYTES` (0.97e9, 0.90 GiB,
`rust/gate/crates/memory/src/memuse.rs`) for each of the lane's gate and the correctness tier's runner - MEASURED by 470 T40
(`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-02/470-t40-mem-peaks/results.md`; `docs/process/process-decisions.md`, "The memory line reserves less than the
runners' whole peaks; the count is not the peak's lever": the sampler's trailing 180 s read past the line on 0.9% / 2.1% of
2026-12-01..02's samples at 2 / 3 trees, against 25.6% / 30.6% at 470 T38's first 1.6e9). The count steps down once the reading has
stayed past that line for `MEM_LINE_DOWN_S` (180 s, `rust/gate/crates/measure_sampler/src/measure/sampler/adjust.rs`, a GUESS: eighteen
samples, longer than one crate's compile peak). Their falsifier and threshold are this entry's memory lines (a memguard kill with no
step or refused handout in the hour before it, the reserve too small; a step down on a passing peak, the wait too short). Covered
here by 474 T40 (2026-12-02), after both reached main with no entry by the staged route.

**A builder's start asks the memory first (511 T23 step 4, 2026-12-23, by hand on the GM's word; settings since 519 T20).** `start_room` of `mem_limit.rs` refuses a
start where every task of the container stood waiting on memory for more than `START_STALL_PCT` (10%) of the last minute, or where less
than `START_ROOM_MIB` (2,560) stands free under the container's limit, the file cache not counted. Both are GUESSES from two sightings
of 2026-12-22 and 12-23: at 26% stalled with 8.5 GB in use the machine did almost no work, and a start grew by up to 0.9 GiB. A task
refused is tried again after a wait that grows to `BACK_MAX_S` (600 s) at most, its first `FREE_TRIES` (3) at the plain interval. What
would change them: starts refused (`run-no-room` in the lane's log) while memory in use stands under 7 GB, or memguard acting after one.
Since 519 T20 the two are the settings `start-room-mib` and `start-stall-pct` (`make tiers SET=`), the constants their defaults, so that either
can be moved on the tasks finished before and after; and a red promotion's repair asks the same room.

**A step up goes the whole way (501 T67, 2026-12-23).** Once what stepped the count down has cleared for its window, the count goes in
one step to the recorded one, less the steps whose own reason still stands; the tiers' knob `step-up-builders` (0, all the way, a
GUESS) holds one step up to at most that many. A step down stays one, and waits for no gap after a step up, since the climb may have
been too large. WHY: on 2026-12-22 UTC the count went from 3 to 8 one builder a gap, 03:08:43Z to 03:59:25Z in the lane's log, the
memory cap lifted and the recorded count raised from 4 to 8 meanwhile, until the GM had it overridden by hand. Read: the lane log's
`builders-auto` lines, `from` and `to`.
