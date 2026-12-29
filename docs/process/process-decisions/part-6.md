# How we work, and why: the process decisions with their reasoning and numbers - part 6 of 11

Part 6 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## The stepped builder count bounds the trees held, at the handout (470 T66, decided by its builder, 2026-12-02)

At a stepped count of 2 the pool held 3.9 trees (470 T65). The cause was not the three paths the brief named. The handout never
read the count: `make builder-tree` refused only a NEW tree past the pool's cap (the recorded count, never lowered), so a free
warm tree went out whatever the step. `make builder-next`'s "N of M builders in flight" and the Stop guard's idle rule read the
count; nothing held a handout to it. The record is `docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-02/470-t66-held-vs-count/results.md` (`replay.py`
over the pool's log, `replay.out`): 2026-12-01..02, 478 takes.

- 325 takes (68%) found the builders' trees held at or past the count the handout read: 150 ordinary, 137 on `SCHED_OK`, 34
  repairs or fix-ups, 2 measurements, 2 with no brief. 311 of them read a count of 2.
- No tree stayed held past its hand-in: 1,016 `done` lines, each released the same second.
- Trees held, time-weighted, at a count of 2: 3.90 (19.7 h); at 3: 3.80 (12.1 h).

**DECIDED.**

- **The count bounds trees held, not builds running.** Every reading that steps it (memory, process slots, host io, another
  container, build-slot waits) is caused by builders at work, and a builder at work is a tree held. Builds running are already
  bounded where they start, by the build slots and the memory line (470 T25, T38). The handout is the one place to say no
  without stopping work.
- **A new tree is refused while the builders' trees held are at or past the count** (`builder_tree/count.rs`), a free warm one
  too, with a `count-refused` line on the pool's log. A tree the tasks hold is handed back. A builder in flight keeps its tree:
  a step down is a builder fewer from the next handout, never a builder stopped.
- **A repair or fix-up the lane owes takes a tree past the count**, read as 470 T28's yield reads it (`repairs::offer`).
- **`SCHED_OK` and measurements are counted.** `SCHED_OK` departs from the policy's pick, not from the count; a measurement
  holds a tree and may build.
- **No escape.** The count steps back up by itself, a hand-in frees a tree, and `make builders-set` is the recorded count's
  door.

Replayed under the rule, each deferred take keeping its hold's length: trees held at count 2 go from 3.90 to 2.13, at 3 from
3.80 to 2.96, all hours from 3.01 to 2.11. The 369 deferred takes wait a median 600 minutes in that replay. This is an upper
bound and not a forecast: it keeps every hold's length, but a hold at fewer builders waits less on slots, and a session at the
count briefs nothing new rather than queueing.

**Declined.**

- **Bounding builds running** (a per-builder build gate on the stepped count). The slots already bound concurrent compiles at
  2 wide and 1 small, and a gate inside a builder's run would hold a builder mid-task, which is the waiting a step down exists
  to remove.
- **Lowering the pool's cap with the step.** It would drop no warm tree, but it would refuse only cold trees, which is the bug.
- **Exempting `SCHED_OK` briefs.** They were 137 of the 325 takes past the count.

**Reopens** if hand-ins a clock hour fall at the count against 470 T65's 2-builder figure, or if a lane repair waits on the count.

## make hooks-changed keeps a shared module's direct readers; the closure is declined (467 T49, decided by its builder, 2026-12-02)

467 T38 made a changed shared module (`rust/guard/shared/<piece>/src/<m>`) select the guards whose own module reads `m` directly
(`rust/guard/src/suite_tools/deps/own/readers.rs`), leaving a guard that reaches `m` only through another shared module to the crates'
tests and the develop-to-main promotion's full `make hooks-test`. T49 asked whether a regression ever slipped through such an indirect
reader before widening. MEASURED 2026-12-02 over the lane's `karo-lane/lane.jsonl` (every batch `run` event, its `red` list) and
`karo-hooks-failed/`: of 115 promotion runs since 461 T182 started the tier (2026-11-29 05:09Z), 9 of them since T38 landed
(2026-12-01 23:38Z), five were red in a hook suite and none of those was a guard module's suite: `karo-gate.sh` (lane-25, 28, 29: the
gate binary's freshness), `karo-guard.sh` (lane-30: the detached build's 0.3 s timing) and `sync-with-main.sh` (lane-31: a lock). The
correctness tier's own `hooks-changed` was red 39 times, each caught before develop. Over the 16 shared modules changed on develop
since T38 (`git diff --name-only aeea20dc6b develop -- rust/guard/shared/src`), the closure over the shared modules' own reads makes
40 to 57 of the 57 modules under the guards' directories indirect-only readers for 12 of them (`builder_auto` and `lane_log` 57, `tree`
and `shape` 40; `tool` 31, `layout` 29; method: `readers.rs`'s pattern over each guard's module and each shared module, closed over),
reproducing T38's 55 of 60: widening is the full run. DECIDED: no change, direct readers only; zero slips in 115 promotions against
a selection that would run every suite. Declined: the closure (the full run this tier exists to avoid); depth 1 without `protocol`,
`log` and `session` (23 to 44 guards, T38's figure, and no slip to answer). **Reopens** when a promotion's full run is red in a guard
module's suite whose own module and direct reads the change left alone, while it changed a shared module the guard reaches
indirectly. The check is the same: the batch `run` events' `red` lists, then that batch's delta against the guard's reads.

## The workspace coverage build stays at -j 10: it costs no wall time and fits a wide slot (470 T51, decided by its builder, 2026-12-02)

470 T48 ran the workspace coverage build (10 or more crates) at `-j 10` holding both wide slots. Its wall-time cost was a GUESS.
T51 read the lane gate's `cover-build` Phase lines after T48 reached the lane's tree (11:00:52Z by its reflog) against the -j 22
baseline, and reran T45's `holders.py` over the same window. The record is
`F470/measurements/2026-12-02/470-t51-cover-jobs/results.md` (its `cover_builds.py`, `out.txt`, `holders-out.txt`).

| | builds | median | range |
|---|---|---|---|
| -j 22, every tree, to 10:19Z | 89 | 78.2 s | 9.3-515.1 s |
| -j 22, the lane gate | 62 | 92.2 s | 26.2-515.1 s |
| -j 10, the lane gate, 11:00Z to 19:25Z | 9 | 80.3 s | 46.2-542.0 s |

Memory: with no other wide holder beside it, the build added 1.83 GiB at the median and 1.95 at most (T45: 4.85-5.23). No sample
reached 8.0 GiB (highest 7.41, with no coverage build live), and no memguard kill fell in the window.

**DECIDED.** `KARO_COVER_JOBS` stays at 10; `cover.rs`'s doc records the measurement.

**No longer so (S1261, 2026-12-26).** The knob is gone. Every such build has since joined the machine's pool of compiler tokens, and a
cargo so joined ignores a `-j`: 6 compilers at once with `-j 2` and without it. The pool alone bounds the build.

**Declined.**

- **A raise.** There is no wall time to win back. Past j = 11, T48's priced sum (4.5 + 0.29 j + 1.42) passes memguard's 9.3 GiB.
- **A cut.** Memory is already inside a wide slot's 2.0 GiB, and a lower -j has no wall-time measurement.

**Reopens** if 20 or more -j 10 lane builds give a median past 115 s (1.25 times the lane's -j 22 median), or a memguard kill
falls with a workspace build live.

## The workspace coverage build takes one wide slot, not both (470 T76, decided by its builder, 2026-12-03)

470 T48 had the workspace coverage build (10 or more crates, -j 10) hold BOTH wide slots. T76 priced the change on observed sums
first, then ran a cold 29-crate build in one slot beside other trees' wide holders. The record is
`F470/measurements/2026-12-03/470-t76-one-wide-slot/results.md`, audit entry `docs/process/audits/cover-one-wide-slot.md` (its `470-t76-pairs.py`, `470-t76-waits.py`, `470-t76-run.sh`,
`pairs-history.txt`, `pairs-run1.txt`, `run1-samples.txt`, `waits.txt`, `holder-peaks.txt`).

- **Observed.** After T48, samples with a workspace build alone peaked at 7.32 GiB shared, and samples with two other wide holders
  peaked at 7.82. With no other wide holder, the build added 1.63 GiB at the median and 3.29 at most. Before T48, the -j 22 build
  beside another wide holder reached 9.78.
- **Live.** A cold build ran in one slot for 718 s, with another wide holder beside it (mostly a `karo-gate` tool build) in 67
  samples: p50 5.48, max 7.70 GiB. No kill fell.
- **The cost of the hold.** 20 builds held both slots for 49.6 minutes, and inside those spans other trees waited 177.3 of the
  window's 1,007.4 slot-wait minutes.

**DECIDED.** The build takes one wide slot at -j 10. `KARO_COVER_EVERY_SLOT=1` (default 0) gives back T48's hold.

**Declined.**

- **Keep the hold.** It prices past the kill only on a sum of maxima (7.32 + 3.21). The same sum prices any two wide holders past
  the kill, and they peaked at 7.82 in 2,271 samples.
- **Delete `take_every`.** It is kept as the knob's path.

**Reopens** if a memguard kill falls, or a sample passes 8.6 GiB, while a workspace build and another wide holder are live. This
change is itself the reopening that 470 T69's entry below names; 470 T82 re-read it and kept 0.7 (that entry).

## The handout's memory line moves to 0.7 of the cap (470 T69, decided by its builder, 2026-12-02)

470 T25 set `REFUSE_FRAC` at 0.6, a GUESS, and 470 T40/T41 priced the line on samples that held the workspace coverage build's
bursts. 470 T48 (10:44Z) then held that build to the wide slots. With both runners idle the line stood at 4.19 GiB, and it refused
a third builder at 4.76. T69 read the 3,544 samples from 10:45Z to 21:14Z. The record is
`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-02/470-t69-refuse-frac/results.md` (its `price.py`, `out.txt`).

- **The peaks.** No sample passed 7.82 GiB at any count of trees held (1 to 6). None was over 8.6, and no memguard kill fell.
- **The rise.** A sample's next 15 minutes rose least where the reading was highest: 4.43 GiB at most from 3.0-3.5, 1.78 from
  6.0-6.5, 0.86 from 6.5-7.0. A band's top plus its max rise plus one tree's 0.30 stays at or under 8.61 in every band to 7.0.

**DECIDED.** `REFUSE_FRAC` goes to 0.7. The line runs from 5.19 GiB (both runners idle) to 7.00 (no reserve). The share of
samples open to a handout rises from 77.5% to 95.3%. The sampler's 180 s step-down fires on 0.0% (0.4% at 0.6).

**Declined.**

- **0.75.** Its line reaches the 7.0-7.5 band, which has 7 samples.
- **The worst rise moved to the line.** It puts the 4.50 rise that followed a 3.3 reading on top of the line, which the bands
  show never happens. It refuses even 0.6 (9.35).
- **The observed peak after a handout.** It is 8.12 at every f, so it cannot choose between them.

**Re-read after 470 T76** (470 T82, 2026-12-03). T76 freed the second wide slot at 00:47Z. T82 ran T69's `price.py` over the
4,365 samples from 00:48Z to 13:27Z: `docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-03/470-t82-refuse-frac-reread/results.md` (`out.txt`, `pairs.txt`).
A workspace build ran beside one or two other wide holders in 136 samples, at most 7.09 GiB. The window's peak was 7.39 (T69:
7.82), and no kill fell. Every band's top plus its max rise plus one tree stays at or under 8.18, and 0.7 opens 97.7% of samples.
**Kept at 0.7.** Declined: 0.75, which adds 1.1 points of open samples on a 7.0-7.5 band of 15.

**Reopens** if a memguard kill falls with the line at 0.7, or a sample passes 8.6 GiB. 470 T100 re-read it over 2026-12-03T03:43Z
to 12-04T12:20Z: peak 8.50 GiB, no kill, so 0.7 is kept (the next entry).

## No compile runs outside the build slots; the tree-level memory lines are not the throughput lever (470 T100, decided by its builder, 2026-12-04)

The GM, 2026-12-04: *"I'm just wondering what our RAM usage is if not compiling"*. The session's reading of 32.6 h of samples
found idle flat at 3.08 GiB, and every rise over 0.5 GiB came with rustc. It also found 7% of the samples "with no slot held"
running rustc, among them the largest rise: 2.87 to 8.50 GiB, 2026-12-04 06:58-07:01Z. 470 T100 asked which compiles bypass the
slots, and whether the handout's line should then limit compiles rather than trees. The record is
`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-04/470-t100-slot-bypass/results.md` (its `bypass.py`, `out.txt`).

- **No bypass.** The sampler's `held` is the pool trees held, not the build slots. Joined to the slots' start marks (470 T49),
  4,233 of the window's 4,240 compiling samples fell inside a holder's span. The 7 others were 1 or 2 rustc at 3.45 GiB at most:
  cargo's probes at a build's end. The 8.50 GiB burst was the `land` tree's gate (a lane fix-up's `beside` run, which `lane.jsonl`
  logs as `beside`, not `run`) with two wide holders and the small lane. 470 T42/T44/T46 closed the bypasses there were.
- **The lines on trees cost little.** The handout's line refused 2 handouts, which were taken 2.9 and 2.0 min later. The sampler's
  memory step-down of `builders-auto` held 2 more, by 10.1 and 10.6 min. That is 25.6 task-minutes in 32.6 h, with the count at its
  ceiling of 4 for 28.66 h. The slot-wait step-down held 3 tasks for 24.6 min.

**DECIDED.** Nothing is put under a slot, since nothing runs outside one. `REFUSE_FRAC` stays at 0.7. Moving the line from a
tree's handout to a slot's start is not built here, because it can win at most those 25.6 minutes. It is filed as 470 T104
with these figures, for the session to keep or withdraw.

**Declined.**

- **A slot census in each sample.** The marks plus the `Phase` lines already give it (`make holder-peaks`, `bypass.py`). The
  misreading was of the field's name, which the sampler's own note gives.

**Reopens** if a compiling sample past 5 GiB falls outside every slot span, or if the tree-level memory refusals and step-downs pass
an hour of task delay a day.

## An informational lane line wakes no wait; it saves wakes, not bytes (468 T129, measured by its fix-up r187, 2026-12-03)

The GM, 2026-12-03, of five wakes in 14 minutes over landed and fast-forward lines: *"That is sooooooo much output and so many
turns!"* 468 T129 writes such lines `info`: a batch landed, a filings fast-forward, and a heartbeat while the landing runner's own
batches move (`wake.rs`'s `MOVES`, narrowed by review f195). None of them ends `make lane-wait`. Each rides, summed up, with the next
line that owes an action. The record, which `python3 -I replay.py /karo/.git/karo-lane/lane.jsonl <from> <to>` reproduces, is
`docs/process/COORDINATOR_KEPT_AWAKE/measurements/2026-12-03/468-t129-wake-bytes/results.md`.

- **Wakes.** Over 08:30-11:30Z 2026-12-03, 10 -> 3. Over 11:09-11:23Z, 4 -> 0. Over 2026-12-01, 194 -> 170.
- **Bytes.** About even: 3,190 before against 2,606 in wakes plus 611 carried to a later wake or prompt (+27). Every info line is
  still shown once.

**DECIDED** (by the task, the GM's complaint its ground): kept. **Reopens** if the bytes the session is shown, not its wakes,
become the cost to cut: then the summary line itself would have to shrink.

## An owed item is named only once it is due: 78,758 owed bytes and 8 held Stops in 2 h became 890 and none (468 T116, 2026-12-03)

The GM, 2026-12-03, of the hourly owed holds, `F503/rulings-2026-12-03.md`, "An owed item is named only once it is due: 78,758 owed bytes and 8 held Stops in 2 h (2026-12-03)".
468 T106 names an owed item at a Stop and at a prompt only once its dated `when` has come, and a prompt otherwise carries one count
line. 468 T116 measured it in the coordinating session's own transcript, two hours of the old code (04:41-06:41Z) against the
session's last two hours (11:16-13:16Z, T106 on main since 10:58Z): `F468/measurements/2026-12-03/468-t116-owed-after/results.md`,
reproduced by its `replay.py`.

- **Prompt notes.** 42 notes, 69,132 bytes (1,186 or 1,876 a prompt) -> 24 notes, 890 bytes (37 or 38 a prompt).
- **Stop holds.** 8 (each the Stop's only text, so 8 turns), 9,626 bytes -> 0. The interval was per item, so nine items held a
  Stop about every 15 minutes.
- **Not seen live:** a due item's note and hold - none was due after.

**DECIDED** (by the task): T106 kept. Declined: dropping the count line too (890 bytes in 2 h; it is where an undated item stays
visible). **Reopens** if a due item's hourly hold proves as frequent as the old ones once dated items fall due (the first,
2026-12-04).

## The measurements saved before the push's measurement check, each with its decision (474 T30, backfilled 2026-12-02)

474 T15 made the push refuse a saved measurement that no entry here or in `docs/process/audits/` names (451 T320's rule).
The 84 saved before it, counted over develop by T15's naming rule, are named below. Each was written by the task its commit names;
the decision it bore is that task's, as its commit subject and its section in the feature's `plan-done` or `tasks-done` record state
it, and this backfill repeats only that - it adds no reasoning of its own. Where the record states no decision, the line says so.
The verdicts: **adopted** (a change built on it), **declined** (a lever measured and not built), **left for more data** (a follow-up
filed, nothing decided yet), **no decision** (a record that decided nothing - a check-first, a close-out, a cause found - and why).
A later session reopening one starts from its task's record and its results file. A unit marked (deleted) was removed between 2026-12-22 and
2026-12-26, nothing in force resting on it. The last commit that holds it, under `docs/records/measurements/`: d9b934ceb7 for a unit of
November (503 T47), a987753711 for one of 1 to 16 December (503 T48) and addc047fd0 for the four of 1 and 2 December that 503 T68 took.

### 2026-11-25 (one commit, 9d1a6f58b7: the session's measurements kept so a fresh container can pick up)

- `2026-11-25/audit-live.txt` (deleted) and `2026-11-25/evict-dry.txt` (deleted) - a disk audit (the build cache
  182.6 GB against its 100 GB budget) and a dry eviction run. **Adopted**, as the evidence of the disk budget (`docs/process/audits/disk-budget.md`,
  451 T245/T246); that entry quotes 190 GB from its own run, and whether these files are that run the record does not say.
- `2026-11-25/task-time` (deleted) - the task time breakdown of 2026-11-24/25 (`tt24-final.log`). **No decision**: the source
  of the talk's figures (`F449/port-talk-interrogations-draft.md`), each decision of the talk recorded in its own entry.
- `2026-11-25/trials` (deleted) - the builders' friction notes of 451 T227-T249 (the parallel trial). **No decision** of its
  own: the record names no decision taken from these notes; the trial's count decision is "Two code builders at once" above.
