# Performance: the two shapes this engine keeps growing - part 2 of 3

Part 2 of [performance.md](../performance.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## When a check is slow, INDEX it - do not coarsen it

The gate's cost is dominated by a handful of checks that ask a local question with a global scan.
Profile before guessing (`cProfile` around the retired `check_village.gate` on `tango.json`, the worst case - kept because the SHAPE of the finding outlived the battery):
2026-07-25 found `city_fan_heads_quilted` testing ~3,000 canal-side samples against EVERY plot
polygon and ditch (14M `seg_dist` calls, ~58% of a 17s city gate) and `structures_clear_of_dry_plots`
testing every structure against every dry plot (3.5M `segments_cross` calls). Both were fixed with
`GridIndex` (a uniform-grid spatial index in `l7r/diagram/overlap/matrix.py`): insert each feature
under the cells its influence bbox touches, query the cell, then run the SAME exact test on the few
candidates. Result: Tango 17.3s -> 2.9s, whole-pool gate 34.1s -> 11.8s, `make done` ~2min -> 77s,
with **byte-identical verdicts on all 695 manifests** (pool + regression corpus).

The rule that matters FOR A CHECK THAT VERIFIES A RULE (a gate test - not a placer; a placer may decide
differently and move maps, see "Maps may change for speed" above): **the index prunes, it never decides.** It is always
tempting to make a slow check cheap by making it coarser - testing a bounding polygon instead of the real features, sampling
fewer points, raising a tolerance. That trades correctness for speed and the loss is invisible until
a real defect slips through. Indexing costs ~15 lines and changes no verdict, so there is no reason
to reach for coarsening first. (Concretely: `structures_clear_of_trees` must test the recorded
CROWNS, not the stand outline, because placement drops crowns individually - an outline test would
fire on trees that were deliberately never drawn.)

Verify a check's optimization the same way: its verdicts on every input it judges before the change and after,
diffed. Anything but "none" means the optimization changed behavior.

### A `GridIndex` box is a COST, so clamp it - on insert AND on query

`GridIndex` allocates a dict entry per 120 px cell of the box it is handed, in both axes. That is
fine for anything on the map and catastrophic for anything that is not: a (since retired) negative fixture
planted a wall vertex at **9,000,000** on a
3,200 px canvas, so the moment `wall` became a SOLID in `OVERLAP_CLASS` and got stroked into quads,
so one feature asked for ~5.6 billion cells. The gate ate gigabytes of RAM and the GM had to kill it by
hand (2026-07-26). **Negative fixtures contain deliberately insane geometry - any new code that
consumes raw manifest coordinates will meet it.**

Two rules, and the second is the one that is easy to half-do:

1. **Clamp the index box to the canvas** (`meta.W`/`meta.H`, generously - a couple of canvases of
   slack). Clamping only shrinks, and a polygon's on-canvas part is always inside the clamped box, so
   no real overlap can be lost. Geometry wholly off the canvas is skipped; that is
   `city_geometry_within_canvas`'s business, not the overlap matrix's.
2. **Clamp the QUERY box too.** `near_rect` walks the cells of the box it is *given*. Clamping only
   the insert leaves the query iterating exactly the same billions of cells - which is precisely the
   half-fix that shipped first here and looked plausible for a whole turn.

`test_matrix_survives_geometry_far_off_the_canvas` is the guard, timed rather
than structural on purpose: the failure mode is unbounded work, and the correct-vs-broken margin is
a fraction of a second against effectively forever.

## Time is the goal, calls the measure (feature 435, 2026-10-27)

The GM: "timings are not a gate, but improving timings is the goal of any performance improvement ticket". Feature 417's speed lane cut a 40-household roll's calls 38-44% and its time 0-6% (an alternating best-of-3
A/B, measured 2026-10-27): much of it inlined helpers and wrote builtins out, which lowers the count and not the time. Plan
every speed change with `docs/process/performance-checklist.md`; read `make perf-ab` as evidence.

## The call counts are watched; the timing bands are information only (feature 427 T03, 2026-10-26)

**RETIRED - this section and the next record tooling that is gone.** The bookends, the bands, the profile and the review records
(`make perf`, `perf-report`, `perf-profile`, `perf-review`, `perf-explain`, `perf-confirm`, `perf-audit`, `perf-signoff`) counted
and timed the Python hamlet engine and were deleted with it (feature 444 T39); their names stayed in the Makefile's `.PHONY`, so
a call answered "Nothing to be done" with exit 0, and the push's `make perf-review` passed reading nothing until feature 449 T223
removed the names and the call. The Rust stages' counted work is `make work-budget` (a hamlet stage) and `make budget-sheets` (a
Mode A stage), against the budgets of feature 443. The text below is kept as the record of what the GM ruled and why.

Since feature 427 (the GM, 2026-10-26: "keep recording the timings, but completely stop using timings as a gate on anything
... the call counts themselves are the thing that we are gating on, because as you say, that is consistent") each snapshot also
records each stage's Python calls per seed and size, counted in a separate untimed pass (`perf_snapshot.count_calls`, about 1.09
times a plain roll, measured 2026-10-26), with the interpreter and library versions. The push compares a feature's
`-start` / `-end` counts (`tools/perf_calls.py`): an increase over 5% in a stage on a seed, or 2% in the total (GUESS lines, to be
tuned on the first landings that meet them), or a pair that cannot be compared (other versions, a `-start` with no counts),
refuses until the round arbiter accepts it - `make arbiter-ask SUBJECT=<NNN>-calls-<commit>`, which the refusal fills in. A
decrease needs nothing. `make perf-fanout` names the chains that grew.

What follows is the timing bands as they still print, for information: no rule acts on them.

## The three bands: information only (feature 129, 2026-08-25; a flag from feature 375 amendment 5 until feature 427)

The bands LABEL how much slower a pair looks and owe nothing. Each snapshot (`make perf LABEL=<NNN>-start|-end`, `SCALING=1` for the 10/20/40-household legs) records
each stage's wall and CPU seconds after an untimed warm-up roll, and the machine's load, free RAM and disk at its start and
end. A pair is compared in CPU seconds where both have them, wall seconds otherwise, PER ENVIRONMENT (a cross-environment
pair is refused, never displayed):

    band            TOTAL          ANY SEED     what it means
    1               > 5%           > 5%         printed with both snapshots' machine state, for information (a FLAG until feature 427)
    2               > 5%           > 10%        the same flag, a bigger increase
    3               > 10%          > 20%        the same flag, a bigger increase

Measured 2026-10-11 (specs/375-enforced-wave-process/research.md R4): CPU time stretches with load on this laptop as wall
time does, so a gate on either refused ordinary work; the trend in `make perf-report` - each snapshot's load and free RAM
beside its totals - is how a real slowdown is placed between two commits afterwards. The records below
(`perf-explain`, the subagent's `perf-confirm` / `perf-audit`, `perf-arbiter`, `perf-signoff`) are one file per event in
`.git/l7r-records/perf-log/`, bound to the end snapshot's commit and percentages, and stay available for an investigation.

**Why the subagent's commands prompt instead of checking.** Measured 2026-08-25: a subagent's shell
carries the SAME `CLAUDE_CODE_SESSION_ID`, `CLAUDE_PID` and parent as the main session's - nothing
distinguishes them. So `perf-confirm`/`perf-audit` print the GM's words ("if you are the main
session, you should not continue") and decline without `AS=perf-audit`; the declaration is
recorded, and what a self-grant costs is a false analysis written into a tracked file.

**Evidence is tiered, and tier 1 is free.** Every snapshot already carries a per-stage breakdown;
the report prints which stage grew and by how much, and that answers most band-1 and band-2
questions. When it cannot say WHICH FUNCTION, `make perf-profile SEED=n STAGE=s` runs cProfile on
that one stage of that one seed - measured at +225% on the real generation workload (27.4 s -> 89.0 s
on seed 4), which is why it is triggered, never always-on. The derived top-25 table (kilobytes) is
committed; the raw `.prof` stayed out of the repository (its gitignored directory dropped by 484 T12) and went to the profile-archive
repository `EliAndrewC/mapgen-perflogs` (the default; `PERF_ARCHIVE=` empty disables it), pushed with the
CodeBuild PAT through `scripts/git-askpass-token.sh`; a failed push degrades to a message.

**If the harness does not know the `perf-audit` agent type** (it loads `.claude/agents/` from
`/diagram` at session start, so a session that predates the file - or runs before it lands on main -
gets "Agent type 'perf-audit' not found"): launch a `general-purpose` agent and tell it to read and
follow `.claude/agents/perf-audit.md` as the `perf-audit` role. That is how feature 129's own
confirmation was produced on 2026-08-25. The record still says `declared: perf-audit`.

## The same shape, a third time: the ring itself (feature 145, 2026-08-28)

The rule at the top of this file - a per-candidate scan of geometry that does not change during the
scan - had been applied to WHICH polygons a lookup tests (the boxed prefilters, `PointGrid`,
`FabricIndex`) and not to the polygon once chosen: `point_in_poly` and `edge_dist` still walked every
edge of a 40-60-vertex outline for every one of ~135k scatter throws, and `FabricIndex.fouled`
walked every edge of the field envelope (a `big` entry, tested on every lookup) for each of 1.2M
router cells. That was 60% of the reference's hinterland stage and 70% of seed 25's whole roll. The
answer is `RingIndex` (`settlement/_geom/indexes.py`): the ring's own edges in a grid, so inside and
distance-to-edge touch only the edges near the point, with verdicts identical to the linear scan.
When you find a `point_in_poly(...)` or `edge_dist(...)` inside a loop over candidates, that is the
next one. Measured: seed 25's web 35.6 -> ~4 s; the cohort's four-seed total 128 -> 48 s.

A solver has the same shape in a different coat: `fit_field` carved the whole comb nine times per
aspect to bisect a multiplier whose first carve already predicted the answer, and kept carving at
aspects where the fan had saturated. Predict from the curve's own shape (acres ~ k^2), probe the
bracket's end once to detect saturation, and stop when the bracket is narrower than a plot row.
Seed 47's field: 39 carves -> 8.

## The third shape: the index that exists, beside the scan that does not use it (feature 218, 2026-09-08)

The GM asked whether a 7.3 s windbreak stage was *"doing some kind of overlap check every time we
place an individual tree"*, and proposed the fix in one sentence: *"Start by drawing the outline of
where the Windbreak Forest is going to be, and then we lay down all of the trees within that
outline"*. The profile agreed. `village_grove` tested each of 37,490 candidate clump positions against
every edge of every crop polygon and every watercourse segment, linearly, in pure Python - 7.19
million `seg_dist` calls, 77% of the stage, to keep 150 clumps - while `field_polys` was already an
`Indexed` registry with a spatial index the farmhouse placer queried, and `boxed_rings` /
`boxed_seg_hit` had answered exactly these questions for the ground-cover scatters since feature 145.
The marsh scatter was the same shape one level down: its watercourse test HAD a pre-boxed grid
(`wat_b`) and bypassed it for every mark carrying a mound pad - which is every tint circle and every
reed tuft - so `_watercourse_segs` was rebuilt, taper split and all, 20,964 times per roll (73% of the
hinterland stage). Shape one was cured in the scatters in 2026-08; the cure sat beside the code that
still had the disease.

What changed, and what each bought on the reference hamlet's seed 4 (real seconds, `make map
PROFILE=1`; the maps byte-identical after every step):

| stage | before | after | what |
|---|---|---|---|
| `stage_windbreak` | 7.27 | 0.50 | `GroveBlocks` (`homestead_parts/grove_blocks.py`): every keep-out of one grove fill indexed once; `Seats` files the clumps as they land |
| `stage_hinterland` | 8.09 | 2.60 | the marsh's watercourse grid per pad (the `mnd_g` treatment the crests already had) |
| | 2.60 | 2.42 | the scatters' urban halo indexed; the strip and trunk tests' `Footing` built once per pass; the parcel scan's crops boxed |
| | 2.42 | 1.27 | `KeepoutGrid`: EVERY keep-out of a scatter in ONE grid, one cell read per point instead of ten; `_crop_refuses` from a ring index; the crescent-pond registry read once |

**Rules learned, beyond "index it":**

- **An index that is built and not asked is the same as no index.** The marsh's grid was correct
  and unused on the hot path. When a `near=` or `idx=` parameter exists, grep every caller for the
  one that passes `None`.
- **One grid per scatter, not one per family.** Ten indexed families cost ten `near` calls and ten
  wrapper calls per point, most returning an empty cell - 1.33 million `near` calls on 134,877
  points. `KeepoutGrid` files rings, segments, rects and circles together, tagged, and a point loops
  once over what its cell holds. A family whose pad varies per query (a glyph's lean, a mark's mound
  pad) files its base and a slot, and the query passes the extras.
- **Exactness was kept here because it happened to be free - it is not a requirement.** Every conversion
  above kept the linear scan's own expression as the deciding test - down to the association of a float
  sum (`w / 2 + (2.0 + pad)`, not `(w / 2 + 2.0) + pad`) - and the pool regenerated byte-identical after
  each. The GM relaxed the requirement mid-feature (*"It is absolutely not required that the changes ...
  result in bite identical output"*) and later ruled it out as a constraint altogether (feature 297,
  "Maps may change for speed" above): a faster form that moves maps within the rules is preferred to an
  exact one that is slower.
- **What is left is the algorithm, not a scan.** After the conversions the hinterland's 1.27 s is
  the commons scatter's own work per throw - 866k `random.uniform` draws, a million outline tests,
  158k feather distances - in Python. The levers that change what a map draws are recorded
  in `specs/218-efficient-overlap-checks/research.md` R2 for the GM's decision, not taken.
