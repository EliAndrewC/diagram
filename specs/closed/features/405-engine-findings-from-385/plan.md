# Plan - feature 405: the engine and record findings moved from 385

Spec: [`spec.md`](spec.md). Tasks: [`tasks.md`](tasks.md). One section per task, written at its start; the approach checklist
is `docs/approach-checklist.md`.

**Lands open**: T01, T02, T03, T04, T05, T06, T07, T08, T09, T10, T11, T12, T13, T14, T15, T16, T17, T18, T19, T20, T21, T22, T23, T24, T25, T26, T27, T28, T29, T30, T31, T151, T152, T153, T154

<!-- plan-archive: T12 to T13 moved to plan-done.md, 2026-12-28 (feature 375 FR-044) -->
### T106 Approach (checklist part A)

1. **The goal, in the world.** No two farms' wood sheds stand at one bearing off their houses: each household's shed takes its first seat - off the back wall or a flank - by the household's own roll, as its coop does.
2. **The constraints.** 0043 (GUESS there): the shed behind or beside the house, never the front yard, a ken off a house wall (D78). The coop's seats turned by the household's roll (feature 328). The knots step's gather with the 7 ft garden gap (T107, D83; T114's DEVIATION).
3. **Where each comes from.** R (0043) and O (the coop's roll, `_seats`).
4. **Do they describe the world here?** Yes: `_wood_shed` passes `_seats` a roll of zero, so every shed tries the back wall's west seat first; tried in batch 11 the roll knotted Sawada (measured 2026-10-21), and T107 has since landed the gather that knot waited on.
5. **The order.** `_seats`' woodpile list turned by `roll(SALT["woodpile"] + 0.5)` as the coop's by `roll(105.5)`; the flank seats brought back so D78 admits them; `_wood_shed` takes the household's roll; the claim; a unit test; Sawada and seeds 1-48.
6. **The exits.** (e) conform; if Sawada or a seed knots again, (b) measured before anything else. Seed 7 knotted (measured 2026-10-24, `make cohort N=48`): room was measured worse for this knot class (T107, 2026-10-22), so (a) - the gather given 0081's tail rule for a lane its tee strands (D133).
7. **The search smell.** None.
8. **The budget.** 45 min with its landing.
9. **Done, measured.** A unit test: two rolls give two first seats (red without the turn); Sawada's pool tests and seeds 1-48 with the pinned rows pass; `make cover-changed`; the landing cohort.
10. **Before moving a constant.** n/a - no constant moves in this task.
11. **Before fitting things into room.** n/a - nothing is fitted in this task.

### T106 Decisions

- **D132** `fixture_seats._seats` (woodpile): the four recorded seats - the back wall's two, the east and west flanks - are turned by `roll(SALT["woodpile"] + 0.5)`, the household's roll, as the coop's are by `roll(105.5)`; `_wood_shed` passes the household's `roll` where it passed zero. And the two flank seats stand with their front end no further forward than the front wall (`min(0.1 hh, hh/2 - w/2)`): at 0.1 hh a 24 ft shed's end stood 0.8 ft past it, so `shed_off_a_wall` (D78) refused both flanks on every farm and, with the kura behind, the turn changed nothing (measured 2026-10-24, the unit test on the 46 x 28 ft house). Rendering: GUESS, 0043's own (behind or beside the house, the side unattested), each household's side rolled because the page attests no preferred one; the flank's place along the wall UNRESEARCHED, as before.

- **D133** moved to T138 (it lands alone; T106 set down again by route (b) of ask:t106-sawada-knot, 2026-10-24).

### T106 Approach (re-answered 2026-10-24T23:04Z)

1. **The goal, in the world.** No two farms' wood sheds stand at one bearing off their houses: each household's shed takes its first seat - off the back wall or a flank - by its own roll, as its coop does; and the web the moved steadings leave keeps its knots gathered.
2. **The constraints.** 0043 (GUESS there): the shed behind or beside the house, never the front yard, a ken off a house wall (D78). The coop's seats turned by the household's roll (feature 328). 0081: ends within 25 ft joined at one point; a tail of under 40 ft beyond a crossing is cut. D83's two gaps.
3. **Where each comes from.** R (0043; 0081) and O (the coop's roll, `_seats`).
4. **Do they describe the world here?** Yes, measured 2026-10-24: the flank seats always stood 0.8 ft forward of the front wall, so D78 refused both (the unit test on the 46 x 28 ft house); and with the sheds turned, cohort seed 7 left two households' ways teed onto the connector 2.2 ft apart, every gather refused - the tee because it stranded a third way whose 34 ft tail ended on the leg it cut away (probes in a detached worktree, `make cohort N=1 SEED=7`).
5. **The order.** The seats turned and the flanks brought back (D132); the stranded tail cut back to its meeting where the tee is refused (D133); claims; unit tests; seeds 1-48 and the pinned rows.
6. **The exits.** (e) conform for the seats. For seed 7's knot, (a) the gather given 0081's tail rule (D133). Room (b) was not measured for this knot: T107's room probes (2026-10-22) measured the fence-gap knot, a different one; the page's own rule mends this one without moving a household.
7. **The search smell.** None: one more form asked where the tee alone is refused, bounded by the lanes ending on the leg it cuts.
8. **The budget.** 45 min with its landing; spent past it on seed 7's probe.
9. **Done, measured.** The unit tests (red without each change); seeds 1-48 and the pinned rows 54/54, measured 2026-10-24 (`make cohort N=48`); `make cover-changed`; the claims round; the landing cohort.
10. **Before moving a constant.** n/a - `_TAIL_CUT_FT` is new, the page's own 40 ft.
11. **Before fitting things into room.** n/a - nothing is fitted in this task.

<!-- plan-archive: T138 to T138 moved to plan-done.md, 2026-10-24 (feature 375 FR-044) -->
## T127 - the carried claims findings

### T127 Approach (checklist part A)

1. **The goal, in the world.** Every claim carried here by the claims gate says truly what its code decides and on what research, so the record's checks judge the maps against what the code really does.
2. **The constraints.** The claim vocabulary (a page cited where it states it; `GUESS <page>` where the page records the guess; a bare GUESS or UNRESEARCHED where no page speaks; DEVIATION where the code departs, recorded on the page); the carried findings' own words (`claims-carried.jsonl`, the index notes).
3. **Where each comes from.** The impl-drift rounds of 2026-10-22 (the record batch's wave, T119, T121); R for each page cited.
4. **Do they describe the world here?** Yes: 28 carried keys - 11 UNCLAIMED, 6 MISLABELED, 5 DRIFTED, 3 CANNOT-TELL, 2 NEEDS-RESEARCH, and 1 with no index row: the fillet bulge filed twice in two wordings (an UNCLAIMED duplicate of the bulge already counted).
5. **The order.** Round 1 - every UNCLAIMED and MISLABELED item whose code is right and label wrong: all 11 UNCLAIMED but one (`law.field_unreached`'s connector), the bulge duplicate with them, and 4 of the 6 MISLABELED - 14 claims written or relabeled. Round 2 - the code decisions, one at a time, each to follow the page unless measuring shows it cannot: the 2 MISLABELED clearances (`LANE_CLEARANCE`, `access.LANE_MIDDLE_CLEAR_FT`: 7 ft off a house corner where 0081 keeps a tread 3 ft off a wall - brought to the page's figure, or, if 0081's wall figure is found not to cover a corner, labeled GUESS), the connector's field reach (0081 §32), the 5 DRIFTED, 3 CANNOT-TELL and 2 NEEDS-RESEARCH.
6. **The exits.** (a) relabel only where the code is right and the label wrong - round 1; (b) code changes, each its own decision that follows the page - round 2; (c) a departure recorded as a DEVIATION only with its reason, where following the page is shown not to work - none planned.
7. **The search smell.** None.
8. **The budget.** Round 1: 30 min.
9. **Done, measured.** Round 1: `make claims-coverage` clean; no claim-label flag; every claim round 1 changed checked by impl-drift.
10. **Before moving a constant.** None moves.
11. **Before fitting things into room.** n/a.

### T127 Decisions

- **D113** Round 1 (claims only, no behavior changed): claims written for the 10 UNCLAIMED decisions round 1 takes (the connector's gate fold, a way reached only where walked to, the field reach asked on brook maps only, the paddy's edge tried first, a web run trimmed to what it serves, an end within 4 ft, a fouling segment cut out, a junction's bulge - its duplicate with it - and crossings only, the run-on's fixture pad) and 4 MISLABELED relabeled (a door end on 0081; the gap's middle on 0246 and the easiest way on 0081, the centering strength UNRESEARCHED; the 20 degree fray on 0081; the 12 ft dooryard reach a GUESS of 0246). Round 2 as Approach 5 names it. Rendering: as each claim is labeled.


<!-- plan-archive: T110 to T130 moved to plan-done.md, 2026-10-22 (feature 375 FR-044) -->

<!-- plan-archive: T129 to T129 moved to plan-done.md, 2026-10-22 (feature 375 FR-044) -->
<!-- plan-archive: T132 to T132 moved to plan-done.md, 2026-10-22 (feature 375 FR-044) -->
<!-- plan-archive: T131 to T131 moved to plan-done.md, 2026-10-22 (feature 375 FR-044) -->

<!-- plan-archive: T01 to T24 moved to plan-done.md, 2026-10-23 (feature 375 FR-044) -->

<!-- plan-archive: T133 to T133 moved to plan-done.md, 2026-10-23 (feature 375 FR-044) -->

<!-- plan-archive: T134 to T134 moved to plan-done.md, 2026-10-23 (feature 375 FR-044) -->
