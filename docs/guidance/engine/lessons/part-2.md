# Method lessons from the diagram work - things not to repeat - part 2 of 3

Part 2 of [lessons.md](../lessons.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## 2026-08-27/28 (feature 133 T92): a gate that "hangs" is a serial roll ladder; and how the harness fights a long gate

**The shape.** The first unlocked `make done` in two days sat 25 minutes with ONE xdist worker at
100% and seven idle. Not a hang: `test_a_rolled_cohort_passes_the_whole_gate` rolled four seeds
SERIALLY (a coverage reason that only matters under the coverage floors), each seed with the driver's
re-roll ladder (up to five rolls of ~80 s when a farmhouse is stranded; the ladder is gone since feature 287, which
guarantees the reach where the web settles and builds every map once), while the rest of the suite
finished. Per-test durations (`make durations MARK=rolls_map N=40`) named it in one run - 1,329 s
against the next-slowest at 101 s. Reach for `durations` BEFORE bisecting seeds: the seed hunt
(24 seeds at 90 s each) burned 20 minutes to learn only that rolls take 65-101 s.

**What could not be measured.** `py-spy dump` cannot attach in this container - ptrace is refused
even as root - so a hot worker's stack is not available; /proc gives nothing useful for Python.
The measurement that works is the per-test duration table, or a per-seed roll with a wall clock.

**How the harness fights a long gate (measured, three ways).** (1) A foreground Bash call is
capped at 10 minutes whatever `timeout` is passed - the command is killed and its make with it,
so nothing is stamped. (2) A background Bash task running `make done` was killed by the harness
within seconds, twice (status "killed", no output) - do not rely on a background `make done` surviving.
(3) What works: launch the gate fully detached (`setsid --fork`; plain `setsid` does not fork outside a
process-group leader - `docs/process/efficiency-tooling.md`) and watch its log for the verdict lines. The run-log/verification stamp is written by make
at the end, so a killed wrapper leaves NO record: an empty record after a "run" means the run
never finished, not that it was green.

**The fix that was in scope.** The GM's ruling (T92): the gate must TERMINATE; failures become
expected failures for a separate session. So the cohort test rolls 4-wide at the gate (serial only
under `L7R_COV_FLOORS=1`, which the Makefile now exports under COV_FLOORS) and judges against a
pinned expected-failure set with `baseline_verdict`'s rule (outside the set = regression, clean
pinned seed = stale pin).

## 2026-08-28 (feature 137 T03): the lock hid that T31/T32 broke the tier - 18/24 to 2/24 in two tasks

The reference-hamlet period's lane passes (T31 `_touch_junctions`, T32 `_smooth_web`) made Inashiro
right and the TIER wrong: a 24-seed cohort passed 18 at the lock and 2 after T32, with
`houses_clear_of_lanes` on 13 seeds and `features_do_not_overlap` on 10. The doctrine written into
T31 - "a junction link crosses nothing, but it may brush a fence" at a 4 ft footprints-only
margin - was tuned on the one map, where every refused link was 29 ft long beside a garden; on the
tier those brushes are lanes inside a house's 40 ft clearance and over garden rects the matrix sizes
6 ft wide. Two lessons. (1) A pass tuned on one map is a hypothesis until the cohort has run - the
lock's accepted cost ("found at unlock") was two days of building on a broken web. (2) A margin
the GATE will not accept is not a margin the generator may use, whatever the picture on one map
says; the fix that works is to hold every link to the web's own fabric margin and route the
detour, never to relax the brush. The bisect that found this needed a CLEAN scratch clone: the
first attempt measured one tree four times because a copied-in instrumented file blocked every
checkout silently.


## 2026-08-28 (feature 134 T50): a REPAIR that cannot satisfy the CHECK it exists to satisfy, and a router whose lattice narrows every corridor

Three lane-web defects, all latent for a long time. The threshing-yard roll (T49) did not create any of
them - it moved geometry until each showed. That is the shape worth remembering: a placement change is a
FUZZER for every rule that was tuned on one arrangement of the same map.

**1. The repair's threshold and the check's threshold were different numbers, and nobody compared them.**
`lanes_bend_like_paths` fails ANY turn past 140 degrees. `_smooth_web`'s hairpin repair would only cut an
arm under `_ARM_FT` (40 ft). So the band between them - a hairpin whose arm is 40 ft or longer - was drawn,
failed, and could not be repaired by any pass. Tripwire seed 47 sat in that band with a 62 ft arm. Nothing
warned, because a check firing looks the same whether the repair declined or the repair was never able.
**Whenever you write a repair for a check, state both thresholds in one place and ask what lives between
them.** The fix was not to raise the cap: the cap was standing in for "do not destroy a lane doing real
work", so that got MEASURED instead (no farmhouse loses its way; the tip left behind still reaches
something by the check's own figures), and the cap became a bound on how much of the picture one cut may
change.

**2. A rule asked ONCE, at creation, by passes that all mutate afterwards.** `draw_web_lane` refuses to
draw a lane under `_WEB_MIN_FT` (30 ft), and then a trim, a hairpin cut and `_stop_at_network` each shorten
lanes with nothing re-asking. A 20.5 ft fragment shipped. **A validity rule enforced at construction is not
enforced at all in a pipeline that keeps editing the object** - it needs a sweep at the end, over what
actually ships.

**3. THE ROUTER'S PLANNING CLEARANCE IS NOT THE CLEARANCE YOU PASSED IT.** `_route` plans on a lattice and
uses `gap + cell * 0.71`, inflating by half a cell's diagonal so that "this cell is free" means every point
in it is clear. That is load-bearing and correct. But it is charged against the CORRIDOR, and it is
invisible at the call site: `gap=_TOUCH_GAP` (4 ft) with `cell=6.0` really demands **8.26 ft**, and
`gap=WEB_FABRIC_GAP` (7) with `cell=10.0` demands **14.1 ft**. Seed 27's only way out was a corridor about
7 ft wide, so both rungs reported NO ROUTE for a journey that plainly existed - and the caller's error
message says the piece could not be joined, never that it was the lattice that could not see the gap.
**When a router says no, check its effective clearance before believing the geometry.** At `cell=3.0` the
same 4 ft standard costs 6.13 ft and the ways round opened.

**And a candidate generator that only ever aims at the NEAREST point of a way writes off the whole way when
that point is the walled one.** Nine points further along seed 27's same lane were reachable. Sampling
along the way was the other half of the fix.

**How each was found: by MEASUREMENT on the map's own manifest, not by reading the code harder.** A grid
search over `wip/tw27.json`'s footprints, run at each rung's effective clearance, answered "is there a
corridor, and how wide" in one turn - after two turns of reasoning about the code had produced only
plausible guesses. When a placer or router refuses, probe the geometry it was given.

## Two test-cost levers that were measured and do NOT work (feature 158, 2026-08-29)

Both are the obvious next thing to reach for, and both are recorded here so the next session spends
the measurement once rather than the implementation twice.

**Shrinking a test's `plan.envelope` does not shrink its fan.** The 39-second
`test_the_fit_gives_a_saturated_best_aspect_the_full_search_it_was_denied` looked like the textbook
case for the GM's own *"reducing the size of the test fixture settlement"*. Taking the shared test
envelope from a 600 px square down through 400, 300, 200 and 150 leaves the drawn fan at **1,985
plots and an acreage error of 0.891 at every one of them**. The envelope is not what clamps a
saturated fan - the CANVAS is, and the canvas is derived from the household count (`canvas_for`,
`plan.py`). What actually costs the seconds is the PLOT COUNT, set by `plot_across` and `row_step`;
coarsening those from 46/(26,30) to 138/(78,90) took the fan to 257 plots and the test to about a
quarter of its time, with the branch under test and both assertions unchanged.

**`COVERAGE_CORE=sysmon` is SLOWER here than the C tracer.** Python 3.14 with coverage 7.15 and
line-only coverage (no `branch = true`) is precisely the configuration `sys.monitoring` was built
for, and the tracer looked like half the gate's cost. Measured on the same tree and the same
selection: **ctrace 16.2 s wall / 1 m 30 s CPU against sysmon 20.1 s / 1 m 59 s**, with the coverage
tables byte-identical. The premise was wrong too - the "coverage doubles the gate" reading came from
a baseline whose roll cache was cold; on a warm tree the tracer's share is small.


## A directory-prune tuple keyed on NAMES is a trap for any new top-level tree (feature 162, 2026-08-30)

`render_cache.engine_fingerprint()` and `gencache.engine_files()` both walk the repository and
decide what counts as ENGINE SOURCE by pruning directories BY NAME:

```python
dirnames[:] = sorted(d for d in dirnames if d not in ("pool", "wip", "tests", "__pycache__") ...)
```

Feature 162 added a second pool tree, `legacy-hand-authored-pool/`. It is not the string `pool`, so
without being added to both tuples its 18 frozen generators would have been collected as engine
modules and folded into every map's cache key. What that costs, in order of how long it takes to
notice: every live map's stamp goes stale at once, so the next render-sync regenerates the whole
pool for nothing; and thereafter any edit to a frozen exhibit invalidates every live map's cache -
precisely backwards, since the freeze exists so those files cost nothing. **Nothing would have gone
red.** Both outcomes look exactly like a cache working normally, and the synthetic engine tree in
`tests/pipeline/test_render_cache.py` cannot see a tree it does not build.

The fix is to prune `poolmaps.TREES` rather than a literal, so the list has one home. The general
shape: **when you add a top-level directory, grep for tuples of directory names before anything
else** - they are invisible to every test that builds its own fixture tree.

Note the companion trap points the OTHER WAY. `ci/delta.py`'s `_ENGINE_DIRS` also names `pool/`,
and there the legacy tree had to be ADDED, because that list answers a different question: not "is
this engine source" (a map generator is not) but "does a change here owe the paid gate". Two lists,
same literal, opposite corrections.

## "The record already covers it" is worth checking against what the check can actually SEE (feature 162)

`tests/test_villages.py`'s stale-render sweep ends in `assert checked` and its message says *"no
LIVE hamlet render to check"*. That message had not described the test's behavior since the
2026-08-16 freeze committed the exhibits' renders: a live map's `.svg`/`.png` are gitignored and
absent from a clean checkout, so **every render it actually checks is a FROZEN exhibit** - measured
2026-08-30, 8 of 8. Splitting the trees while it still walked the live pool alone would have taken
`checked` to zero and turned the assertion red.

Two things worth carrying forward. First, the assertion is the only reason this surfaced loudly; had
it merely `continue`d over an empty list, the split would have silently retired a guard against
exactly the kind of staleness it exists to catch, which is the "a check that never runs looks
exactly like a check that passes" failure in its purest form. Second, **the code and its own message
disagreed, and only counting the files on disk said which one was true** - reading the test would
have confirmed the wrong belief.

## Twelve lessons from the hamlet backlog, kept when its closed entries were deleted (the backlog audit, 2026-10-07)

Each was learned on an entry the audit found closed; the entry is gone (git history says what
closed it), the lesson is not.

**Measuring the wrong thing**
- **Clearance measured from a house CENTER counts the steading's own parts.** It read a ~1.5 ft pinch for a farmhouse
  standing alone in an empty field. Exclude the bundle's own house, yard and garden, as the pass under test does,
  before calling ground sealed (2b).
- **A density read on a self-measured extent cannot see a collapse.** The copse's density held while its area fell to
  half the rolled wood; read drawn / rolled, never a ratio whose denominator shrinks with the defect (the homestead woods).
- **Fixing where a feature may not go says nothing about whether any of it remains.** After a keep-out lands, measure
  what SURVIVED, not only the separation it was written for (the copse that collapsed to one tree).
- **A check whose join tolerance sits above the clearance that guarantees the gap welds a network the ink does not
  contain.** `_LANE_JOIN` 40 against `WEB_CLEARANCE` 28 counted four islands as one web; fixing only the constant turns
  maps red without connecting anything (the web one clearance short).
- **Clearance is not monotonic in the offset.** A board at the traffic optimum has ways on more than one side, so a seat
  ladder that stops at the first dip misses the pocket past it; enumerate every candidate before concluding no seat is
  better (the notice-board caption).

**Testing the wrong object**
- **Being stricter than your own gate is not the safe direction.** The woodland scan demanded the whole square plus
  16 px inside the kept window where the gate asked 70% of the bbox, and two of four hamlets shipped with no woodland. A
  placer judges a seat by the gate's own measure, with slack on the gate's side.
- **Test the geometry where it is final, after the last nudge.** The threshing yard's fit test read a reservation that
  `farmsteads()` later moved, so no fit-time test could catch its lap onto a paddy (seed 31).
- **Instrument the name the caller resolves.** Patching `seams.close_seams` did nothing because `comb.py` had done
  `from .seams import close_seams` at import (the flooded tint).
- **When a reconstruction and the engine disagree, stop reconstructing - print from inside the engine.** An env-gated
  dump answered in one run what three reconstructions had argued about (the caption attempts 8-13).

**Searching and rolling**
- **A satisficing bar above what the ground offers is a maximizer with extra steps** (the caption attempts 8-13).
- **A free predicate at the bottom of a search loop is invisible to a cumulative-time profile.** It costs nothing
  itself, but each rejection pays another search; measure it A/B with the rule forced true (the straggler router).
- **A position-seeded hash is right for a per-feature ATTRIBUTE and wrong for a per-household RATE.** Sampled at a
  near-uniform pitch along a row it aliases (one kura in 12 against three in ten); a rate wants a count, not a roll
  (the kura roll, now `rolling/lot.py`).

## Houses before lanes: what the reorder had to learn (feature 128, 2026-08-24)

The order is water, fields, drainage -> FARMHOUSES -> every lane, without exception (GM 2026-08-24: *"We are
reordering the procedural layout of the hamlet generation so that farmhouses are rendered after the fields and
water, but before any village lanes. That is what the feature is. Full stop."*). Don't re-open it with "this road
predates the settlement": a lane drawn before the houses registers a no-build corridor the placer then refuses seats
against, whatever the lane represents. The stages are in `docs/guidance/engine/placement.md`; what the reorder taught:

- **A stage that does two jobs cannot simply be reordered.** `stage_ways` both SEATED the cluster (a hard dependency
  of the homesteads) and DREW; it had to split into `stage_seat` and `stage_track` before it could move.
- **The obligation inverts with the order.** Lanes laid first were corridors the houses avoided; laid last, nothing
  stops a track being drawn through a farmstead, so each track is routed round the standing steadings
  (`_thread_the_fabric`) and clipped.
- **A route that STARTS inside the fabric cannot be routed out of it.** Endpoints derived from the predicted seat band
  sit inside the placed cloud once houses come first; `_cluster_gateway` measures the placed cloud instead.
- **The bearing has to know the houses are there.** Routing and clipping cannot rescue a connector aimed through the
  cluster (`_route` declines every connector at canvas span, and a clip can only SHORTEN a run), so the connector's
  bearing sweep ranks against the steadings - wet ground, then steadings, then crops (Mizuguchi proved it).
- **Proximity, not crossing, is the question about a farmstead.** A lane is drawn WITH A WIDTH; a connector that
  crossed nothing still overlapped a garden. `crosses_poly` is right for a paddy and wrong for a house.
- **A gap test must measure from BOTH shapes.** Measuring at the run's own vertices is blind to anything beside the
  middle of a long segment, and a connector's segments are hundreds of pixels long (`_crosses_fabric`).
- **The track comes BEFORE the appurtenances.** A well is not a farmhouse; threading a fabric that already held every
  wellhead put a connector 3.6 px from one. A well is dug where people already walk.
