# 358-found-feature280-settlement-reviews-measured-fixed - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T00 The plan review the plan gate owes before any tick: `spec-fidelity` in its PLAN REVIEW mode on `request.md`, `spec.md` and `plan.md`
      `specs/358-*/` has no `plan-review.json`, and without it the plan gate (`rust/gate/crates/plan/src/plan/status.rs`, `plan-review-missing`) refuses every tick. The plan's four rounds were the general spec-review mode, which writes no such record. PE1, PE2 and the creek-mouth exception were each ruled in those rounds.
      one job: dispatch `spec-fidelity` in PLAN REVIEW mode on the three files; the reviewer records its JSON with `make plan-verdict F=358 FILE=<json> AS=spec-fidelity` (only the `spec-fidelity` subagent passes `AS=spec-fidelity`).
      before T01's tick, and before any other.
      research: rendering
      American spellings, hyphens only
      verify: DONE. spec-fidelity PLAN REVIEW CLEAR, recorded in plan-review.json
- [x] T01 Re-measure FR-003 and FR-006 on Kuwabata on today's engine (plan Phase 0: M1, M2, M3), recorded as R1 and R2 in research.md
      builder: KIND=measurement, MEASURES=3 (M1, M2, M3); three jobs: the throwaway test, its run, the record
      the test: rolls `pool/hamlets/kuwabata/kuwabata.spec.json` through `driver::roll` and reads `Rolled::polder` (`field::staged::PolderStage`), following 449 T427's method (`specs/449-rust-codebase/plan-done.md`). Before measuring, it checks that the roll's `ink_classes` equal `pool/hamlets/kuwabata/kuwabata.driver.json`'s (the record of 2026-11-28).
      M1 (FR-003, the bank): for each dike pond (`converted`'s parcels of kind `pond` and `fry`), the bank's width (parcel edge to water edge) at both ends of each side's straight run, from corner i's arc end `b` to corner i+1's arc start `a`, against the village's inset (`converted`'s third field). Each corner's rounding arc is excepted as drawn (E2). A side with no straight run is reported by name, not excepted (E2). Recorded: each pond's range and median against the inset, and each side's two figures, marked long or short by its parcel side's length.
      M2 (FR-003, the mulberry rows): for each crown, its distance from its parcel's nearest side against its row's offset (`(r + 0.5) * inset / rows`), each crown assigned to the row whose offset it is nearest. In a parcel where `ponds::pushed_in` refuses some row's offset, a crown within `0.1 ft` of the parcel's line is that refused row's. Recorded: each row's range and median against its offset, per side, long or short.
      PE1 (plan, "The least pond and the row on the parcel's line"): each pond `ponds::held(ring, inset)` refuses and each row `ponds::pushed_in(ring, offset)` refuses, asked with the inset and offsets the roll used. Each is counted, named and measured by M1's or M2's own measure, with its figures, and kept apart from the closing test (D2). The count is measured, not assumed.
      M3 (FR-006, the joints): every channel in `PolderStage::polder.ditches` whose first or last point lies within its own half width plus the drain's half width of the drain trunk's centerline (seg `drain`). For each, recorded: the gap to the drain's nearest end point; the distance to the drain's centerline; both strokes' drawn widths at the joint (the last segment `Svg::taper` draws, not `w_tail`); the channel's kind (`pond canal` or `drainage ditch`); the joint's position in the SVG's feet. The `outfall_join` is reported, not judged. Each column creek's mouth on the drain is judged by its drawn end, the course end plus its cap's half width, against the drain's centerline (PE2, D3).
      the closing tests, constants of the test labeled GUESS (D2, D3): FR-003 still there where an offset pond's bank or a drawn row is more than `1 ft` from its inset or offset on a straight run, PE1's ponds and rows excepted. FR-006 still there where a toe's (`w_toe`, `e_toe`) course end is more than `0.1 ft` from the drain's centerline and more than `0.1 ft` from the drain's end. A creek mouth whose drawn end falls short past `0.1 ft` is recorded in R2 by name, with its figures and position. It neither closes nor builds FR-006 (PE2).
      R1 holds M1, M2 and PE1, and R2 holds M3. Each carries the date, the commit and the test's source pasted whole. No outcome is presumed: the plan's reading that both defects are gone is an observation and closes nothing (plan, Summary).
      research: rendering (the measurement reads the drawing and asserts nothing about the world; plan, Sizing)
      American spellings, hyphens only
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (the step), no gate
- [x] T02 [P] `spec-cycle`: write plan exceptions PE1 and PE2 into spec.md's "Exceptions named for `spec-fidelity`", beside E2 (plan D1, Sizing)
      PE1's least pond as `spec-fidelity` ruled it in round 1, PE1's row on the parcel's line as ruled in round 2 (a narrowing), and PE2 (the column creeks' mouths on the drain judged by their drawn end) as ruled in round 1, each as the plan words its ruling. The amendment: FR-003's "Only each corner's rounding arc, as drawn, is excepted" otherwise forbids PE1.
      dispatched to `spec-cycle` with the clone, F=358, the amendment, and request.md's "The GM's request". It runs its own `spec-fidelity` rounds to FAITHFUL, each in spec.md's Review history.
      runs alongside T01. FAITHFUL before T04 starts, since T04's outcome rests on PE1 and PE2 (plan D1, the drafter's order).
      research: rendering
      American spellings, hyphens only
      verify: DONE. spec-cycle FAITHFUL at round 5 (d75f59657f)
- [x] T03 The creek mouths' reading (plan M3, D3), owed only if R2 records a creek mouth whose drawn end falls short of the drain's centerline past `0.1 ft`
      after T01's R2 is committed: render `resvg pool/hamlets/kuwabata/kuwabata.driver.svg pool/hamlets/kuwabata/kuwabata.png` (D4). In the same step, one `glyph-check` dispatch at 7x over every such mouth (the drafter's choice, the simpler route; a reader at fit zoom reading the gap counts the same).
      the dispatch names `pool/hamlets/kuwabata/kuwabata.png`, `kuwabata.driver.svg` and `kuwabata.driver.json` as the drawing under review, at 1 ft per px, with each mouth's position as R2 records it. It names the snapshot's `kuwabata.svg`, `kuwabata.json` and `kuwabata.html` as the 2026-11-07 drawing, not to be read (D4).
      the outcome, gap read or not, recorded in R2 beside each mouth's figures. A read gap is a defect fixed in this work (T07, or the governed filing). A gap no reader sees is not one: T08 restates the claim (XIV, 2.36.0).
      not owed where R2 records no such mouth: `make task-withdraw F=358 T=T03 WHY="R2: no creek mouth short past 0.1 ft"`
      research: rendering
      American spellings, hyphens only
      verify: DONE. landed in batch 358:T03+462:T628+462:T629: 358 T03: the creek mouths read - no gap at #4 or #7 (glyph-check at 7x), recorded in R2; R1 and R2's figures labeled; 462 T628: make file-staged files the plan sections make task-add wrote beside the boxes filed; 462 T629: builder-checks and the staged hand-in lint the spec files the work touches - landed by the lane, batch lane-64
- [x] T04 `spec-cycle`: carry R1's and R2's outcomes into spec.md beside FR-003 and FR-006, each its dated re-measurement, its method and its outcome, closed or still there (SC-001; plan D1)
      after T01's hand-in and T02 FAITHFUL. FR-003 closes or builds on the offset ponds and the drawn rows alone, and FR-006 on the toes alone. PE1's ponds and rows and PE2's creek mouths neither close nor start a build.
      dispatched to `spec-cycle` with the clone, F=358, the amendment and request.md's "The GM's request", run to FAITHFUL.
      two jobs: the `spec-cycle` dispatch, and, where its outcome records FR-003 still there, the Phase 1 filing in its hand-in: the `make task-add F=358 RESEARCH=physical TITLE="FR-003 on Kuwabata (plan Phase 1): ..."` command under Phase 1, run whole as written there.
      GATE: no task below starts before T04 is FAITHFUL. T07, T08 and the governed filing also wait on T03 where it runs.
      research: rendering
      American spellings, hyphens only
      verify: DONE. spec-cycle FAITHFUL at round 5 (d75f59657f)
- [x] T05 Take the XIII baseline (R4) and the performance bookend's before figure on unmodified code, before the first edit of any build (Phase 1's filing, T06, T07 or the governed filing)
      owed only where T04 records FR-003 or FR-006 still there, or T03 reads a creek mouth's gap. Else `make task-withdraw F=358 T=T05 WHY="nothing builds: <T04's and T03's outcome>"`.
      in a detached worktree (`git worktree add --detach`) at the commit the builds start from: `make cohort FIELD=mulberry_dike_fishpond`, `make cohort FIELD=polder_grid`, `make seeds`, `make maps TIER=hamlets SCOPE=all`. The pass counts go in research.md as R4, with the date and the commit.
      `make work-budget` (`field.polder` and `waterward.polder` among its stages), its figures recorded in R4 as the bookend's before.
      three jobs: the baseline runs, the work budget, the record
      research: rendering (a run of the checks and their counts, no decision)
      American spellings, hyphens only
      verify: DONE. landed on main by another route (a hand push or the direct route) - ticked by the lane (lane-63), no gate
- [x] T06 Bring the polder ring's toe ON the drain's centerline in `field::polder::ditches` (`rust/phases/src/field/polder.rs`) on Kuwabata (plan Phase 2; FR-006's first route, taken over the taper as the simpler, the spec's choice) Withdrawn 2026-12-01: R2 and T04: FR-006 closed, every toe within 0.1 ft of the drain's line or end (0.000 ft)
      owed only where T04 records FR-006 still there. Else `make task-withdraw F=358 T=T06 WHY="R2: every toe within 0.1 ft of the drain's line or end"`.
      FR-012: the toe on the centerline is a drawing convention (Decisions Recorded), so no search is owed.
      one builder, three jobs:
      1. the red test in `rust/phases/src/field/polder/tests.rs`: a dike-pond block's ring whose toes end on the drain's centerline, failing on HEAD.
      2. the fix: `ditches` lays the toe's points to end on the drain's centerline. The rule is asked once, there (XIX). Nothing is added to `rust/phases/src/driver/polder.rs` or its `tests.rs` (974 lines); no function grows past 100 lines.
      3. `make map MAP=pool/hamlets/kuwabata`, then M3 run again from R2's pasted source (removed before the hand-in), as this half's check. In the same step after the redraw: `resvg pool/hamlets/kuwabata/kuwabata.driver.svg pool/hamlets/kuwabata/kuwabata.png` (D4), then the `glyph-check` of each toe's joint at 7x. Its dispatch names the PNG, `kuwabata.driver.svg` and `kuwabata.driver.json` at 1 ft per px, with each joint's position from M3's run, and the snapshot's 2026-11-07 files as not to be read. FR-006: it MUST NOT read the joint as a cap stuck on a pipe.
      if this is the first build, Kuwabata's rebuild time, printed by `make hamlet`, is recorded in research.md (plan, the single-artifact target).
      a creek mouth is not this task's (T07, T08). Its pool half is T09.
      research: rendering
      American spellings, hyphens only
      verify: `make rust-test CRATE=rust/phases`; one `make quick` after the whole diff is re-read for convention misses
- [x] T07 Bring each short creek mouth's drawn end to the ring's middle line on Kuwabata, where R2 places the cause in the drawn end alone (plan, the creek-mouth fix) Withdrawn 2026-12-01: T03: no gap read at creek mouths #4 or #7 (glyph-check at 7x, R2)
      owed only where T03 reads a gap, R2's figures place its cause in the drawn end alone, and the fix changes no value or course another claim governs. That fix owes no `research-pass`: an exception ruled legitimate by `spec-fidelity` (plan round 3). The mouth is drawn as the claim at `ditches` and 0019's `#creek-mouth-on-ring-canal` already say, and 0019 records that question searched.
      where R2 places the cause in a governed value or course, this task's withdrawal is two steps in one: first the `make task-add F=358 RESEARCH=physical TITLE="The creek-mouth fix on Kuwabata, ..."` command above, run whole as written there; then `make task-withdraw F=358 T=T07 WHY="<R2's cause>; filed as T<the filed id>"`. Where the fix would be an overhaul, this task is withdrawn (`make task-withdraw F=358 T=T07 WHY="<R2's cause>"`) and the deferral above takes its place. Not owed where T03 reads no gap: `make task-withdraw F=358 T=T07 WHY="T03: no gap read"`.
      one builder, three jobs:
      1. the red test in `rust/phases/src/field/polder/tests.rs`: a dike-pond block whose creek mouths on the drain reach its centerline by their drawn end, within `0.1 ft`, failing on HEAD.
      2. the fix where R2's figures place the cause, so that the drawn end reaches the ring's middle line as the claim at `ditches` says: the course half the creek's width short, its round cap reaching the line.
      3. `make map MAP=pool/hamlets/kuwabata`, then M3 run again from R2's pasted source (removed before the hand-in). In the same step: the D4 render and the `glyph-check` of each fixed mouth at 7x on it, at 1 ft per px, its positions from R2, the snapshot's 2026-11-07 files named as not to be read.
      if this is the first build, Kuwabata's rebuild time, printed by `make hamlet`, is recorded in research.md (plan, the single-artifact target).
      built before T09, its pool half.
      research: rendering
      American spellings, hyphens only
      verify: `make rust-test CRATE=rust/phases`; one `make quick` after the whole diff is re-read for convention misses
      verify (the withdrawal for a governed cause): an open box whose title starts "The creek-mouth fix on Kuwabata" is in `specs/358-found-feature280-settlement-reviews-measured-fixed/tasks.md`, with its five research boxes, before T07's box is withdrawn
- [x] T08 Restate the claim at `field::polder::ditches` (`rust/phases/src/field/polder.rs`) to what is drawn, where T03 records a short creek mouth whose gap no reader sees (plan M3; XIV, 2.36.0)
      owed only where T03 reads no gap at a mouth R2 records short. Else `make task-withdraw F=358 T=T08 WHY="<T03's outcome>"`.
      one job: the claim's words only; the code is left alone. It moves no map, so it owes no re-roll and no review of what moved. `make done` covers it.
      research: rendering
      American spellings, hyphens only
      verify: DONE. landed in batch T08+T15: 358 T08 T15 (r101 re-hand): the creek-mouth claim restated to what is drawn - landed by the lane, batch lane-66
- [x] T09 One re-roll of the pool hamlets with every built fix in, every build's pool half (plan Phase 3, step 1) Withdrawn 2026-12-01: Phase 3 is owed only if Phase 1, T06, T07 or the creek-mouth filing built; none did (FR-003, FR-006 closed by re-measurement, T06 and T07 withdrawn, T08 words only)
      `make maps TIER=hamlets SCOPE=all`, the one re-roll with the fixes in (T05's run of it is the baseline, on unmodified code). Then `make maps-moved`, expected to name Kuwabata alone (plan, Scale/Scope). Any other map it names is diagnosed before the hand-in.
      the pool gate (`make maps`, its pass) green; `make cohort FIELD=mulberry_dike_fishpond`, `make cohort FIELD=polder_grid` and `make seeds` hold R4's pass counts. Where a fix moves a seed's roll, the pass rate does not drop, and each newly failing seed is diagnosed in the closing notes (XIII).
      three jobs: the pool run and `make maps-moved`, the cohorts and seeds, the diagnosis
      research: rendering (a run of the pool and its checks, no decision)
      American spellings, hyphens only
- [x] T10 Re-measure each built item on Kuwabata after T09's re-roll (SC-002), recorded as R5 in research.md Withdrawn 2026-12-01: Phase 3 is owed only if Phase 1, T06, T07 or the creek-mouth filing built; none did (FR-003, FR-006 closed by re-measurement, T06 and T07 withdrawn, T08 words only)
      builder: KIND=measurement, MEASURES of the built items' measures (M1, M2, M3, at most 3)
      the throwaway test restored from R1's and R2's pasted source, its `ink_classes` check against the record T09's redraw wrote, then removed before the hand-in. M1 and M2 where Phase 1 built, M3 where T06 built. A fixed creek mouth's drawn end is recorded by PE2's test (plan, the drafter's choice). PE1's ponds and rows are excepted from the measure, named apart with their figures.
      R5 carries the date, the commit and each figure against its requirement's measure.
      research: rendering
      American spellings, hyphens only
- [x] T11 The reviews of what moved (FR-011, SC-003; plan D4): the `glyph-check` each redrawn element owes and a `settlement-review` of each pool hamlet the fixes moved Withdrawn 2026-12-01: Phase 3 is owed only if Phase 1, T06, T07 or the creek-mouth filing built; none did (FR-003, FR-006 closed by re-measurement, T06 and T07 withdrawn, T08 words only)
      in one step after T09's re-roll, the last redraw, so the roll cache's eviction cannot take the render: `resvg pool/hamlets/kuwabata/kuwabata.driver.svg pool/hamlets/kuwabata/kuwabata.png`. For the `before` side, main's `kuwabata.driver.svg` rendered with the same `resvg` command to a PNG outside the pool, with main's driver files named as the before drawing.
      the `glyph-check` each redrawn element owes, as `make verify`'s owed list detects it (`docs/reviews.md`), and a `settlement-review` of each moved pool hamlet (expected to be Kuwabata alone).
      each dispatch names `pool/hamlets/kuwabata/kuwabata.png`, `kuwabata.driver.svg` and `kuwabata.driver.json` as the drawing under review, at 1 ft per px (the driver record has no `meta.ftpx`), with each joint's position as R2 records it. It names the snapshot's `kuwabata.svg`, `kuwabata.json` and `kuwabata.html` as the 2026-11-07 drawing, not to be read.
      research: rendering
      American spellings, hyphens only
- [x] T12 The closing bookends and the outcome record (plan Phase 3, steps 4 and 5) Withdrawn 2026-12-01: Phase 3 is owed only if Phase 1, T06, T07 or the creek-mouth filing built; none did (FR-003, FR-006 closed by re-measurement, T06 and T07 withdrawn, T08 words only)
      XII: the rendered Kuwabata (T11's PNG) re-examined against R3, written in research.md. XIII: T09's pool run, cohorts and seeds read against R4, with zero new failures; the pool is not run again. `make work-budget`, the bookend's after figure; a stage rising past its budget is diagnosed in writing, with the number. `make done`.
      each item's outcome recorded in research.md beside R5.
      three jobs: XII, XIII with the work budget, `make done` with the record
      research: rendering (XII's re-examination reads the picture against R3 and decides nothing new)
      American spellings, hyphens only
- [x] T13 `spec-cycle`: carry each item's outcome and R5's figures into spec.md beside FR-003 and FR-006 (plan Phase 3, step 5; D1) Withdrawn 2026-12-01: Phase 3 is owed only if Phase 1, T06, T07 or the creek-mouth filing built; none did (FR-003, FR-006 closed by re-measurement, T06 and T07 withdrawn, T08 words only)
      after T12. Dispatched to `spec-cycle` with the clone, F=358, the amendment and request.md's "The GM's request", run to FAITHFUL.
      research: rendering
      American spellings, hyphens only
- [x] T14 Audit the bypass log (`make audit`; `docs/records/bypass-log.md`): read every entry added during this feature and state here whether each bypass of the reference gate was justified in retrospect; "no bypasses" if none
      owed whatever builds.
      research: rendering
      American spellings, hyphens only
      verify: DONE. docs/records/bypass-log.md has no entry during 358 (its last is 2026-11-28). The one gate bypass in the window was the session's direct route (MAIN_PUSH_OK, 2026-12-01 ~10:55Z, main 6619053eae..d53ebc2527, landing 358 T01, T05 and 462 T626 past lane-63's 89-minute stall, 462 T627): justified in retrospect under the GM's standing direct route; it carried T01's 11 unlabeled figures to main, cleared by T03 in lane-64
- [x] T15 lane-63's tier review f99 (scope): T05 took R4 at 6619053eae ahead of T00's CLEAR and T04's gate. Before the first 358 build edit (T06 or T07), run git diff 6619053eae <the build's start commit> -- rust/phases l7r pool: if anything changed, take R4 again at the start commit; if nothing changed, say so beside R4's commit; if nothing builds, mark R4 a record no build used
      research: rendering
      verify: DONE. landed in batch T08+T15: 358 T08 T15 (r101 re-hand): the creek-mouth claim restated to what is drawn - landed by the lane, batch lane-66
- [x] T16 the tier review of batch lane-65: finding f102 (prose, left open by the fix-up b32cba53b8, stops: no; carried, 464 T124) - The restated claim at `field::polder::ditches` (rust/phases/src/field/polder.rs:577) says, as a general rule, that the rounded end of every creek mouth lands "within half a foot short of it or past it". That bound comes only from Kuwabata's five mouths (0.441 ft short to 0.326 ft past, R2 / measure/t01-kuwabata-output.txt rows #4-#8). The 80-block measurement cited in the same sentence only shows each end stays inside the ring's far edge, which is several feet away. The cause the claim gives ("where the warped lattice's line and the straight drain part") agrees with the code (`stations` up to `size + RING_FT - short`, placed by `Lattice::midway`), but no figure shows the lattice warp at the ring line stays under 0.5 ft on other blocks. A bound from one hamlet is stated as true of all dike-pond blocks without being measured there. Fix: limit the words to what was measured, e.g. "its rounded end reaches about that line, short of it or past it where the warped lattice's line and the straight drain part (on Kuwabata's drain, five mouths from 0.441 ft short to 0.326 ft past, ...)". Drop "within half a foot" as a general bound, or measure it over the rolled dike-pond blocks and cite that run.; the check: The fix-up did not answer f102. Its own Decisions line passes it over as "358's, not T627". The words f102 names are not on the fix-up's tree, but only because the eject 1dd2bfb8b2 reverted 5dc785bb31. At b32cba53b8, `field::polder::ditches` (rust/phases/src/field/polder.rs) still has the claim from before 358 ("reaches that line and no farther"), and no "within half a foot" bound is stated anywhere in rust/phases. So nothing wrong reaches main through this batch. But 358 T08 is still unticked (specs/358-found-feature280-settlement-reviews-measured-fixed/tasks.md:68), and its redo would restate the same claim. Carry f102 as a note on T08: the restated claim must keep Kuwabata's five mouths (0.441 ft short to 0.326 ft past, R2 / measure/t01-kuwabata-output.txt) as one hamlet's figures and must not state "within half a foot" as a general bound. The other choice is to measure the bound over the 80 rolled dike-pond blocks and cite that run.
      research: rendering
      verify: DONE. f102 answered by r103 (89400f3929, on origin/main): the claim at polder.rs::ditches no longer states 'within half a foot' as a general bound; its claims re-check IN-STEP
- [x] T17 the tier review of batch lane-66: the fix-up 89400f3929's own finding f104 (redo, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - f103 asked for T16 to be closed in the same hand-in. The commit names T16 in its subject but does not touch specs/358-found-feature280-settlement-reviews-measured-fixed/tasks.md, and T16 is still `- [ ]` at tasks.md:85 on 89400f3929. That leaves an open task whose fix is already on the tree. Fix: close T16 (make tick / make done F=358 T=T16) with this commit as its answer, alongside T08's tick.
      research: rendering
      verify: DONE. f104 answered: T16 ticked against 89400f3929, the hand-in that answered it
