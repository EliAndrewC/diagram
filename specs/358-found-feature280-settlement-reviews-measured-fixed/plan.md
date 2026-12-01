# Implementation Plan: Feature 358 - the dike pond and the polder corner, re-measured on today's engine (one re-roll wave)

**Branch**: none (main, in a session clone) | **Date**: 2026-12-01 | **Spec**: [`spec.md`](spec.md) (narrowed, FAITHFUL at round 2, 97a682ed69)

**Input**: Feature specification from `specs/358-found-feature280-settlement-reviews-measured-fixed/spec.md`; the GM's words in [`request.md`](request.md), "The GM's request".

## Summary

The spec asks for two live items, the dike pond's bank (FR-003) and the polder ring's corner (FR-006). Each is re-measured on today's engine first. If its defect is gone, it closes with that measurement and nothing is built. If its defect is still there, its sketch is built, after the research it rests on (FR-012). The wave ends in one pool re-roll and the reviews of what moved, or in no re-roll if nothing was built (FR-011). Every item that needs a parked stage stays held (the spec's Held section); this plan touches nothing under `rust/parked/` (the GM, 2026-11-21).

**Reading today's code suggests that both defects are gone.** This is the plan's observation from reading the code, NOT a measurement, and it closes nothing (FR-003, FR-006, SC-001):

- **FR-003.** The filed cause was the Python's `s_w = 1 - DIKEPOND_WATER_INSET / apo`, which shrinks the parcel toward its center. Today, `ponds::pushed_in` moves each side's line inward along its normal by the inset, and `ponds::rounded` draws the water from that ring (`rust/phases/src/field/ponds.rs`). Each mulberry row runs on `landuse::shrunk`, the same offset (`rust/phases/src/field/landuse.rs`, `grow`). Observed 2026-12-01, by reading both files whole.
- **FR-006.** On a dike-pond block, the ring's `e_toe` runs `canal[1]` to `canal[2]`, and the drain runs `canal[3]` to `canal[2]`, so the two share their end point. `w_toe` and the drain share `canal[3]`. Every trunk's width is at least the block's one creek width (`field::polder::ditches`, since 449 T427), so the e_toe and the drain are drawn at the same width at the corner (`rust/phases/src/field/polder.rs`, `ditches`; `rust/phases/src/driver/polder.rs`, `draw_channels`). Observed 2026-12-01, by reading `ditches`, `joins` and `draw_channels`.
- **Today's drawing is today's engine.** No commit has touched `rust/phases/src` since Kuwabata's record was written (2026-11-28). Observed 2026-12-01, method: `git log --since=2026-11-28T10:00 -- rust/phases/src`, empty.

So the plan opens with the measurement (Phase 0). The build phases (1 and 2), the creek-mouth fix (XIV) and the re-roll phase (3) are planned in full, and each runs only where Phase 0 finds its item, or a creek mouth's gap read, still there.

## Phase 0: the re-measurement (FR-003, FR-006, SC-001)

One measurement task, one builder. It follows 449 T427's method ("Measured 2026-11-24 with a throwaway test reading each rolled stage ... removed before landing", `specs/449-rust-codebase/plan-done.md`): a throwaway test in `rust/phases` rolls Kuwabata's spec (`pool/hamlets/kuwabata/kuwabata.spec.json`) through `driver::roll`, then reads `Rolled::polder` (`field::staged::PolderStage`). It is run with `make rust-test CRATE=rust/phases ONLY=<its name>`, and removed before the hand-in.

**Reading the stage, not parsing the SVG, is the drafter's choice.** The driver's SVG carries no class tags, and the stage holds the points the SVG writes, each written at one decimal (`driver::svg::path`). Before measuring, the test checks that the roll's `ink_classes` equal Kuwabata's standing record (`kuwabata.driver.json`), so the stage it reads is the map drawn: in Phase 0 the record of 2026-11-28, and in each later run (below, "Running M1 to M3 again") the record the last redraw wrote.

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
- **A row drawn on the parcel's line** (`shrunk` falls back to the ring itself where `pushed_in` refuses) is measured and named with its figures, and excepted from the closing test as PE1 (below). Its crowns are kept apart from the drawn rows: in a parcel where `pushed_in` refuses some row's offset, a crown within `0.1 ft` (GUESS, the SVG's one decimal, as M3's) of the parcel's line is that refused row's, not assigned to the nearest drawn row, the drafter's choice.

### M3: FR-006, the joints (as the spec words it)

- **Which joints.** Every channel in `PolderStage::polder.ditches` whose first or last point lies within its own half width plus the drain's half width of the drain trunk's centerline (seg `drain`). Those are the strokes that touch it.
  - That takes in the ring's toes (`w_toe`, `e_toe`), the column creeks that open on the drain, and the `outfall_join`.
  - The `outfall_join` is reported but not judged: it is the drain's own run, in the drain's ink.
- **For each joint, record (the spec's measures):**
  - the gap between the two ends (the channel's end to the drain's nearest end point);
  - the distance from the channel's end to the drain's centerline (the filed "centerlines ... apart");
  - the drawn widths of both strokes at the joint: the width of the last segment `Svg::taper` draws, not `w_tail`, as `taper` draws each segment at its middle's width;
  - the channel's kind (`pond canal` or `drainage ditch`);
  - the joint's position (the channel's end, in the SVG's feet), so the `glyph-check` of the joint can find it (D4).
- **The closing test (FR-006): "ends short and off the drain's line".** A toe's course end is more than `0.1 ft` from the drain's centerline and more than `0.1 ft` from the drain's end. The `0.1 ft` is the drafter's choice, a GUESS, tied to the one decimal the SVG writes.
- **The column creeks' mouths on the drain are judged by their drawn end** (plan decision D3). Their course stops half a width short of the ring's middle line on purpose, so that the round cap reaches the line and no farther: `ditches` (`rust/phases/src/field/polder.rs`, the `short` it lays), and 0019's drawing page, `#creek-mouth-on-ring-canal` ("Its end is drawn to the ring canal's middle line and no farther"). So a creek mouth "ends short" only where its course end plus its cap's half width stops more than `0.1 ft` short of the drain's centerline. This is **plan exception PE2**, ruled legitimate by `spec-fidelity` (round 1), for the column creeks opening on the drain only: FR-006 names "every joint where a pond canal ... meets the drain trunk", and its fix names the toe.
- **What closes or builds FR-006.** The toes alone, by the closing test above. The creek mouths are judged by PE2's drawn end, and do not close or build FR-006.
- **A creek mouth whose drawn end falls short past `0.1 ft`** is recorded in R2, with its figures and its position. A difference from the claim at `ditches` is not by itself a defect (XIV, 2.36.0: "a gap no reader of the map would see" is not one). So whether it is one is read:
  - **The reading.** The `glyph-check` of each such mouth at 7x, on the drawing D4 names (today's `kuwabata.driver.svg` rendered, with the position R2 records), dispatched once R2 is committed. One check over every such mouth, at Phase 0's end, is the drafter's choice, the simpler route. A reader at fit zoom reading the gap counts the same. Its outcome, gap read or not, is recorded in R2 beside the mouth's figures.
  - **Where the gap is read, it is a defect,** and it is fixed in this work (XIV, the GM 2026-08-17: "fix it as part of that work"): its drawn end brought to the ring's middle line, per the claim at `ditches` (the course half the creek's width short, its round cap reaching the line), the fix made where R2's figures place the cause. It is built before Phase 3's one pool run ("The creek-mouth fix", below). It is deferred only if its fix is judged an overhaul, and then with the measurement, the mechanism, the sketch and a named destination.
  - **Where no reader sees it, it is not a defect:** the claim at `ditches` is restated to what is drawn, and the code is left alone. That moves no map.

### The least pond and the row on the parcel's line: plan exception PE1

`ponds::rounded` does not offset every parcel. Where `held` refuses the offset (the bank asks more than the parcel holds, a side of the water would be under a tenth of the parcel's, or the water would fold over its bank), it draws the least pond: the parcel shrunk about its middle to a tenth (`LEAST_SHARE`; 0018's drawing page, `#least-pond`). The offset cannot be drawn there, by construction.

PE1 has two halves, ruled legitimate by `spec-fidelity` in two rounds, each as an exception from the build:

- **The least pond, ruled in round 1.** The offset cannot be drawn where the bank is wider than the parcel or the water would fold over its bank, and on a sliver drawing it literally would bring back the water "thinner than the page's least pond" that 449 D8 recorded and fixed (`specs/449-rust-codebase/plan-done.md`).
- **The row on the parcel's line, ruled in round 2, as a narrowing.** `pushed_in` refuses only where the offset ring turns inside out or grows (`rust/phases/src/field/ponds.rs`, lines 69-73). There the parcel cannot hold that row's offset, so FR-003's buffer has no loop to draw either.

- **Which are excepted, and how the test knows them.** A least pond is a pond whose parcel `ponds::held(ring, inset)` refuses (`None`). A row drawn on the parcel's line is a row whose offset `ponds::pushed_in(ring, offset)` refuses (`None`), where `landuse::shrunk` falls back to the ring. The measurement test asks the same two calls on each parcel, with the inset and offsets the roll used.
- **Measured and named, not judged** (plan decision D2). M1 and M2 measure each of them as they measure every pond and row, along each straight run, and record it by name with its figures. Each is excepted from FR-003's closing test and from SC-002's measure as PE1.
- **FR-003 closes or builds on the offset ponds and the rows alone**: the ponds `held` lets through and the rows `pushed_in` draws. A least pond or a row on the parcel's line neither closes FR-003 nor starts its build.
- **The spec's words.** FR-003 says "Only each corner's rounding arc, as drawn, is excepted", which otherwise forbids PE1. So PE1 and PE2 are written into `spec.md` beside E2 by a `spec-cycle` task, which gets its own review (below, "Recorded where").
- **The count.** 449 found least ponds on rolled blocks ("three of 80 blocks (seeds 14, 51, 54)", T420) and reported Kuwabata "byte for byte" under the least pond's floor (`specs/449-rust-codebase/plan-done.md`), which gives no count of Kuwabata's least ponds. The claim at `eased` (`rust/phases/src/field/polder/creeks.rs`, "the banks held") says a block keeps its whole bend only where every parcel holds its bank "(Kuwabata's does)" (observed 2026-12-01, by reading the claim), so this branch may well be empty on Kuwabata. M1 counts and names them; the plan does not assume the count.

### Recorded where (plan decision D1)

- Each re-measurement task's builder records its figures in `research.md`: R1 holds M1 and M2, R2 holds M3. Each carries the date, the commit, and the test's source pasted whole, since the test itself is removed.
- **The exceptions into the spec.** A `spec-cycle` dispatch writes PE1 and PE2 into `spec.md` beside E2, as the rulings word them: PE1's least pond and PE2 as ruled in round 1, and PE1's row on the parcel's line as ruled in round 2 (above). It is its own task line in tasks.md and gets its own `spec-fidelity` review. It runs alongside Phase 0 and is FAITHFUL before the outcome below is carried in, since that outcome rests on PE1 and PE2: this order is the drafter's choice.
- A `spec-cycle` dispatch then carries each item's outcome into `spec.md`, beside FR-003 and FR-006, as FR-003, FR-006 and SC-001 require. It is its own task line in tasks.md, after the measurement task and the exceptions' task (Sizing, below).

**Nothing in Phases 1 to 3, nor the creek-mouth fix, starts before R1 and R2 are committed and each item's outcome stands in the spec.**

### Running M1 to M3 again (SC-002, and each build's Kuwabata check)

The measurement test is removed at Phase 0's hand-in, so each later run restores it from the source pasted whole into R1 and R2, as a throwaway test in `field/polder/tests.rs` again, runs it with `make rust-test CRATE=rust/phases ONLY=<its name>`, and removes it again before that task's hand-in. Its `ink_classes` check reads the record the last redraw wrote (above).

- **Each build's Kuwabata half** (Phase 1 step 2, Phase 2 step 2, the creek-mouth fix's step 2) runs it after its redraw, as that half's check. Those figures are not SC-002's.
- **SC-002's figures** come from the run after Phase 3's re-roll, as SC-002 says ("measured after the re-roll"). It runs on Kuwabata, the one pool hamlet the two items apply to (Scale/Scope), and its figures are recorded in `research.md` as R5, PE1's excepted ponds and rows named apart.

## Plan decisions

The session's answers of 2026-12-01 to this plan's first draft. Each decision says which route was taken. Where the record is silent, the route is the algorithmically easier one, and its number a GUESS knob (root `CLAUDE.md`, Research, the GM 2026-10-25: whether a finding applies is "the record's and the reviewers' to rule, never the GM's").

| Id | Decision | Route taken | Its knob |
|---|---|---|---|
| D1 | Who writes the re-measurement into `spec.md` | Each re-measurement task's builder records its figures in `research.md`; a `spec-cycle` dispatch carries the outcome beside FR-003 and FR-006, as its own task line. The same holds for Phase 3's closing record. | none |
| D2 | PE1, the least pond and the row on the parcel's line | Measured by M1's and M2's own measure, with no comparator added, and named with its figures; excepted from FR-003's closing test and SC-002's measure (`spec-fidelity`: the least pond in round 1, the row in round 2). FR-003 closes or builds on the offset ponds and the rows alone. | `1 ft`, GUESS, the spec's own bound, for the ponds and rows judged |
| D3 | PE2, the column creeks' mouths on the drain | Judged by the drawn end: the course end plus the cap's half width, against the drain's centerline. One still short is recorded in R2 and read by a `glyph-check` at 7x: a gap read is a defect, fixed in this work before Phase 3's pool run; a gap no reader sees is not, and the claim at `ditches` is restated (M3; XIV). | `0.1 ft`, GUESS, M3's tolerance |
| D4 | The reviews' picture | Each review task renders the driver's SVG to the review PNG with `resvg <map>.driver.svg <map>.png` (for Kuwabata: `resvg pool/hamlets/kuwabata/kuwabata.driver.svg pool/hamlets/kuwabata/kuwabata.png`), and the dispatch points the reviewers at the driver's SVG and record, the drawing the PNG is (below). A map drawing CONVENTION. It does not wait on 444 T42. | none |

- **D2, D3: where the knobs live.** The `1 ft` and the `0.1 ft` are constants of the throwaway measurement test, labeled GUESS there. That test is removed before its hand-in, so no claim in the code carries them. Their record is this table and R1/R2's pasted source; this plan does not say that `make tunables` lists them.
- **D4, the grounds.** `glyph-check` and `settlement-review` read a map's `.png` (`.claude/agents/glyph-check.md`, `settlement-review.md`; `rust/gate/crates/reviews/src/reviews/snapshot.rs`, `SUFFIXES`). Today's driver writes no hamlet `.png`; that gap is open as 444 T42, and Kuwabata's own reviews have been deferred since the port (`dev/deferred-reviews.jsonl`, `settlement-review--kuwabata`). `/usr/bin/resvg` is installed (observed 2026-12-01, `which resvg`).
- **D4, the order.** The gate's roll cache evicts a pool map's standing `.png` when it regenerates the map (`snapshot.rs`, its header). So the render is the review task's step after the last redraw of the map, just before the reviews.
- **D4, what lies beside it** (`spec-fidelity`, round 1). The review snapshot copies the unit's `.json`, `.svg`, `.png`, `.html` and `.notes.md` (`snapshot.rs`, `SUFFIXES`), never `<map>.driver.svg` or `<map>.driver.json`. Kuwabata's `kuwabata.svg`, `kuwabata.json` and `kuwabata.html` are an older drawing, dated 2026-11-07 against the driver files' 2026-11-28: the SVG's viewBox is `2198 1501 1320 1957` against the driver SVG's `1960.8 2046 2025.5 1743.1`, and the `.json` is a manifest of per-instance records with `meta.ftpx`, where `kuwabata.driver.json` holds a summary (`ink_classes`, `counts`, `stages`) with no `meta` (observed 2026-12-01, `ls -la`, `head`, `jq keys`). So a reviewer reading the snapshot's `.svg` or `.json` would measure the 2026-11-07 drawing, not the PNG.
- **D4, the drawing the reviewers read.** In the same step as the render, after the last redraw, each review's dispatch names, by their paths in the clone, `pool/hamlets/kuwabata/kuwabata.png` (the render), `kuwabata.driver.svg` and `kuwabata.driver.json` as the drawing under review, and names the snapshot's `kuwabata.svg`, `kuwabata.json` and `kuwabata.html` as the 2026-11-07 drawing, not to be read. Pointing the dispatch at the driver files, over overwriting the snapshot's files, is the drafter's choice: it writes no tracked pool file (the render is ignored, `.gitignore`'s `pool/*/*/*.png`), and the older `.json` is a different shape that the driver's record cannot stand in for.
  - **The scale.** `kuwabata.driver.json` has no `meta.ftpx`, so the dispatch states it: 1 ft per px. The driver SVG is drawn in feet (`driver::svg`, "`margin` feet round it") and its `width` equals its viewBox's width (2025.5, observed 2026-12-01), so `resvg`'s render is one px per foot.
  - **Finding the joint.** The driver SVG carries no class tags and its record holds no per-instance records, so the dispatch gives each joint's position as R2 records it (M3), the drafter's choice.
  - **The `before` side** (main): main's `kuwabata.png` is a render of 2026-11-04, older than both drawings (observed 2026-12-01, `ls -la` on the mirror; the file is ignored, `.gitignore`'s `pool/*/*/*.png`). So the review task renders main's `kuwabata.driver.svg` with the same `resvg` command to a PNG outside the pool, and the dispatch names it and main's driver files as the `before` drawing, the drafter's choice.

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
- **The pool half.** The other four pool hamlets (`make maps TIER=hamlets SCOPE=all`, run once, at Phase 3), with `make maps-moved` naming which drawings moved, and the two cohorts above as the regression bed.
- No engine knob is added. The `1 ft` (M1, M2, D2) and the `0.1 ft` (M3, D3) are GUESS knobs of the measurement, not of the engine (Plan decisions).

**Every step is two steps.** Each build phase below, and the creek-mouth fix, has its Kuwabata half and its pool half, as separate tasks. Each build's pool half is Phase 3's one pool run, so no pool run happens with one fix in while another is still to build (`spec-fidelity`, round 1; User Story 2). Where only one item builds, its pool half is Phase 3's run too, so the pool is run once in every case: the drafter's choice, the simpler route.

## Performance bookends (constitution VI) - owed only if Phase 1 or 2, or the creek-mouth fix, builds

| | counted work | notes |
|---|---|---|
| before | `make work-budget` (`field.polder`, `waterward.polder` among its stages) | on unmodified code, after Phase 0, before the first edit |
| after | the same command | before the hand-in of the last build |

A stage rising past its budget is diagnosed here in writing, with the number (feature 443's rules). A timing is evidence, never a gate (feature 427 T03).

## Constitution Check

*Before Phase 0, and re-checked after the design below.* If Phase 0 closes both items and no creek mouth's gap is read, no drawing moves (a restated claim at `ditches` at most), and X, XII's closing bookend, XIII and XIX have nothing to hold; VI holds for the measurement task.

- **I, II**: N/A - no UI in this repository (constitution 2.0.0).
- **III**: N/A - no pool content of a recurring kind.
- **IV, V**: N/A - no SOURCE block is touched.
- **VI**: PASS.
  - Each task lists its checks: `make rust-test CRATE=rust/phases`, `make done`, and the reviews a map's delta owes (`make verify`).
  - Each build has its two halves: Kuwabata, then the pool, the pool half run once for every build at Phase 3.
  - The closing reviews are FR-011's.
- **VII, VIII, IX**: N/A - no in-world content.
- **X**: PASS.
  - Each fix is red first. FR-003's test is a long parcel (say 200 by 60 ft) whose bank, measured along every straight run, is within `1 ft` of the inset. FR-006's test is a dike-pond block's ring whose toes end on the drain's centerline. The creek-mouth fix's test, if it builds, is a dike-pond block whose creek mouths on the drain reach its centerline by their drawn end. Each fails on HEAD's code, if Phase 0 found the defect there.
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
- **XIV**: PASS. The defects are this feature's. A defect found on the way is fixed in this work, deferred with its measurement, mechanism and sketch only if its fix would be an overhaul; a gap no reader sees is not a defect, and its claim is restated (2.36.0; the creek mouths, M3). A held item is never fixed here.
- **XVI**: PASS. Each fix is its sketch and nothing past it. Each choice the plan makes is named as the drafter's, or as the session's answer (Plan decisions).
- **XIX**: PASS, owed only if something is built.
  - **FR-003:** the rule "the water is the parcel offset inward by the inset" is asked once, by the placer: `ponds::held`, the predicate `rounded` asks before it draws the water.
  - The rows' rule is asked by `landuse::shrunk`.
  - **FR-006:** the rule "a toe ends on the drain's centerline" is asked once, where `ditches` lays the toe's points.
  - No pass moves, cuts or drops what was placed. No finished-map check is added to the run.

No gate is DEFERRED; Complexity Tracking is empty.

## Phase 1: FR-003, built only if M1 or M2 finds the bank still thin

Steps 1 to 3 run only where an offset pond (one `held` lets through) or a mulberry row that `pushed_in` draws fails M1's or M2's closing test. A least pond or a row on the parcel's line is excepted as PE1 and starts nothing.

1. **The research (FR-012), before the build.**
   - The fix rests on the inset, which the Decisions Recorded table classes guess. 0018's drawing page records it as a GUESS, searched and silent ("that one inset serves every parcel is this project's GUESS").
   - A `research-pass` is dispatched on it all the same, as FR-012 asks, with its five boxes (`research: physical`): the research pass, `source-reader`, recorded and cited, `quote-check`, and `source-applicability`.
   - The research switch is open (`make switches`: `research open`, since 2026-11-26).
2. **Kuwabata (reference).**
   - The red test first.
   - Then the fix where M1 or M2 placed the cause: in `ponds::held` and `ponds::rounded` for the water, and `landuse::shrunk` for the rows, each the parcel offset inward by the inset (a polygon buffer).
   - `make map MAP=pool/hamlets/kuwabata`. M1 and M2 are run again ("Running M1 to M3 again"), as this half's check, and the water's share of each parcel is recorded beside them. No target is stated, so it is recorded, not judged.
   - Class: `research: physical` (how a pond sits in its parcel), at most three jobs: test, fix, redraw and re-measure.
3. **The pool half** is Phase 3's one pool run, with its checks there.

## Phase 2: FR-006, built only if M3 finds a toe still short and off the line

1. **The research (FR-012).** The toe on the centerline is classed a drawing convention, not a guess, so no search is owed. The class is `research: rendering`.
2. **Kuwabata (reference).**
   - The red test first.
   - Then `ditches` ends the toe ON the drain's centerline: the sketch's first route, taken over the taper as the simpler (the spec's choice).
   - `make map MAP=pool/hamlets/kuwabata`, and M3 is run again ("Running M1 to M3 again"), as this half's check.
   - The `glyph-check` of the joint at 7x (FR-006) reads the drawing D4 names: the PNG rendered after the redraw, with `kuwabata.driver.svg` and `kuwabata.driver.json`, in the same step.
   - A creek mouth is not this phase's: one whose gap is read is fixed by "The creek-mouth fix" (below), and one no reader sees is left alone with its claim restated (M3).
3. **The pool half** is Phase 3's one pool run, with its checks there. If Phase 1 also built, Phase 1's pool half is that same run.

## The creek-mouth fix (XIV), built only if a short creek mouth's gap is read

Runs only where M3 records a creek mouth falling short past `0.1 ft` and its `glyph-check` (or a reader at fit zoom) reads the gap (M3). It is a defect found on the way, so it is fixed in this work (XIV), not a third item of the spec.

1. **The research, which turns on where R2's figures place the cause** (`spec-fidelity`, round 3, ruling on the two kinds of fix apart).
   - **A fix that only brings the drawn end to the recorded line**, changing no value or course another claim governs: no `research-pass` is dispatched, an exception ruled legitimate by `spec-fidelity` (round 3). The mouth is drawn as the claim at `ditches` and 0019's `#creek-mouth-on-ring-canal` already say, and 0019 records that question searched ("no page read says how a channel between ponds met a canal at the dike"), so nothing is deferred; FR-012 binds a still-there item's fix, and this fix is neither item's. `research: rendering`.
   - **A fix in a value or course another claim governs** (the drain's course, the stroke or cap drawing, the ring's place or width, or any other): the exception does not cover it, as it is a new decision. Before it is built, it goes through FR-012's route: a `research-pass`, or an `UNRESEARCHED` label only where the root `CLAUDE.md` allows one.
2. **Kuwabata (reference).**
   - The red test first: a dike-pond block whose creek mouths on the drain reach its centerline by their drawn end, within `0.1 ft`.
   - Then the fix where R2's figures place the cause (`ditches` lays the course half the creek's width short already, `polder.rs`, the `short` it lays, so the cause may lie elsewhere, in the drain's course or the stroke drawn), so that the drawn end reaches the ring's middle line, as the claim at `ditches` says. If that cause is a value or course another claim governs, the fix waits on step 1's FR-012 route.
   - `make map MAP=pool/hamlets/kuwabata`, M3 run again ("Running M1 to M3 again"), and the `glyph-check` of each fixed mouth at 7x on the drawing D4 names.
3. **The pool half** is Phase 3's one pool run, with whatever Phase 1 and Phase 2 built.

Its own builder, apart from Phase 2's, is the drafter's choice: it runs whether or not a toe builds, and Phase 2's builder holds three jobs already.

**Where the fix would be an overhaul** (the one exception XIV allows), it is not built here. It is deferred with R2's measurement, its mechanism, its sketch, and a named destination, and Phase 3 runs only if Phase 1 or 2 built.

**The restated claim** (where no reader sees the gap) edits the claim's words at `ditches` only. It moves no map, so it owes no re-roll and no review of what moved; `make done` covers it.

## Phase 3: the wave's end (FR-011), owed only if Phase 1 or 2, or the creek-mouth fix, built

1. **One re-roll of the pool hamlets** with every built fix in: `make maps TIER=hamlets SCOPE=all`. It is every build's pool half.
   - `make maps-moved` names the maps whose drawings moved. It is expected to name Kuwabata alone (the callers, under Scale/Scope); any other map it names is diagnosed before the hand-in.
   - The pool gate (`make maps`, its pass) is green.
   - The two cohorts and `make seeds` hold R4's pass counts.
2. **SC-002's measure:** M1 to M3 run again after the re-roll ("Running M1 to M3 again"), on each built item's measure, PE1's ponds and rows excepted, the figures recorded as R5. A fixed creek mouth's drawn end is recorded there too, by PE2's test, the drafter's choice.
3. **The reviews of what moved:**
   - the `glyph-check` each redrawn element owes, detected by `make verify`'s owed list (`docs/reviews.md`; `owed/redrawn.rs`);
   - a `settlement-review` of each pool hamlet the fixes moved, which is expected to be Kuwabata alone.
   - Both read the drawing D4 names, the render made in the same step after the re-roll (so the cache's eviction cannot take it), with the driver's SVG and record beside it.
4. **The closing bookends:**
   - XII: the rendered Kuwabata, against R3.
   - XIII: step 1's pool run, cohorts and seeds read against R4's baseline, and zero new failures. The pool is not run again.
   - `make work-budget`.
   - `make done`.
5. **The closing record:** each item's outcome, and SC-002's figures (R5), recorded by the builder in `research.md`, then carried beside FR-003 and FR-006 in the spec by a `spec-cycle` dispatch, its own task line (D1).

If neither item nor a creek mouth was built, Phase 3 is not run: no map moved, and no re-roll is owed (FR-011, SC-003).

## Sizing (for tasks.md)

- **Phase 0:** one builder, KIND measurement, three measures (M1, M2, M3), `research: rendering`. The measurement asserts nothing about the world; it reads the drawing.
- **The exceptions (PE1, PE2):** a `spec-cycle` dispatch, its own task line, alongside Phase 0, writing PE1 (its least pond as ruled in round 1, its row as ruled in round 2) and PE2 into `spec.md` beside E2; FAITHFUL before the spec record below.
- **The creek mouths' reading (M3):** only if R2 records a creek mouth short past `0.1 ft`, one `glyph-check` dispatch at 7x over every such mouth, on the D4 render, at Phase 0's end.
- **The spec record (D1):** a `spec-cycle` dispatch, its own task line after Phase 0's hand-in and the exceptions' task, carrying R1's and R2's outcomes beside FR-003 and FR-006.
- **Phase 1:** a `research-pass` dispatch, then one builder of at most three jobs (`research: physical`, its five boxes); its pool half is Phase 3's run.
- **Phase 2:** one builder of at most three jobs (`research: rendering`); its pool half is Phase 3's run.
- **The creek-mouth fix (XIV):** only if a short mouth's gap is read, one builder of at most three jobs (red test, the fix where R2 places its cause, redraw and M3 again with the mouth's `glyph-check`), before Phase 3. No `research-pass` (`research: rendering`) only where the fix brings the drawn end to the recorded line and changes nothing another claim governs; where R2 places the cause in a governed value or course, a `research-pass` dispatch first, or an `UNRESEARCHED` label only where the root `CLAUDE.md` allows one (step 1 of the fix); its pool half is Phase 3's run. Where no reader sees the gap, the restated claim at `ditches` is one job of its own (`research: rendering`), moving no map.
- **Phase 3:** owed if Phase 1, Phase 2 or the creek-mouth fix built. The one pool run and its checks, every build's pool half (`research: rendering`: a run of the pool and its checks, no decision), then SC-002's measure (`research: rendering`, R5), then the reviews of what moved (`research: rendering`), then the closing bookends (`research: rendering`; XII's re-examination reads the picture against R3 and decides nothing new), then a `spec-cycle` dispatch for the closing record, its own task line (D1).

Each build task is cut so that no builder carries more than three jobs.

## Project Structure

### Documentation (this feature)

```text
specs/358-found-feature280-settlement-reviews-measured-fixed/
├── request.md              # the GM's words (never edited)
├── spec.md                 # FAITHFUL, round 2 (97a682ed69)
├── shakedown-baseline.md   # the landing pipeline's baseline (not this plan's)
├── plan.md                 # this file
├── research.md             # R3 the XII opening now; R1, R2 (Phase 0), R4 (XIII) and R5 (SC-002) written by their tasks
└── tasks.md                # /speckit-tasks, after this plan's review is FAITHFUL
```

`data-model.md`, `contracts/` and `quickstart.md` are not written, the drafter's choice. There is no new data shape and no outside interface, and the quickstart is Phase 0's method. `setup-plan.sh` and the agent-context script are not run, since both write outside `specs/358-*`.

### Source Code (repository root) - touched only on the still-there branches

```text
rust/phases/src/field/
├── ponds.rs            # Phase 1: held / rounded, the water the parcel offset by the inset; its red test in its own test module
├── landuse.rs          # Phase 1: shrunk, each row the parcel offset by its share of the inset
├── polder.rs           # Phase 2: ditches, the toe ending on the drain's centerline; the creek-mouth fix (XIV) where its cause lies, if built, or its restated claim
└── polder/tests.rs     # Phase 2's red test and the creek-mouth fix's; Phase 0's throwaway test, removed before its hand-in
```

**Structure Decision**: the live stages under `rust/phases/src/field/` only, the ones that draw the two items today; the creek-mouth fix, if built, goes where R2 places its cause, in the live stages. Nothing under `rust/parked/`.

## Complexity Tracking

Empty - no Constitution Check gate is violated.

## Review history

- 2026-12-01, round 1: CHANGES REQUIRED, 4 items (PE1 and PE2 excepted, spec-cycled; reviewers read the driver drawing; M1-M3 restored after re-roll; one pool run per wave), applied.
- 2026-12-01, round 2: CHANGES REQUIRED, 2 items (PE1's row half ruled round 2; a read creek-mouth gap fixed here), applied.
- 2026-12-01, round 3: CHANGES REQUIRED, 2 items (research exception limited to end-only fix; mechanism restored to deferral wording), applied.
- 2026-12-01, round 4: FAITHFUL.

### T15 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T15 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T16 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T16 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>


### T17 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T17 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

