# Performance: the two shapes this engine keeps growing - part 1 of 3

Part 1 of [performance.md](../performance.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Maps may change for speed - an optimization is never held to identical output

The GM, 2026-09-30 (feature 297, `specs/297-placement-by-construction/request.md`, "Request (GM, 2026-09-30, verbatim)"): maps may change under these optimizations, and a guideline saying otherwise is struck and says the opposite. Earlier the same (feature 218, `specs/218-efficient-overlap-checks/request.md`, "Feature 218 - the GM's request, verbatim (2026-09-08)"), and he prefers changed output where it buys performance (feature 284). And again, 2026-10-18 (feature 387), `specs/387-scale-the-placement-loops/request.md`, "Amendment 1, continued - the GM, 2026-10-18 (verbatim, mid-turn)"

His words, 2026-09-30: *"it is perfectly acceptable for maps to change as a result of these optimizations. They do NOT need to remain
identical in output"*, and *"if anything in our project guidelines says that maps can't change when making optimizations then we should
strike it and say the opposite"*. 2026-10-18: *"anytime we are trying to make things faster, it's always okay for maps to change, so
long as the changes don't violate our research findings"*.

So a placer, a fill or a scatter may be rebuilt in a faster form that DECIDES differently - a coarser lattice, a
conservative raster of the blocked ground, candidates proposed from a region instead of refused one by one, a different
order of offering - and the maps move. What an optimization is held to is the RULES: every gate rule passes on the
regenerated pool, every household is seated, the forms, kinds and acreage bands hold, and each moved map is reviewed as
any changed map is. Byte-identity is a verification convenience where a change happens to preserve output, never a
requirement and never a reason to reject or withdraw a lever - and since 2026-11-18 not for speed work alone: no port or change
is held to identical output, so long as everything works (the GM, `specs/449-rust-codebase/request.md`, "2026-11-18, exactness again"; `docs/process/feature-work/part-2.md`, "A differing output is not a regression"). The one thing that is not coarsened is a CHECK that
VERIFIES a rule (a gate test): loosening it lets defects through, which is a different matter from a placer drawing a
lawful map differently (next sections).

## Time traded for memory, deliberately - read before speeding up a render or the tests (2026-10-04/05)

<!-- PROCESS: MEMORY_BOUGHT_WITH_TIME.slower_is_fine -->
<!-- PROCESS: MEMORY_BOUGHT_WITH_TIME.undoing_put_to_gm -->

The containers share a 10 GB cap, and several sessions run gates and renders at once; the GM chose, measured, to give up
some render and test time for memory (session `diagram-performance`, `specs/503-top-level-tidy/rulings-2026-10-04.md`, "Time traded for memory, deliberately - read before speeding up a render or the tests (2026-10-04)"). Each trade below is DELIBERATE. Undoing one buys its time back
and costs its memory back - put that cost to the GM, with this table, before taking it.

| trade (where it lives) | memory it buys | time it costs | the record |
|---|---|---|---|
| A picture renders at most 3 tiles at once (`raster.TILE_WORKERS`) | a 20-household render's peak ~970 -> ~540 MB | render 2.2 -> 3.2 s | specs/324-render-memory R2-R3 |
| The stitch child decodes one tile at a time (`raster._PICTURE_CHILD`) | the child 300 -> ~185 MB | none measured | specs/324 R2 |
| RETIRED (feature 449 T222): the post-landing render step ran at most 4 maps at once (`render_cache.RENDER_JOBS`); its Rust replacement, `make render-sync`, draws the maps one at a time in one driver, so there is no width to trade | its peak 1.73 -> 1.12 GB, p90 737 -> 434 MB | ~60 -> ~72 s, detached | specs/324 R1-R3 |
| Each tile renders only its part of the map (`raster.tile_doc`) | that render's peak ~540 -> ~370 MB | ~+0.3 s | specs/326-tile-clip R2, R4 |
| 6 test workers, not 10 (`XDIST_WORKERS`, the Makefile note) | a gate's peak ~4.5 -> ~3.1 GB | ~20% of the gate's time on a QUIET machine only; none under the sessions' usual load | the Makefile note at XDIST_WORKERS |

Measured with all three render trades in place (observed 2026-10-04/05, method: a 50 ms process-tree RSS sampler over
`make hamlet ARGS="--name MemTest --seed 4 --households 20 --out <dir>"`): the rendered hamlet peaked ~970 MB before
feature 324 and ~370 MB after feature 326, its render span ~2.2 s -> ~3.5 s. Levers measured and NOT taken, so they are
not re-derived: a finer tile grid (4 x 4 to 7 x 7 saved 10-20 MB more and every one broke the time bound; a grid change also
moves tiling's seam differences, specs/326 R2-R3); clipping whole lines only (byte-identical, ~130 MB instead of ~170 -
the GM chose trimming, which is visually but not byte-identical, specs/326 R4); choosing the worker count from the load
at launch (the GM: the load "can go from very low to very high very quickly", the Makefile note).

If render time is the ask: feature 327 already took the clip's no-memory saving - each line's extent parsed once per picture
(`raster.prepare_doc`), the clip's CPU ~0.9 -> ~0.12 s, the render span 3.55 -> 3.21 s - and found that a faster clip lets the
tiles start together and RAISES the peak unless the renders are capped; `raster.RESVG_SLOTS` (four resvg processes per
process) holds it level (374.6 -> 370.6 MB mean; specs/327-lean-site-fast-clip R3). Raising that cap is a time-for-memory trade
like the rows above. The next no-memory starting point is the stitch's JPEG encode of a 32-megapixel picture. The record site's
build holds its pages as UTF-8 since feature 327 (`site.SiteFiles`, the single page built as bytes): its peak 236 -> 165 MB, its
result 148 -> 84 MB.

## Shape one: a per-candidate scan of geometry that does not change during the scan

**The one performance bug this engine keeps growing, and how to find it.** Every slow gen ever
profiled here has had the same shape: *a per-candidate scan of geometry that does not change during
the scan*. Minami silently became a **45+ minute** grind that way when the paddy-well rule landed
(`_well_ground_clear` rebuilt all 927 drawn basins per candidate seat, ~133k seats). The 2026-08-03
sweep then found four more instances, all in code that looked perfectly reasonable: `on_crop`
re-deriving every plot's bbox per seat, the ground-cover scatters testing every field/block polygon
per scatter POINT, `_near_corridor` walking every corridor segment, `_in_blocked` visiting every
keep-out. Together they were over half of the pool's runtime. The cures, in order of preference:
hoist the invariant out of the loop; add a bbox prefilter (`boxed_polys`/`boxed_hit`); index it
(`PointGrid`, or `Indexed` where the registry is mutated as you go). Never coarsen - see "When a
check is slow, INDEX it" below. The second pass (2026-08-04) found four more of the same shape:
the well memo's own FINGERPRINT (now a `frozen_terrain` scope, which asserts the invariant instead
of guessing it), `_fits` measuring every standing building, the ground-cover keep-outs, and a city
gen testing each candidate against every label on the map.

**The rule it left: an overlap check within a map is performed in its efficient form** (the GM, 2026-09-08, feature 218: *"We will need to
take care to make sure that We do not have literally every item on the map checking for overlap with literally every other item. or
anything silly like that"*). Any test of a candidate against the features already on the map - a tree against the crops, a scatter
mark against the treads and the water, a parcel against the houses - builds the geometry that does not change during the scan into
an index ONCE (a bounding-box prefilter, a grid, a ring index, an outline of the blocked ground) and asks it for each candidate.

- It governs new code, and code a profile shows costing time.
- In a CHECK the index prunes and the exact test decides; a PLACER, fill or scatter may decide by a coarser, faster form.
- A plan that adds an overlap check says how it is indexed.
- No check and no review agent holds this, the GM having declined both for now; do not build one unasked. The later form he named:
  *"any code which involves overlaps or overlap checking gets reviewed by a subagent"* (`specs/218-efficient-overlap-checks/spec.md` D4).
- The case behind it: the windbreak tested 37,490 candidate clumps against every edge of every crop polygon, 7.2 million segment
  distances, 77% of a 7.3 s stage, and the marsh scatter rebuilt its list of watercourses for each point. Indexed, the two stages went
  from 15.4 s to under 2 s.

**The SECOND shape, found once the first was exhausted (2026-08-08): the same scan run again over
ground that has not changed.** Minami's dwelling `top_up` evaluated **511,519 candidate positions**
- effectively its whole runtime - and **64.6% of them were RE-visits of a seat an earlier pass had
already refused at the same tightness**, because the caller sweeps each caste's regions three times
over and again in `fill_exactly`, always on the same fixed 5x6 px lattice. `settlement.SeatMemo`
remembers refusals across calls: **21.0s -> 14.5s, and every manifest byte-identical**, because a
refusal only turns into a placement if an obstacle DISAPPEARS and nothing in a top-up phase removes
one. Three things about it are worth carrying to the next instance of this shape:

- **The memo ASSERTS the invariant instead of assuming it** (`sync()`), the same discipline
  `frozen_terrain` applies to the well memo. A registry that is rebound, truncated, or changed by
  anything but an append clears the memo - so a future gen that frees ground loses the SPEEDUP, not
  a hundred houses. That failure direction is the whole design.
- **Byte-identity is the oracle here, and it is a stronger one than the brief expected.** A memo
  that only skips work is output-preserving by construction, so any drift in a manifest is a
  soundness bug and not a judgment call - which is why this needed no `settlement-review` pass.
- **Measure the re-visit share PER GEN before wiring it in.** The same memo was fitted to Nagahara
  and Tango and made both SLOWER (9.56 -> 10.29s, 9.71 -> 10.19s): their re-visit shares are 3.1%
  and 0.0%, so every candidate paid the probe and almost none saved a test. Minami is the outlier
  because the Fox eight-temple doctrine leaves its packs unable to seat anything and its merchant
  target unmeetable. Below roughly a third re-visits, this is a pessimization.

Two levers deliberately NOT taken, so they are not re-derived: an `ok()`-level memo (that test is
pad-independent, so it is re-run once per pass) would spare 33,810 of the remaining 181,085
evaluations, but they are the CHEAPEST ones - and capping the unmeetable caste targets, which the
memo has already made nearly free. Both were measured, both are worth well under a second.

**And trust the A/B, not the profile's seconds.** cProfile charges its per-call overhead to
whatever has the most calls, which is exactly these tight inner loops - it valued the ground-cover
grid at 3-4s where the A/B measured 1.1s, and the well fingerprint at ~8s where the A/B measured
6.4s. Use the profile to find WHERE the time is; use `git stash` and two timed runs to find out
whether you actually saved any.

**If a gen ever "hangs", suspect that shape FIRST and profile before bisecting.** A timeout-based
bisect probe cannot distinguish "broken" from "slow", and one burned an hour here concluding an
innocent commit was the regression.

**And beware the CACHE you add to fix it** - two of the three staleness bugs in this file's history
came from the cure, not the disease (see `Indexed`, `_wgc_cache` and the comment in `_fits`). A
cache key built from lengths, record counts or object identity is a GUESS about content; `placed`
gets rebound to a filtered copy, and a field's `plot_polys` gets replaced with a same-length list,
and both guesses were wrong within a day. Prefer a registry that versions itself (`Indexed`), and
make sure the key is cheaper than the scan it guards - one fingerprint here cost more than the scan
it replaced.

**RETIRED - this paragraph and the next record a guard that is gone.** From 2026-08-03 until the Python engine was
deleted (feature 444 T39) the sweep ENFORCED a per-gen CPU budget (`GEN_TIME_BUDGETS` in the Python
`tests/test_villages.py`) so the next silent 45-minute-class regression failed loudly by name instead of
being waited out; `DIAGRAM_ALLOW_SLOW_GENS=1` overrode it, and a legitimately-outgrown map got a bigger
budget entry WITH its reason. Nothing times a gen now: the Rust stages' counted work is held to the budgets
of feature 443 by the push's ratchet, `make work-budget-review` (and measured by `make work-budget`,
`docs/generated/work-budget.md`). The text is kept as the record of the shape and its calibration. **Budgets are calibrated
against the GATE, not a solo run** - under `pytest -n auto` a gen's own CPU time inflates 2-4x
through cache contention, which is why each entry is ~4x its recorded solo measurement.

**A GEN'S CPU TIME INFLATES 2-4x INSIDE THE GATE, so budgets are calibrated against the GATE, never
a solo run** (`tests/test_villages.py` says this at the table; both halves of it were found the same day,
independently, by two sessions whose gates were slowing each other down). `process_time` is immune
to WAITING for a core but not to needing more cycles for the same work, and `-n auto` runs 22
workers here. Measured pairs, solo vs under-gate: hoshizora **12.4s / 35.7s**, kuwabata **16.8s /
36.4s**, enokida **19.9s / 31.9s**, kikuta **10.9s / 36.2s**, minami **~54s / 154.8s**. Which map
trips therefore depends on what else is on the box, so **diagnose before touching anything**: re-run
the named map ALONE (`make map MAP=pool/<tier>/<map>` with nothing else running; its `PROFILE=1` went with the Python engine). Far
under budget alone means contention, not a regression.

The resolution, and one dead end worth not re-walking:

- **What the guard does now:** each entry is ~4x its SOLO measurement (~1.5x its worst observed
  under-gate time), which still nets the class of bug this exists for - the motivating regression
  ran ~250x over budget, not 20% over. An optimization pass the guard's first run prompted (the
  `on_crop` bbox hoist, ground-cover prefilters, a well-siting `PointGrid`) roughly halved every
  heavy gen, so the budgets sit on faster code too.
- **Do NOT try to auto-calibrate** by timing a proxy workload in the worker and scaling by the
  inflation it reports. The proxy has to stall the way a gen does and no cheap loop does: a tight
  arithmetic loop is L1-resident (1.56x under a controlled 20-way load, but 1.0x during a real
  sweep in which minami inflated 2.9x), while a DRAM-striding walk is already latency-bound and does
  not inflate at all (0.95x). A point sample after the gen cannot represent contention during it
  either. Tried and reverted 2026-08-03.
- **The override must not silence the guard's own self-test.** `DIAGRAM_ALLOW_SLOW_GENS=1` is
  documented for whole-sweep use, and it used to silence the budget for
  `test_slow_gen_budget_fires_and_the_override_silences_it` as well - so the one test proving the
  guard has teeth failed exactly when a session followed the advice, making the escape hatch a
  guaranteed red gate. The test now clears the variable for itself. Any future env-driven escape
  hatch needs the same treatment.

## Shape one, found again in the lane router (feature 138, 2026-08-28)

The GM asked why a 16-household polder cost ~100 s when even an n-squared or n-cubed algorithm should not matter at that size (`specs/138-cold-gate-rolls/gm-request.md`, "2026-08-28, the direction"), and the profile agreed with the GM: not NP-hard, not
the field bisection the budget file blamed, but shape one - `ways._route` built its free lattice by
calling `clear_runs` once per cell (165,611 calls on seed 19), and each call re-derived every
polygon's bounds from its vertices and then measured the sample against every edge of every polygon
that survived (36 million `seg_dist`, 106 million `max`). `path_violations` compared every pair of
water crossings for the deck-length rule - on a polder whose parallel ditches give a connector
hundreds of crossings, 170 million `hypot`. Three other stages had the same disease at smaller size:
`fixture_clear_of_water` walked every watercourse segment for each of 17,407 notice-board probes;
`_clear_link` / `_clear_touch` rebuilt their prefilter 4,969 times on identical fabric.

The fix is the doctrine below applied literally: `hamletgen/clearance.py` files every polygon and line
by grid cell once (memoized on the inputs' identity while the same lists are passed around; entries
spanning more than 256 cells are tested by bounds rather than filed), `_route` derives its whole
lattice from one index, `pairs_within` buckets crossings by cells of the deck length, and
`_geom/water_index.py` files the watercourses once per settlement. All of it returns the SAME
verdicts - a superset of candidates measured with the same predicate - so every gate roll and every
live pool map came out byte-identical (the feature's sweep). Measured solo: the seed-19 polder
110 -> ~30 s, the reference hamlet 37 -> ~21 s. What remains is spread over `stage_homesteads`
(the bundle fit's `point_in_poly` on large polygons), `stage_hinterland` (scatter samples against
the commons outline) and, on comb hamlets, `fit_field`'s seven comb-carve rounds - each a few
seconds, none of them the router's shape, and the solver is left alone because a different
convergence draws a different map.
