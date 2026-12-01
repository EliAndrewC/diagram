# Implementation Plan: Feature 358 - the dike pond and the polder corner, re-measured on today's engine (one re-roll wave)

**Branch**: none (main, in a session clone) | **Date**: 2026-12-01 | **Spec**: [`spec.md`](spec.md) (narrowed, FAITHFUL at round 2, 97a682ed69)

**Input**: Feature specification from `specs/358-found-feature280-settlement-reviews-measured-fixed/spec.md`; the GM's words in [`request.md`](request.md), "The GM's request".

## Summary

The spec asks for two live items, the dike pond's bank (FR-003) and the polder ring's corner (FR-006). Each is re-measured on today's engine first. If its defect is gone, it closes with that measurement and nothing is built. If its defect is still there, its sketch is built, after the research it rests on (FR-012). The wave ends in one pool re-roll and the reviews of what moved, or in no re-roll if nothing was built (FR-011). Every item that needs a parked stage stays held (the spec's Held section); this plan touches nothing under `rust/parked/` (the GM, 2026-11-21).

**Reading today's code suggests that both defects are gone.** This is the plan's observation from reading the code, NOT a measurement, and it closes nothing (FR-003, FR-006, SC-001):

- **FR-003.** The filed cause was the Python's `s_w = 1 - DIKEPOND_WATER_INSET / apo`, which shrinks the parcel toward its center. Today, `ponds::pushed_in` moves each side's line inward along its normal by the inset, and `ponds::rounded` draws the water from that ring (`rust/phases/src/field/ponds.rs`). Each mulberry row runs on `landuse::shrunk`, the same offset (`rust/phases/src/field/landuse.rs`, `grow`). Observed 2026-12-01, by reading both files whole.
- **FR-006.** On a dike-pond block, the ring's `e_toe` runs `canal[1]` to `canal[2]`, and the drain runs `canal[3]` to `canal[2]`, so the two share their end point. `w_toe` and the drain share `canal[3]`. Every trunk's width is at least the block's one creek width (`field::polder::ditches`, since 449 T427), so the e_toe and the drain are drawn at the same width at the corner (`rust/phases/src/field/polder.rs`, `ditches`; `rust/phases/src/driver/polder.rs`, `draw_channels`). Observed 2026-12-01, by reading `ditches`, `joins` and `draw_channels`.
- **Today's drawing is today's engine.** No commit has touched `rust/phases/src` since Kuwabata's record was written (2026-11-28). Observed 2026-12-01, method: `git log --since=2026-11-28T10:00 -- rust/phases/src`, empty.

So the plan opens with the measurement (Phase 0). The build phases (1 and 2) and the re-roll phase (3) are planned in full, and each runs only where Phase 0 finds its item still there.

## Phase 0: the re-measurement (FR-003, FR-006, SC-001)

One measurement task, one builder. It follows 449 T427's method ("Measured 2026-11-24 with a throwaway test reading each rolled stage ... removed before landing", `specs/449-rust-codebase/plan-done.md`): a throwaway test in `rust/phases` rolls Kuwabata's spec (`pool/hamlets/kuwabata/kuwabata.spec.json`) through `driver::roll`, then reads `Rolled::polder` (`field::staged::PolderStage`). It is run with `make rust-test CRATE=rust/phases ONLY=<its name>`, and removed before the hand-in.

**Reading the stage, not parsing the SVG, is the drafter's choice.** The driver's SVG carries no class tags, and the stage holds the points the SVG writes, each written at one decimal (`driver::svg::path`). Before measuring, the test checks that the roll's `ink_classes` equal Kuwabata's record of 2026-11-28, so the stage it reads is the map drawn.

### M1: FR-003, the bank (as the spec words it)

For each of Kuwabata's dike ponds (`converted`'s parcels of kind `pond` and `fry`):

- **The measure.** Measure the bank's width (parcel edge to water edge) along each side's straight run, against the village's inset (`converted`'s third field).
  - A side's straight run is the water's segment between two corners' rounding arcs: from corner i's arc end `b` to corner i+1's arc start `a`, among the three points a corner `rounded` samples (a merged pair's ring has more corners than four).
  - The run is straight and the parcel's side is straight, so the distance at the run's two ends is its least and its most. No sampling step is needed.
  - Each corner's rounding arc is excepted, as drawn (E2). A side with no straight run (its two arcs meeting) is reported by name, not excepted (E2).
- **Recorded:** each pond's range and median against the inset, and each side's two figures, marked long or short by its parcel side's length.
- **The closing test (FR-003):** "a side's bank more than `1 ft` (GUESS, a knob) from the inset" means still there.

### M2: FR-003, the mulberry rows (the spec's "the same for each mulberry row loop")

- **What is measured.** Today's rows are not drawn as loops. Each row is crowns stationed every 4.4 ft along an offset ring (`grow`: row r at `(r + 0.5) * inset / rows`), then thinned off the pond's water by `off_its_pond`. So M2 measures each crown, and that is the drafter's reading of "row loop":
  - its distance from its parcel's nearest side, set against its row's own offset;
  - each crown assigned to the row whose offset it is nearest.
- **Recorded:** each row's range and median against its offset, per side, long or short.
- **The same `1 ft` test** as M1.
- **A row drawn on the parcel's line** (`shrunk` falls back to the ring itself where `pushed_in` refuses) is reported by name.

### M3: FR-006, the joints (as the spec words it)

- **Which joints.** Every channel in `PolderStage::polder.ditches` whose first or last point lies within its own half width plus the drain's half width of the drain trunk's centerline (seg `drain`). Those are the strokes that touch it.
  - That takes in the ring's toes (`w_toe`, `e_toe`), the column creeks that open on the drain, and the `outfall_join`.
  - The `outfall_join` is reported but not judged: it is the drain's own run, in the drain's ink.
- **For each joint, record (the spec's measures):**
  - the gap between the two ends (the channel's end to the drain's nearest end point);
  - the distance from the channel's end to the drain's centerline (the filed "centerlines ... apart");
  - the drawn widths of both strokes at the joint: the width of the last segment `Svg::taper` draws, not `w_tail`, as `taper` draws each segment at its middle's width;
  - the channel's kind (`pond canal` or `drainage ditch`).
- **The closing test (FR-006): "ends short and off the drain's line".** A toe's course end is more than `0.1 ft` from the drain's centerline and more than `0.1 ft` from the drain's end. The `0.1 ft` is the drafter's choice, a GUESS, tied to the one decimal the SVG writes.
- **The creek mouths are judged by their drawn end** (plan decision D3). Their course stops half a width short of the ring's middle line on purpose, so that the round cap reaches the line and no farther: `ditches`, and 0019's drawing page, `#creek-mouth-on-ring-canal` ("Its end is drawn to the ring canal's middle line and no farther"). So a creek mouth "ends short" only where its course end plus its cap's half width stops more than `0.1 ft` short of the drain's centerline. This is **plan exception PE2**, named for `spec-fidelity`: FR-006 names "every joint where a pond canal ... meets the drain trunk", and its fix names the toe.

### The least pond: plan exception PE1, named for `spec-fidelity`

`ponds::rounded` does not offset every parcel. Where `held` refuses the offset (the bank asks more than the parcel holds, a side of the water would be under a tenth of the parcel's, or the water would fold over its bank), it draws the least pond: the parcel shrunk about its middle to a tenth (`LEAST_SHARE`; 0018's drawing page, `#least-pond`). The offset cannot be drawn there, by construction.

- **The test** (plan decision D2): a least pond counts as FR-003's defect only where its measured bank still varies past the spec's bound. M1 measures it as it measures every pond, along each straight run, and judges it by M1's own closing test: a side's bank more than `1 ft` (GUESS, a knob) from the inset. No other comparator is added, the simpler route and the drafter's choice.
- **A prediction from reading the code, NOT a measurement:** a least pond is drawn where the inset does not fit its parcel as an offset, so its bank is expected to stand off the inset on some side, and the least pond to fail. M1 decides it.
- M1 counts and names every least pond on Kuwabata separately, with its bank's figures. 449 found least ponds on rolled blocks ("three of 80 blocks (seeds 14, 51, 54)", T420) and reported Kuwabata "byte for byte" under the least pond's floor (`specs/449-rust-codebase/plan-done.md`), which gives no count of Kuwabata's least ponds; M1 takes it.
- A least pond that fails is handled under Phase 1, step 4.

### Recorded where (plan decision D1)

- Each re-measurement task's builder records its figures in `research.md`: R1 holds M1 and M2, R2 holds M3. Each carries the date, the commit, and the test's source pasted whole, since the test itself is removed.
- A `spec-cycle` dispatch then carries each item's outcome into `spec.md`, beside FR-003 and FR-006, as FR-003, FR-006 and SC-001 require. It is its own task line in tasks.md, after the measurement task (Sizing, below).

**Nothing in Phases 1 to 3 starts before R1 and R2 are committed and each item's outcome stands in the spec.**

## Plan decisions

The session's answers of 2026-12-01 to this plan's first draft. Each decision says which route was taken. Where the record is silent, the route is the algorithmically easier one, and its number a GUESS knob (root `CLAUDE.md`, Research, the GM 2026-10-25: whether a finding applies is "the record's and the reviewers' to rule, never the GM's").

| Id | Decision | Route taken | Its knob |
|---|---|---|---|
| D1 | Who writes the re-measurement into `spec.md` | Each re-measurement task's builder records its figures in `research.md`; a `spec-cycle` dispatch carries the outcome beside FR-003 and FR-006, as its own task line. The same holds for Phase 3's closing record. | none |
| D2 | PE1, the least pond | Judged under FR-003: a defect only where the measured bank still varies past the spec's bound, read as M1's own test (a side's bank more than `1 ft` from the inset), with no comparator added, the drafter's reading. | `1 ft`, GUESS, the spec's own bound |
| D3 | PE2, the creek mouths | Judged by the drawn end: the course end plus the cap's half width, against the drain's centerline. | `0.1 ft`, GUESS, M3's tolerance |
| D4 | The reviews' picture | Each review task renders the driver's SVG to the review PNG with `resvg <map>.driver.svg <map>.png` (for Kuwabata: `resvg pool/hamlets/kuwabata/kuwabata.driver.svg pool/hamlets/kuwabata/kuwabata.png`). A map drawing CONVENTION. It does not wait on 444 T42. | none |

- **D2, D3: where the knobs live.** The `1 ft` and the `0.1 ft` are constants of the throwaway measurement test, labeled GUESS there. That test is removed before its hand-in, so no claim in the code carries them. Their record is this table and R1/R2's pasted source; this plan does not say that `make tunables` lists them.
- **D4, the grounds.** `glyph-check` and `settlement-review` read a map's `.png` (`.claude/agents/glyph-check.md`, `settlement-review.md`; `rust/gate/crates/reviews/src/reviews/snapshot.rs`, `SUFFIXES`). Today's driver writes no hamlet `.png`; that gap is open as 444 T42, and Kuwabata's own reviews have been deferred since the port (`dev/deferred-reviews.jsonl`, `settlement-review--kuwabata`). `/usr/bin/resvg` is installed (observed 2026-12-01, `which resvg`).
- **D4, the order.** The gate's roll cache evicts a pool map's standing `.png` when it regenerates the map (`snapshot.rs`, its header). So the render is the review task's step after the last redraw of the map, just before the reviews.
- **D4, what lies beside it.** Kuwabata's folder also holds `kuwabata.svg`, an older drawing than `kuwabata.driver.svg` (dated 2026-11-07 against 2026-11-28; the two differ, observed 2026-12-01 with `cmp`). The review snapshot copies the unit's `.svg` beside its `.png` (`SUFFIXES`). The command is the session's as given; the review reads the PNG.

## Technical Context

**Language/Version**: Rust, the workspace's pinned toolchain (`rust/Cargo.toml`, `rust/Cargo.lock`). No Python: feature 449 deleted it.

**Primary Dependencies**: the `rust/phases` crate's live stages only:
- `field/ponds.rs` (`pushed_in`, `held`, `rounded`);
- `field/landuse.rs` (`convert`, `grow`, `shrunk`, `inset`);
- `field/polder.rs` (`ditches`, `joins`);
- `driver/polder.rs` (`draw_channels`) and `driver/svg.rs` (`line`, `taper`).

Nothing under `rust/parked/`.

**Storage**: the hamlet's `<name>.driver.svg` and `<name>.driver.json` beside its spec, written by `make hamlet` / `make map`; `research.md` for the measurements.

**Testing**:
- `make rust-test CRATE=rust/phases`: the measurement test (throwaway), and each fix's red-first test.
- `make cohort FIELD=mulberry_dike_fishpond` and `make cohort FIELD=polder_grid`: the driver's finished-map checks over rolled seeds (`driver/check.rs`), the regression bed (XIII). This is not FR-011's cohort re-roll, which the spec drops.
- `make seeds` and `make maps` for the pool; `make done` at the end.

**Target Platform**: the driver binary (`rust/phases/src/bin/hamlet.rs`) and its SVG.

**Project Type**: the hamlet engine (one crate's stages).

**Performance Goals**: none new. The work budget's stages `field.polder` and `waterward.polder` (`dev/work-budget.json`) hold their budgets.

**Constraints**:
- Every parked stage stays parked.
- Every placement rule is asked once, by its placer (XIX).
- A fix moves only what its item names.

**Scale/Scope**: one pool hamlet draws dike ponds and the polder ring. Kuwabata's record of 2026-11-28 holds `fish pond` 3, `fry pond` 19, `pond canal` 26 and `drainage ditch` 3 (observed 2026-12-01, method: `jq .ink_classes`). The other four pool hamlets draw neither: their records' `stages` hold no `waterward`, and their `ink_classes` hold no `fish pond`, `fry pond`, `mulberry dike` or `pond canal`, only `field pond` (all four) and `pond` (Inashiro, Mizuguchi), the comb's ponds (observed 2026-12-01, method: `jq '.ink_classes | keys'` on each `<name>.driver.json`). The code a fix touches is reached only from a dike-pond block or a polder: `pushed_in` and `rounded` are called outside `ponds.rs` only by `landuse.rs`, and `held` only by `field/polder/creeks.rs` (observed 2026-12-01, method: a grep of `rust/phases/src` for the three names).

**Single-artifact target** (constitution VI):
- **The reference.** Kuwabata (`make map MAP=pool/hamlets/kuwabata`, or `make hamlet SPEC=pool/hamlets/kuwabata/kuwabata.spec.json`). Its rebuild time is printed by `make hamlet` and recorded at the first build.
- **The pool half.** The other four pool hamlets (`make maps TIER=hamlets SCOPE=all`), with `make maps-moved` naming which drawings moved, and the two cohorts above as the regression bed.
- No engine knob is added. The `1 ft` (M1, M2, D2) and the `0.1 ft` (M3, D3) are GUESS knobs of the measurement, not of the engine (Plan decisions).

**Every step is two steps.** Each build phase below has its Kuwabata half and its pool half, as separate tasks.

## Performance bookends (constitution VI) - owed only if Phase 1 or 2 builds

| | counted work | notes |
|---|---|---|
| before | `make work-budget` (`field.polder`, `waterward.polder` among its stages) | on unmodified code, after Phase 0, before the first edit |
| after | the same command | before the hand-in of the last build |

A stage rising past its budget is diagnosed here in writing, with the number (feature 443's rules). A timing is evidence, never a gate (feature 427 T03).

## Constitution Check

*Before Phase 0, and re-checked after the design below.* If Phase 0 closes both items, no code ships, and X, XII's closing bookend, XIII and XIX have nothing to hold; VI holds for the measurement task.

- **I, II**: N/A - no UI in this repository (constitution 2.0.0).
- **III**: N/A - no pool content of a recurring kind.
- **IV, V**: N/A - no SOURCE block is touched.
- **VI**: PASS.
  - Each task lists its checks: `make rust-test CRATE=rust/phases`, `make done`, and the reviews a map's delta owes (`make verify`).
  - Each build has its two halves: Kuwabata, then the pool.
  - The closing reviews are FR-011's.
- **VII, VIII, IX**: N/A - no in-world content.
- **X**: PASS.
  - Each fix is red first. FR-003's test is a long parcel (say 200 by 60 ft) whose bank, measured along every straight run, is within `1 ft` of the inset. FR-006's test is a dike-pond block's ring whose toes end on the drain's centerline. Each fails on HEAD's code, if Phase 0 found the defect there.
  - Coverage holds at 100% over `rust/phases` (`make static`'s `rust cover`).
  - No proximity check is added inside the map (clause 15). The measurement is a test, not engine code.
  - Clause 12: no function is grown past 100 lines. `ditches` is the longest touched, and a toe fix changes its points, not its length.
  - Clause 13: `field/polder.rs` is 828 lines and `driver/polder.rs` 844; `driver/polder/tests.rs` is 974, so nothing is added to it (observed 2026-12-01, `wc -l`). A toe fix adds a few lines to `field/polder.rs` and none to `driver/polder.rs`. The red tests go in `field/polder/tests.rs` (287 lines) and in `ponds.rs`'s own test module (the file 277 lines); the throwaway measurement test goes in `field/polder/tests.rs` too. If a fix would take any file past 1,000, the split is planned before it lands.
- **XII**: PASS.
  - The opening bookend is `research.md` R3: the bank's width and the canal's mouth, against 0018 and 0019. Both elements are unchanged unless Phase 0 finds a defect.
  - Each decision a fix makes is in the spec's Decisions Recorded table already: the offset is geometry and the inset a guess; the toe on the centerline is a drawing convention.
  - The closing bookend, the rendered Kuwabata re-examined against R3, is Phase 3's last task, and owed only if something is built.
- **XIII**: PASS, owed only if something is built.
  - **The baseline:** before the first edit, on unmodified code in a detached worktree (`git worktree add --detach`), take `make cohort FIELD=mulberry_dike_fishpond`, `make cohort FIELD=polder_grid`, `make seeds` and `make maps TIER=hamlets SCOPE=all`. The pass counts are recorded in `research.md` R4.
  - Zero new failures at merge. A drawing that differs but passes every check and keeps every claim is not a regression (v2.35.0).
  - Where the fix moves a seed's roll, the pass rate must not drop, and each newly failing seed is diagnosed in the closing notes.
- **XIV**: PASS. The defects are this feature's. Anything found on the way is fixed, or filed with its visible effect. A held item is never fixed here.
- **XVI**: PASS. Each fix is its sketch and nothing past it. Each choice the plan makes is named as the drafter's, or as the session's answer (Plan decisions).
- **XIX**: PASS, owed only if something is built.
  - **FR-003:** the rule "the water is the parcel offset inward by the inset" is asked once, by the placer: `ponds::held`, the predicate `rounded` asks before it draws the water.
  - The rows' rule is asked by `landuse::shrunk`.
  - **FR-006:** the rule "a toe ends on the drain's centerline" is asked once, where `ditches` lays the toe's points.
  - No pass moves, cuts or drops what was placed. No finished-map check is added to the run.

No gate is DEFERRED; Complexity Tracking is empty.

## Phase 1: FR-003, built only if M1 or M2 finds the bank still thin

Steps 1 to 3 run only where an offset pond (one `held` lets through) or a mulberry row fails. A failing least pond alone starts no `research-pass` and no build (step 4).

1. **The research (FR-012), before the build.**
   - The fix rests on the inset, which the Decisions Recorded table classes guess. 0018's drawing page records it as a GUESS, searched and silent ("that one inset serves every parcel is this project's GUESS").
   - A `research-pass` is dispatched on it all the same, as FR-012 asks, with its five boxes (`research: physical`): the research pass, `source-reader`, recorded and cited, `quote-check`, and `source-applicability`.
   - The research switch is open (`make switches`: `research open`, since 2026-11-26).
2. **Kuwabata (reference).**
   - The red test first.
   - Then the fix where M1 or M2 placed the cause: in `ponds::held` and `ponds::rounded` for the water, and `landuse::shrunk` for the rows, each the parcel offset inward by the inset (a polygon buffer).
   - `make map MAP=pool/hamlets/kuwabata`. M1 and M2 are re-run (SC-002), and the water's share of each parcel is recorded beside them. No target is stated, so it is recorded, not judged.
   - Class: `research: physical` (how a pond sits in its parcel), at most three jobs: test, fix, redraw and re-measure.
3. **The pool half.**
   - `make maps TIER=hamlets SCOPE=all`. `make maps-moved` is expected to name Kuwabata alone (the callers, under Scale/Scope); any other map it names is diagnosed before the hand-in.
   - The two cohorts and `make seeds` must hold R4's pass counts.
4. **A least pond that fails D2's test is reported to the session, not built.** The sketch's fix is the offset by the inset, and `held` refuses it on a least pond by construction; a fix the entries do not sketch is out of scope (the spec's Out of scope). This is the drafter's choice, the same as Phase 2's for a creek mouth.

## Phase 2: FR-006, built only if M3 finds a toe still short and off the line

1. **The research (FR-012).** The toe on the centerline is classed a drawing convention, not a guess, so no search is owed. The class is `research: rendering`.
2. **Kuwabata (reference).**
   - The red test first.
   - Then `ditches` ends the toe ON the drain's centerline: the sketch's first route, taken over the taper as the simpler (the spec's choice).
   - `make map MAP=pool/hamlets/kuwabata`, and M3 is re-run (SC-002).
   - The `glyph-check` of the joint at 7x (FR-006) reads the PNG rendered by D4, after the redraw.
   - A creek mouth that fails PE2's test is reported to the session, not built: FR-006's fix names the toe, and a fix the entries do not sketch is out of scope (the spec's Out of scope).
3. **The pool half.** As in Phase 1's step 3.
   - If Phase 1 also built, the two halves are one pool run at the wave's end (Phase 3), not two.

## Phase 3: the wave's end (FR-011), owed only if Phase 1 or 2 built

1. **One re-roll of the pool hamlets** with every built fix in: `make maps TIER=hamlets SCOPE=all`.
   - `make maps-moved` names the maps whose drawings moved.
   - The pool gate (`make maps`, its pass) is green.
2. **The reviews of what moved:**
   - the `glyph-check` each redrawn element owes, detected by `make verify`'s owed list (`docs/reviews.md`; `owed/redrawn.rs`);
   - a `settlement-review` of each pool hamlet the fixes moved, which is expected to be Kuwabata alone.
   - Both read the PNG rendered by D4, after the re-roll, so the cache's eviction cannot take it.
3. **The closing bookends:**
   - XII: the rendered Kuwabata, against R3.
   - XIII: the baseline commands again, and zero new failures.
   - `make work-budget`.
   - `make done`.
4. **The closing record:** each item's outcome, and SC-002's figures, recorded by the builder in `research.md`, then carried beside FR-003 and FR-006 in the spec by a `spec-cycle` dispatch, its own task line (D1).

If neither item was built, Phase 3 is not run: no map moved, and no re-roll is owed (FR-011, SC-003).

## Sizing (for tasks.md)

- **Phase 0:** one builder, KIND measurement, three measures (M1, M2, M3), `research: rendering`. The measurement asserts nothing about the world; it reads the drawing.
- **The spec record (D1):** a `spec-cycle` dispatch, its own task line after Phase 0's hand-in, carrying R1's and R2's outcomes beside FR-003 and FR-006.
- **Phase 1:** a `research-pass` dispatch, then one builder of at most three jobs (`research: physical`, its five boxes), then the pool half (`research: rendering`: a run of the pool and its checks, no decision).
- **Phase 2:** one builder of at most three jobs (`research: rendering`), then the pool half (`research: rendering`).
- **Phase 3:** the re-roll and its reviews (`research: rendering`), then the closing bookends (`research: rendering`; XII's re-examination reads the picture against R3 and decides nothing new), then a `spec-cycle` dispatch for the closing record, its own task line (D1).

Each build task is cut so that no builder carries more than three jobs.

## Project Structure

### Documentation (this feature)

```text
specs/358-found-feature280-settlement-reviews-measured-fixed/
├── request.md              # the GM's words (never edited)
├── spec.md                 # FAITHFUL, round 2 (97a682ed69)
├── shakedown-baseline.md   # the landing pipeline's baseline (not this plan's)
├── plan.md                 # this file
├── research.md             # R3 the XII opening now; R1, R2 (Phase 0) and R4 (XIII) written by their tasks
└── tasks.md                # /speckit-tasks, after this plan's review is FAITHFUL
```

`data-model.md`, `contracts/` and `quickstart.md` are not written, the drafter's choice. There is no new data shape and no outside interface, and the quickstart is Phase 0's method. `setup-plan.sh` and the agent-context script are not run, since both write outside `specs/358-*`.

### Source Code (repository root) - touched only on the still-there branches

```text
rust/phases/src/field/
├── ponds.rs            # Phase 1: held / rounded, the water the parcel offset by the inset; its red test in its own test module
├── landuse.rs          # Phase 1: shrunk, each row the parcel offset by its share of the inset
├── polder.rs           # Phase 2: ditches, the toe ending on the drain's centerline
└── polder/tests.rs     # Phase 2's red test; Phase 0's throwaway test, removed before its hand-in
```

**Structure Decision**: the live stages under `rust/phases/src/field/` only, the ones that draw the two items today. Nothing under `rust/parked/`.

## Complexity Tracking

Empty - no Constitution Check gate is violated.

## Review history
