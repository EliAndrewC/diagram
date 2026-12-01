# Tasks - feature 358, the dike pond and the polder corner, re-measured on today's engine (one re-roll wave)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (narrowed, FAITHFUL at round 2, 97a682ed69: FR-003, FR-006, FR-011, FR-012, SC-001 to SC-005, E2); `plan.md`
(FAITHFUL at round 4, a836c987b8, recorded 2692c64ffa: Phase 0, M1 to M3, PE1, PE2, D1 to D4, Phases 1 to 3, the creek-mouth fix,
Sizing); `research.md` (R3); the GM's words in `request.md`, "The GM's request".

**For every task below:**

- Nothing touches `rust/parked/` (the GM 2026-11-21, `docs/gm-rulings.md`). The live stages only, under `rust/phases/src/`.
- The research switch is open (`make switches`: research open, since 2026-11-26), so a research question is searched, not deferred.
- The tasks run in the plan's order, T00 first: the plan gate refuses every tick, T01's included, until `plan-review.json` holds
  a CLEAR verdict. Nothing in Phases 1 to 3, nor the creek-mouth fix, starts before R1 and R2 are committed and each item's outcome
  stands in the spec (T04 FAITHFUL; the plan, "Recorded where").
- A task whose condition T04 or T03 does not meet is not built. A `research: rendering` one closes with
  `make task-withdraw F=358 T=<id> WHY="<the R1 or R2 figure that closed it>"`.
- **The two `research: physical` branches are written below as filings, not as boxes** (Phase 1, and the creek-mouth fix where its
  cause is governed). Each is filed with `make task-add F=358 RESEARCH=physical`, and the filing adds its five boxes. Neither is
  left to memory: T04's hand-in files Phase 1's where T04 records FR-003 still there, and T07's withdrawal for a governed cause
  files the creek mouth's, each with a verify line that the filed box is in this file. Filings rather than boxes is the drafter's
  choice. `make task-withdraw` refuses a task with an open box under it, and a ticked physical task with an open box is red at the
  gate (`rust/gate/crates/task/src/research_boxes.rs`). So a physical box filed now could only be closed by hand if Phase 0 finds
  its item gone, as the plan's reading of the code suggests it may (a reading that closes nothing).
- The throwaway measurement test (T01) goes in `rust/phases/src/field/polder/tests.rs`. It is run with
  `make rust-test CRATE=rust/phases ONLY=<its name>` and removed before its task's hand-in. Each later run (T06, T07, the filings,
  T10) restores it from the source pasted whole into R1 and R2, then removes it again. Its `ink_classes` check reads the record the
  last redraw wrote (plan, "Running M1 to M3 again").

## Review history

Kept above the phases: `make task-add` appends a filed box at the end of this file (`task_add.rs`, `add_box`).

- 2026-12-01, round 1: CHANGES REQUIRED, 4 items (filings tied to hand-ins; T00 plan review first; SC-004 marked spec-wide now; T09 the one re-roll), applied.
- 2026-12-01, round 2: CHANGES REQUIRED, 1 item (Phase 3 withdrawal covers overhaul), applied.
- 2026-12-01, round 3: FAITHFUL.

## Phase 0: the re-measurement (FR-003, FR-006, SC-001)

## Before the first edit: the XIII baseline and the VI opening bookend (owed only if something builds)

## Phase 1: FR-003, owed only if T04 records an offset pond's bank or a drawn row failing M1's or M2's closing test

A least pond or a row on the parcel's line (PE1) starts nothing. Where T04 records FR-003 still there, T04's hand-in files this
task (see "For every task below", and T04's verify line), and its five boxes are worked before the builder is briefed:

```
make task-add F=358 RESEARCH=physical TITLE="FR-003 on Kuwabata (plan Phase 1): the dike pond's water and each mulberry row the parcel offset inward by the inset. Research first (FR-012): a research-pass on the inset, which the Decisions Recorded table classes guess and 0018's drawing page records as searched and silent; its finding or an UNRESEARCHED label recorded at its claim before the fix lands (SC-005). Then one builder, three jobs: (1) the red test in ponds.rs's own test module, a long parcel (say 200 by 60 ft) whose bank along every straight run is within 1 ft of the inset, failing on HEAD; (2) the fix where R1 places the cause, ponds::held and ponds::rounded for the water and landuse::shrunk for the rows, each the parcel offset inward by the inset (a polygon buffer), nothing under rust/parked/; (3) make map MAP=pool/hamlets/kuwabata, M1 and M2 run again from R1's pasted source and removed before the hand-in, and the water's share of each parcel recorded beside them, not judged (no target is stated). Its pool half is T09. Kuwabata's rebuild time, printed by make hamlet, recorded at the first build. American spellings, hyphens only. verify: make rust-test CRATE=rust/phases; one make quick after the whole diff is re-read for convention misses"
```

## Phase 2: FR-006, owed only if T04 records a toe still short and off the drain's line

## The creek-mouth fix (XIV), owed only if T03 reads a gap at a creek mouth

A defect found on the way, fixed in this work (XIV, the GM 2026-08-17: "fix it as part of that work"), not a third item of the
spec. Its own builder, apart from T06's (plan, the drafter's choice). The class turns on where R2's figures place the cause
(`spec-fidelity`, plan round 3). Where the cause is in the drawn end alone, T07 builds it as `research: rendering`. Where it is in a
value or course another claim governs (the drain's course, the stroke or cap drawing, the ring's place or width, or any other), T07
is withdrawn, and its withdrawal files this as a stated step (T07's verify line). The filing goes through FR-012's route first:

```
make task-add F=358 RESEARCH=physical TITLE="The creek-mouth fix on Kuwabata, its cause in a governed value or course as R2 places it (plan, the creek-mouth fix, step 1): FR-012's route first, a research-pass on the decision it changes, or an UNRESEARCHED label only where the root CLAUDE.md allows one. Then one builder, three jobs: (1) the red test in rust/phases/src/field/polder/tests.rs, a dike-pond block whose creek mouths on the drain reach its centerline by their drawn end within 0.1 ft, failing on HEAD; (2) the fix where R2 places the cause, so the drawn end reaches the ring's middle line as the claim at ditches says, nothing under rust/parked/; (3) make map MAP=pool/hamlets/kuwabata, M3 run again from R2's pasted source and removed before the hand-in, and in the same step the D4 render and the glyph-check of each fixed mouth at 7x on it, at 1 ft per px, its positions from R2, the snapshot's 2026-11-07 files named as not to be read. If this is the first build, Kuwabata's rebuild time, printed by make hamlet, recorded in research.md. Built before T09, its pool half. American spellings, hyphens only. verify: make rust-test CRATE=rust/phases; one make quick after the whole diff is re-read for convention misses"
```

**Where the fix would be an overhaul** (the one exception XIV allows), neither T07 nor the filing is built. It is deferred with R2's
measurement, its mechanism, its sketch and a named destination, and Phase 3 runs only if Phase 1 or T06 built.

- [ ] T08 Restate the claim at `field::polder::ditches` (`rust/phases/src/field/polder.rs`) to what is drawn, where T03 records a short creek mouth whose gap no reader sees (plan M3; XIV, 2.36.0)
      owed only where T03 reads no gap at a mouth R2 records short. Else `make task-withdraw F=358 T=T08 WHY="<T03's outcome>"`.
      one job: the claim's words only; the code is left alone. It moves no map, so it owes no re-roll and no review of what moved. `make done` covers it.
      research: rendering
      American spellings, hyphens only

## Phase 3: the wave's end (FR-011), owed only if Phase 1, T06, T07 or the governed creek-mouth filing built

If none of them built, no map moved and no re-roll is owed (FR-011, SC-003). T09 to T13 are each withdrawn with
`WHY="nothing built: <T04's and T03's outcome>"`, and only where T04 records both items closed and no creek-mouth fix was built:
T03 withdrawn (R2 records no short mouth) or reading no gap, or T07 withdrawn as an overhaul with its deferral recorded (R2's
measurement, mechanism, sketch and named destination), or the matching filing withdrawn with its own reason.

## Closing audit (constitution VI)

- [ ] T15 lane-63's tier review f99 (scope): T05 took R4 at 6619053eae ahead of T00's CLEAR and T04's gate. Before the first 358 build edit (T06 or T07), run git diff 6619053eae <the build's start commit> -- rust/phases l7r pool: if anything changed, take R4 again at the start commit; if nothing changed, say so beside R4's commit; if nothing builds, mark R4 a record no build used
      research: rendering
- [ ] T16 the tier review of batch lane-65: finding f102 (prose, left open by the fix-up b32cba53b8, stops: no; carried, 464 T124) - The restated claim at `field::polder::ditches` (rust/phases/src/field/polder.rs:577) says, as a general rule, that the rounded end of every creek mouth lands "within half a foot short of it or past it". That bound comes only from Kuwabata's five mouths (0.441 ft short to 0.326 ft past, R2 / measure/t01-kuwabata-output.txt rows #4-#8). The 80-block measurement cited in the same sentence only shows each end stays inside the ring's far edge, which is several feet away. The cause the claim gives ("where the warped lattice's line and the straight drain part") agrees with the code (`stations` up to `size + RING_FT - short`, placed by `Lattice::midway`), but no figure shows the lattice warp at the ring line stays under 0.5 ft on other blocks. A bound from one hamlet is stated as true of all dike-pond blocks without being measured there. Fix: limit the words to what was measured, e.g. "its rounded end reaches about that line, short of it or past it where the warped lattice's line and the straight drain part (on Kuwabata's drain, five mouths from 0.441 ft short to 0.326 ft past, ...)". Drop "within half a foot" as a general bound, or measure it over the rolled dike-pond blocks and cite that run.; the check: The fix-up did not answer f102. Its own Decisions line passes it over as "358's, not T627". The words f102 names are not on the fix-up's tree, but only because the eject 1dd2bfb8b2 reverted 5dc785bb31. At b32cba53b8, `field::polder::ditches` (rust/phases/src/field/polder.rs) still has the claim from before 358 ("reaches that line and no farther"), and no "within half a foot" bound is stated anywhere in rust/phases. So nothing wrong reaches main through this batch. But 358 T08 is still unticked (specs/358-found-feature280-settlement-reviews-measured-fixed/tasks.md:68), and its redo would restate the same claim. Carry f102 as a note on T08: the restated claim must keep Kuwabata's five mouths (0.441 ft short to 0.326 ft past, R2 / measure/t01-kuwabata-output.txt) as one hamlet's figures and must not state "within half a foot" as a general bound. The other choice is to measure the bound over the 80 rolled dike-pond blocks and cite that run.
      research: rendering
- [ ] T17 the tier review of batch lane-66: the fix-up 89400f3929's own finding f104 (redo, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - f103 asked for T16 to be closed in the same hand-in. The commit names T16 in its subject but does not touch specs/358-found-feature280-settlement-reviews-measured-fixed/tasks.md, and T16 is still `- [ ]` at tasks.md:85 on 89400f3929. That leaves an open task whose fix is already on the tree. Fix: close T16 (make tick / make done F=358 T=T16) with this commit as its answer, alongside T08's tick.
      research: rendering
