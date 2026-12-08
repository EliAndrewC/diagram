# The number of builders: three, four or five (461 T35) - part 2 of 2

Part 2 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## 4. The build slots

`L7R_BUILD_SLOTS` 2 and `L7R_BUILD_SLOTS_SMALL` 1 (`rust/gate/crates/rustc/src/rustc/slot.rs`). `slot-wait` lines written from a
builder's tree, scratch waits left out; a tree-hour is an hour of one held tree.

| regime | trees | tree-hours | waits | minutes waited | a tree-hour | one wait, s: median / 90th / largest | share of check steps + waits |
|---|---|---|---|---|---|---|---|
| A warm | 2 | 6.8 | 7 | 1.3 | 0.20 | 5.6 / 52.5 / 52.5 | 1.9% |
| A warm | 3 | 34.9 | 35 | 11.7 | 0.34 | 10.0 / 60.0 / 70.4 | 4.0% |
| A warm | 4 | 58.0 | 105 | 32.3 | 0.56 | 9.6 / 49.5 / 141.3 | 5.1% |
| B cold | 4 | 4.6 | 13 | 16.5 | 3.57 | 45.0 / 241.0 / 272.5 | 20.5% |
| C warm | 3 | 2.8 | 3 | 0.5 | 0.19 | 13.2 / 13.6 / 13.6 | 1.1% |
| C warm | 4 | 10.8 | 89 | 21.4 | 1.98 | 3.0 / 43.2 / 103.7 | 10.4% |
| C warm, without `make under-load` | 4 | 10.8 | 38 | 12.5 | 1.15 | largest 81 | 6.4% |
| C, five live | 5 | 1.0 | 4 | 0.2 | 0.19 | 1.0 / 9.1 / 9.1 | 1.4% |

- One item is over a tenth of C's total: a `LOAD=1` task's `make under-load` in t269 (51 waits, 8.9 of the 21.4 minutes, four of
  them 100 to 104 s at 19:51:59Z). Since T101 the four-tree figure is 4.18 minutes a tree-hour, two thirds of it that one run.
- A builder's check steps are 8 to 17 minutes of a held tree-hour; its slot waits at four trees are 0.6 to 2.0. **The slots are
  not the next limit at four**: under 4% of a builder's hour.
- **What five implies (an extrapolation).** A's steps are +0.14 and +0.22 minutes a tree-hour for each tree added: about 0.8 at
  five. C's step from three to four is six-fold on 2.8 tree-hours at three, which is too little to project from: 2 to 7 minutes a
  tree-hour at five is as close as it goes. A cold hour is the exception at any count (3.57 at four).
- The landing's own waits (a median of 4.5 to 6.0 s warm, largest 132.8 s) block no builder.

## 5. What a fifth would meet

- **Memory, typical: it fits.** By the three-to-four steps (median -0.05 to +0.22 GiB, 90th -0.02 to +0.47) five trees would sit
  at a median of 3.9 to 4.2 GiB and a 90th percentile of 5.1 to 5.6 on today's floor. This is an extrapolation from two pairs of
  rows whose steps disagree in sign; take it as plus or minus 0.5 GiB. The twelve live minutes at five read 4.74 / 6.63 / 7.18,
  above that range: b2 is cold and the floor rose to 3.8 in the same hour.
- **Memory, worst: it does not fit today, at four or five.** The tail is set by which builds coincide (section 1), not by trees;
  a fifth tree adds a quarter more handouts and so more chances, not a larger coincidence. See section 2.
- **Processor: the resource nearest its limit, and not yet at it.** `cpu_some`, the share of a sample in which some task waited for
  a core, is 7% at four trees in C and 16% in the twelve minutes at five (26% in the cold hour at four). load1 is over the 22 cores
  in 60% of warm samples at four and 79% at five, but load1 also counts tasks blocked on the disk, which 462 T562's record found
  busy today, so it overstates the wait for a core. The record has no warm hour at five to say what either does to a task's minutes.
- **The slots: not yet** (section 4).
- **The coordinator**: not measured; its turnaround proxy rose from 0.5 to 1.4 minutes between A and C at the same count.
- **The work**: `make builder-next` named 22 open tasks at 20:13Z, so the queue is not short; whether five at once overlap in
  their crates and conflict at hand-in is not in the record.

## 6. How a fifth tree is added and handed out

b2 was made at 20:06:40Z (`"event":"make"` in the pool's log, held by 461 T120), so the first command has been run.

- **To make one more tree** (cold; refused at the cap otherwise): `L7R_BUILDER_POOL=5 make builder-brief T=<task> F=<feature>
  KIND=<kind> ...` with every tree held. The cap (`builder_pool::CAP`, 4) is consulted only when no tree is free
  (`rust/gate/crates/task/src/builder_tree.rs`, the refusal after the free-tree loop).
- **To hand b2 out again**: nothing special. A handout takes the first FREE tree in the registry's order (t269, t270, t271, b1,
  b2) before it looks at the cap, so `make builder-brief` reaches b2 whenever the other four are held. `make builder-trees` prints
  "5 of 4 (the cap, L7R_BUILDER_POOL)" meanwhile, which is true and harmless.
- **`L7R_BUILDERS=5` on a make command** changes only the count `make builder-next` and `make task-time` print.
- **What else reads the count, and cannot be raised by a running session**: the pool-idle Stop guard
  (`rust/guard/src/guards/pool_idle_hooks.rs`) and the scratch sweep's kept trees (`scratch_sweep_hooks/sweep/evict.rs`) read
  `L7R_BUILDERS` in the HOOKS' environment. The session's process holds no `L7R_` variable (`/proc/7015/environ`) and no settings
  file sets one, so both run at the constant, 4. Raising it needs the constant changed (`rust/guard/shared/src/builder_queue.rs`)
  or an `env` entry in a settings file, which is the GM's to add. Until then:
  - the idle guard is silent with four held and b2 free - nothing refuses a stop that leaves the fifth unfilled; it refuses
    nothing it should not;
  - the sweep does not keep b2's cache while b2 is free. The cache is 61 GB of its 100 GB budget (`L7R_CACHE_BUDGET_GB`; `disk::BUDGET_GB` in `scratch_sweep_hooks/disk.rs`) with
    278 GB of disk free, so nothing is taken tonight; past the budget, b2 goes first and its next handout is cold (166 to 198 s
    for a first `builder-checks`, 451 T520).
  Filed T161 (one recorded count the gate, the guard and the sweep read).
- **To go back to four**: stop handing b2 out. `make builder-tree-drop TREE=/diagram/.clones/diagram-backlog-b2 REASON="<two words or more>"` removes it and its cache.

## 7. The recommendation, and what would change it

**Run five for eight warm hours and read it; deal with the rust-analyzer first (T157).** Not "five, settled": the record
holds twelve minutes at five. Not "stay at four": nothing measured says four is the machine's limit, and the trial costs one cold
tree, already paid.

Why eight hours: FR-010 calls a window like another only at eight hours or more of builder work with its time-weighted trees held
stated, and no window since the lane reaches that at any count (C is 4.1 h, 2.7 of them at four). Hand-ins a clock hour spread
from 5 to 10 at the quartiles, so eight hours give a mean good to about 0.9 an hour, and a fifth tree's whole worth is about 1.7.
That tells "a full fifth" from "nothing" only roughly. The per-task figures decide
sooner, so read all of these (`t35-analyze.py`; T163 files them into `make sampler-report`), five against four, warm hours since
T101 only:

| read | at four (this record) | five is carried if | back to four when |
|---|---|---|---|
| `oom_kill` | 0 in 46 h | 0 | any rise: at once |
| `anon` | 90th 5.15 GiB, max 7.02 (C) | 90th under 7 | one sample over 9.0 GiB, or over 8.0 for a minute: stop the analyzer first (below), then drop the fifth |
| `mem_full_us`, s an hour | 55 (C), 29 (A) | under 180 | over 180 for an hour (5% of the time) |
| `cpu_some_us`, s a sample, median | 0.7 (C), 2.6 in the cold hour | under 2.0 | over 2.0 across an hour, or load1's hourly median over 44 |
| a fix's brief-to-hand-in, median minutes, in its size band (code and test lines of the hand-in; section 3a) | 16.9 at 50 to 200 lines, 21.2 at 200 to 600 | each band within a quarter of four's | either band's median over half again four's (25 and 32 minutes) with eight or more fixes in the band |
| slot-wait, minutes a tree-hour | 1.15 (C), 0.56 (A) | under 5 | over 5: try `L7R_BUILD_SLOTS=3` before dropping a tree |
| release to next handout, median minutes | 1.4 (C) | under 3 | over 3: the coordinator is the limit, a tree more adds nothing |
| hand-ins a clock hour, read beside the hand-ins' median size (section 3a: 110 non-test and 118 test lines in A at four, 224 and 352 in C) | median 7 (C, 4 hours), 8 (A, 14 hours) | median 9 or more at a size no smaller than four's window | at or under 7 at a like size: the fifth added nothing |

| hand-in to landed, median minutes (`t35-lane.py`) | 50.2 before T101 (n 36), 12.5 since (n 3) | under 30 | over 30, or more than six hand-ins in no batch: the lane is the limit again, and a tree more adds hand-ins that do not land |

To stop the analyzer: the session runs `kill <pid>` on the `rust-analyzer` under its own `claude` process (pid 674300 at 20:17Z;
the plugin starts a fresh, small server at its next LSP call); to keep it off, the GM sets
`rust-analyzer-lsp@claude-plugins-official` to false in `~/.claude/settings.json` (its line 263). T157 measures which.

Every threshold in the two right-hand columns is a GUESS, a knob set here from these rows and to be moved by the trial.

**The trial was started out of this order.** b2 was made at 20:06:40Z with the analyzer still running and the hooks still reading
four. The count's record is `dev/audits/builder-count.md`, written with this record: four, with five on trial. The two constants
(`builder_queue::BUILDERS`, `builder_pool::CAP`) are source, which a measurement's builder does not edit
(`scripts/container/builder-brief.md`, "THE FOUR KINDS": a measurement changes no source and its report is the next builder's
brief; `builder_brief_hooks.rs` refuses a measurement that orders a source edit). T159 sets them to five, on trial, as its FIRST
step and reads the trial as its second, with the stale "(3)" beside `L7R_BUILDERS` in `scripts/container/builder-brief.md`,
`docs/process-decisions.md` and `scratch_sweep_hooks/sweep/evict.rs`.

## 8. Levers filed

| task | lever | what it is worth, from this record |
|---|---|---|
| 461 T157 | the session's rust-analyzer: stop, bound or restart it | 3.0 GiB of 10; the memory stall 2 to 3 times A's |
| 461 T159 | set the constants to the trial's five now, then read the trial against section 7 | the hooks cover the fifth tree; the answer this record cannot give |
| 461 T161 | one recorded count the gate, the guard and the sweep read | the idle guard and the sweep follow a trial without a relaunch |
| 461 T162 | trace the builds the slots do not bound (46 rustc, 8.43 GiB, 03:59Z) | the one warm episode within 1.6 GiB of the cap |
| 461 T163 | `make sampler-report` prints these tables | this reading in one command, not a script |
