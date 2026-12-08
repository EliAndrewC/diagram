# How we work, and why: the process decisions with their reasoning and numbers - part 5 of 10

Part 5 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## Decided (continued)

### The direct route lands over a batch awaiting its fix-up; the fix-up is folded, not waited for (decided 2026-12-02, 468 T61)

On 2026-12-02 the correctness tier's direct route of a `[blocking]` hand-in (check-592, -602, -605, -611, -619: 474 T28, 468 T57,
463 T122, 463 T125, 474 T34) put `develop` on main while the develop-to-main batch before it awaited its fix-up, and the lane ended
that batch as superseded within 3 s (lane-75, -78, -79, -80, -83; `.git/l7r-lane/lane.jsonl`). Each fix-up had been asked 8 to 21
minutes before (03:05:57Z to 03:27:20Z, 04:00:07Z to 04:17:07Z, 04:21:51Z to 04:32:51Z, 04:40:25Z to 04:48:16Z, 05:01:30Z to
05:11:51Z), and the batches' gates ran 13.7 to 15.5 minutes (lane-73, -84, -85 `beside` lines). DECIDED: the route does not wait.
Waiting would hold a blocking hand-in for the fix-up's rest and one more gate - about 20 to 35 minutes on those figures - and three
of the five blocking hand-ins were themselves the carries of the batch before, so a carry would wait on the batch whose fix-up it
follows: the bootstrap deadlock 468 T44 was built against, and against the GM's words that file the route ("this is blocking
EVERYTHING", 461 T232). What the supersession cost is answered by 468 T58's fold: the superseded fix-up's reds join the next fix-up
the lane asks, and a commit its builder handed in is parked and named as that builder's head start
(`rust/gate/crates/lane/src/runner/run/fixup/fold.rs`). The cost kept: the superseded builder's work is redone from that head start,
and the batch's non-blocking changes reach main ungated by its `make done`, as the route's module doc already accepts. Declined:
waiting for an open fix-up's arrival (the delay above); landing only up to the blocking commit (a commit no check ran alone,
`snapshot/direct.rs`'s doc). Reopens if a superseded fix-up's reds are not answered by the next fix-up (the fold missing them), or
if a fix-up builder's head start is lost twice in ten supersessions.

## What counts as a regression in the regression rate (471 T18, decided by the coordinating session, 2026-12-02)

The GM asked for the ratio of new defects filed to tasks landed as a process metric, warning that "like all metrics it can be
misleading and gamed in unhealthy ways if we're not careful" (2026-12-02). Measured by hand for 2026-12-01 19:00Z to 12-02 05:00Z:
8 regressions among 94 filed, against 175 closed (about 1 in 22). 471 T15's builder found no reliable text rule telling a regression
apart in a task title. DECIDED: a `REGRESSES=<commit or task>` tag at `make task-add`, and beside it a cross-check against
under-tagging - the `[bugfix]` lines filed in the window that name a commit sha landed in the same window, counted apart and listed
when untagged; lines neither rule classifies are listed as unclassified, never dropped. Declined: a title-text heuristic alone (no
rule separates a regression from a pre-existing defect found nearby); the tag alone (lowered by leaving it off, the gaming the GM
warned of). Reopens if the untagged sha-named count runs above the tagged count for a week, or the unclassified list exceeds a fifth
of the filed.

### For the process reviewer: kinds of new task, counted apart - four examples, the reviewer's own categories (the GM, 2026-12-05)

The GM, 2026-12-05 (dictated), for the process reviewer's notes: "oftentimes, we will have a feature or a set of tasks within
a feature where one or more of the initial tasks is to perform an assessment or a review or take some measurements or do some
design work or gather requirements or whatever it is in order to be able to file a bunch of other tasks. so anytime that
happens, we're gonna find ourselves in a situation where we completed one task and then we opened 10, or sometimes more than
that. sometimes we complete a task and then file a new feature that has 50 tasks already filed." ... "if we make five bug
fixes, and in the course of making those five bug fixes, we realize as part of landing on main that we introduced two new
bugs, then that is an important ratio to understand. but that is different from us fixing five bugs and then having a linting
error. And that situation, as well as the other one, are different from us fixing five bugs and then realizing that there is
another bug that was already present that we had never noticed. and all of those situations are extremely categorically
different from fixing five bugs as the initial part of a feature and then as the initial part of that same feature, filing 10
more tasks that the feature had asked to be filed once we were at the appropriate place for it. So we should make sure that
whatever measurements we're taking or metrics that we are using to decide what is us doing well versus doing poorly kind of
recognizes the inherent differences between these things."

The GM, the same afternoon: "To be clear, I am NOT saying those are the ONLY categories - those were examples. The process
reviewer might need to periodically assess the categories for itself, including when creating them in the first place!" So
the four below are his EXAMPLES, not a fixed list: the reviewer sets its categories itself when it first builds its metrics,
and reassesses them periodically.

The four examples, and what tells them apart today:
1. **A regression**: a defect a change we landed introduced. The `[regresses: <ref>]` tag and its cross-check above (471 T18)
   already count it apart.
2. **A landing finding of no defect**: a lint, a wording or a format red met at the gate or a tier review and mended in a
   fix-up. Most never become a task (468 T152 refuses a trivial filing), but a carried review finding does (468 T178, T192,
   T195 and T196 are tier-review findings, a mix of this kind and the first).
3. **A pre-existing defect found nearby**: present before the change, never noticed (463 T180-T186, old "clone" wording that
   step 10's builders found). Nothing marks it yet.
4. **A planned filing**: tasks a feature asked to be filed once an assessment, measurement, design or earlier step reached
   the right place, e.g. 463 T034-T036 (write steps 11-13's tasks; step 11 alone is about 68 units) or a feature filed with
   its tasks. Nothing marks it yet, so today's opened-against-closed counts treat it as growth.

So the open-against-closed ratio this session has quoted (2026-12-05: 463, 18 open at the day's start, 13 closed, 9 filed and
still open) mixes all four. What would change it: the process reviewer's metrics, which this entry hands it; a task to tag the
third and fourth kinds at `make task-add` (as REGRESSES= tags the first) is the reviewer's to file or decline.

## The memory line reserves less than the runners' whole peaks; the count is not the peak's lever (470 T40, decided by the measuring session, 2026-12-02)

Memguard killed the correctness tier's runner twice on 2026-12-02. The first kill came at 01:40Z, at 9.53 GiB shared on the
sampler. The second came at 08:43Z, at 9.78 GiB, with 5 trees, the tier's run and lane-87's gate. 470 T38 then reserved 1.6e9
bytes under the 6.00 GiB handout line for each runner. That puts the line at 3.02 GiB with both idle.

The samples from 2026-12-01 to 12-02 were measured in `docs/records/measurements/2026-12-02/470-t40-mem-peaks/results.md` (its
`peaks.py`, `out.txt`). Each figure is over an idle floor of 2.48 GiB:

| party | p99 | max |
|---|---|---|
| one builder | 2.07 | 4.56 (unattributed) |
| the tier's run alone | 2.93 | 3.29 (1.68 of it the runner process) |
| the lane gate alone | 3.79 | 4.28 |
| both runs together | 4.14 | 4.18 |

The worst coincident sum was 9.78 GiB. The highest sample without a memory stall was 9.33 GiB.

**N.** No builder count fits under 9.3 GiB on the strict sum of peaks: 2.48 + 3.29 + 4.28 is 10.05 with no builder at all. The
runners as measured together leave room for 1 builder. The observed maxima allow 2: counts 0 to 2 never passed 9.3, while 3
reached 9.74.

**The count is a weak lever.** A held tree adds a 0.2 to 0.3 GiB median, and the peaks are not monotone in the count: 4 trees
reached 8.32 GiB and 6 reached 7.67. Both kill bursts were 20-22 rustc with 4 cargo at once, past the 2 wide and 1 small build
slots, and rose from about 6 GiB to the kill within 86 to 96 s. That is faster than any step-down window.

**DECIDED.**

- **The reserve.** `RESERVE_BYTES` goes to about 0.97e9 bytes (0.9 GiB) each, which puts the line at 4.20 GiB with both runners
  idle. The trailing 180 s then read past the line on 0.9% / 2.1% of samples at 2 / 3 trees, against T38's 25.6% / 30.6%, which
  steps the count toward 1. The runners' compile peaks share the builders' slots, so reserving them whole on top counts them
  twice. Filed as 470 T41, since this measurement changes no source.
- **The other knobs.** `REFUSE_FRAC` stays at 0.6 and `MEM_LINE_DOWN_S` at 180 s.
- **The peak's own levers.** These are filed as 470 T42 (the compiles that run outside the slots at the bursts) and 470 T43 (the
  tier runner's resident growth, 1.25 to 1.68 GiB over its life).

**Declined.**

- **The literal sum of peaks as the rule.** It allows no builder at all.
- **Raising `REFUSE_FRAC` instead of lowering R.** It is shared with the handout's refusal.
- **A shorter `MEM_LINE_DOWN_S`.** The bursts are under 100 s, and a window short enough to catch them would chase every compile.

**Reopens** if a kill comes with 2 or fewer trees held and the reserve at 0.97e9, or if 470 T42 lands and a burst past the slots
still reaches 9.3 GiB. 470 T100 (2026-12-04) found no burst past the slots in 32.6 h, the peak 8.50 GiB, every holder slotted
(its entry below).

## The workspace coverage build is the one holder past the wide slot's budget; the slot count stays (470 T45, decided by the measuring session, 2026-12-02)

470 T42 found that at the 08:42Z kill every recorded compile held a slot, so T45 measured each build-slot holder kind's memory
against `slot.rs`'s 2.0 GiB a wide build before any further slot or builder-count change. The record is
`docs/records/measurements/2026-12-02/470-t45-holder-peaks/results.md` (its `holders.py`, `out.txt`). It covers 3,939 holds of 20 s or
more, 2026-12-01T02:37Z to 12-02T10:2xZ, from the `Phase` lines against the sampler's `shared.used`. Each figure is the GiB a
hold added over the 30 s before it, with no other wide holder beside it:

| holder | p90 | max |
|---|---|---|
| the workspace coverage build (`cover.rs` `build()`, 10 to 30 crates at `-j` 22) | 4.85-5.23 | 4.85-5.23 (median 3.3-4.7; a build of 10 or more crates adds 0.5 to 5.2) |
| every other wide kind (tool, test, small coverage builds, pre-warm) | 1.18-1.90 | 1.53-2.69 |
| unslotted test runs, coverage runs, hooks suites (mean, OLS) | - | -0.01 to 0.09 |

The workspace coverage build is live in 3% of the samples, but in 7 of the 8 at or past 9.3 GiB and 16 of the 17 at or past 8.6.
It was the only wide holder at 19:27Z on 12-01 (9.74 GiB). It held a wide slot through the 08:42Z kill (9.78), beside t269's test
build. The 01:40Z kill (9.53) had no coverage build, and 12 to 19 of its rustc have no line: a killed holder writes none.

**DECIDED.**

- **The lever.** A coverage build of 10 or more crates takes both wide slots and runs at `-j 10` (GUESS knobs, from 0.24-0.29 GiB a
  concurrent rustc). Priced worst sum: the 4.5 GiB base under the bursts + 2.9 + the small lane's 1.42 = 8.8 GiB. Filed as 470 T48,
  since this measurement changes no source; a killed holder's missing line as T49, the script as a `measure` subcommand as T50.
- **The slot count stays at 2 wide and 1 small.** Every other wide kind's 90th percentile fits 2.0 GiB, and two are CPU-limited
  (461 T249). Without a coverage build the highest sample with its holders recorded is 8.60 GiB.
- **`slot.rs`'s budget is restated** on the measured base: 4.5 GiB under the bursts (T40's 2.48 floor, the tier runner's 1.6, and
  0.2-0.3 a tree), not 1.4 GiB of sessions. The base's next lever is 470 T43.
- **The builder count is not the lever** (as T40 found).

**Declined.**

- **Both wide slots for the coverage build with `-j` left at 22.** 4.5 + 5.23 + 1.42 = 11.2 GiB. The 12-01 19:27Z sample, with
  the coverage build the only wide holder, reached 9.74.
- **`-j 6` in one wide slot.** 10.3 GiB at the other kinds' maxima, 9.5 at their 90th percentiles.
- **One wide slot.** It halves compile throughput, and the coverage build alone still reaches 9.7.
- **A 1.69 GiB wide budget, which caps every wide build.** It makes every build pay for one kind.

**Reopens** if, after the lever lands, a rerun of `holders.py` shows the workspace build past 3.0 GiB, or a sample past 9.3 GiB
with none live.

## The build-slot line moves to 6.0; reading only builder-caused waits waits on a live holder census (470 T65, decided by its builder, 2026-12-02)

470 T62 gave each step down back on its own reading, but it barely moved the mean builder count (2.24 to 2.34). The reason is that
`SLOT_LINE` (3.0 wait minutes a tree-hour, a GUESS from 461 T244) sits under the floor's own reading. With 2 pool trees held, the
median reading was 3.9, over the line in 54% of 615 samples; with 3 trees it was 5.2. The record is
`docs/records/measurements/2026-12-02/470-t65-slot-line/results.md` (its `replay.py`, `bycount.py`, `mem.py` and their `.out` files). It
replays 470 T62's rules over 2026-12-02 00:00-13:38Z (4,628 samples) for each option.

While builders waited, 37% of the waiting was on slots held by the correctness tier (20%), the lane (13%) and the coordinator's
clone (5%). No step down frees those.

The mean stepped count for each option, from the recorded readings (in brackets, with the readings scaled to the replayed count):

| option | mean count |
|---|---|
| the line at 3.0 | 2.34 (2.33) |
| 3.9 | 2.42 (2.35) |
| builder-caused waits at 3.0 | 2.58 (2.58) |
| 5.2 | 2.69 (2.63) |
| an hour's falsifier | 2.71 (2.71) |
| **6.0** | **2.94 (2.80)** |
| builder-caused at 3.9 | 3.00 (2.78) |
| 6.7 | 3.07 (2.93) |
| no slot down | 3.46 (3.34) |

**DECIDED.**

- **`SLOT_LINE` goes to 6.0**: a builder waiting 10% of its time, where 3.0 meant 5%. It is still a GUESS knob. It sits just
  above the 3-tree median (5.2), so the slot reading no longer holds the count at the floor on waits a step cannot remove.
- **It is about the builder-caused line restated on all waits.** At 2 to 4 trees, other builders caused 0.49 to 0.59 of the
  reading, so 3.0 builder-caused is about 5 to 6 overall.
- **The down and the mirrored up both read the new line.** No other knob moves.
- **Memory is unchanged.** The compiles are bounded by the slots (2 wide, 1 small), priced at 8.8 GiB worst after 470 T48. A
  tree adds 0.2 to 0.3 GiB (470 T40). The memory downs are first in `Reason::ALL` and step the count whatever the slot line
  says; in the replay at 6.0 they fired 5 times (7 modeled), against 2.
- **Every sample past 9.3 GiB on 12-01..02 had the workspace coverage build live.** That is T48's lever.
- **Found: the count does not hold the trees.** At a stepped count of 2, the pool held 3.9 trees on the mean (6,793 samples,
  12-01..02), the most of any count. Filed as 470 T66.

**Declined.**

- **Builder-caused waits only, at 3.0 (2.58), or at 3.9 (3.00 static, 2.78 modeled).** The sampler would have to know who held
  the slots during each wait. A hold's `Phase` line is written at its end, so a hold still running at the sample is unseen (470
  T49's gap). A live `/proc/locks` census of the slot files would be a new reader of its own, and 6.0 prices as well.
- **The hour's falsifier as a rule (2.71).** It hunts: 39 steps in 13.6 h. And the step down held up on the record: the reading
  an hour after was lower for 8 of 11 slot steps (12-01..02).
- **No slot down (3.46).** It drops the one guard against the 12-01 21:27-21:57Z saturation, when the readings ran 24 to 48.
- **3.9 (2.42).** It is the floor's median, so the floor is still over it half the time.

**Reopens** if the falsifier's slot clause fires at 6.0 (a slot step whose reading an hour later is no lower), or if hand-ins a
clock hour at 3 or 4 builders are no better than at 2. Builder-caused waits come back when 470 T49's start marks land.
