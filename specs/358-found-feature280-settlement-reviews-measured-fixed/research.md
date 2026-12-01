# Research: Feature 358 - the dike pond and the polder corner

R1 (M1 and M2, the bank and the rows), R2 (M3, the joints), R4 (the XIII baseline) and R5 (SC-002, M1 to M3 after the
re-roll) are written by their tasks (`plan.md`, Phase 0, Phase 3 and the Constitution Check). R3 is the XII opening bookend, written with the plan.

## R3: the XII opening bookend (2026-12-01)

Neither element changes unless Phase 0 finds its defect still there. If it does, the fix draws the element as the record
already says it was; the fix adds no claim about the world.

### The dike pond's bank (FR-003)

- **What the record says it was.** 0018's drawing page, "Each pond is set in from its parcel's edge so that a parcel of the
  village's middling size holds the rolled share of water": "The planted bank fills the ring between the pond and the canal, and
  the mulberry rows and the pig sty on the bank follow its width. One inset holds for the whole village, measured on its parcel
  of median area ... that one inset serves every parcel is this project's GUESS"
  (`research/questions/0018-dike-ponds-fish-ponds-ringed-by-mulberry-dikes-sangji-yutang.drawing.html`).
- **What determines it in reality.** The village's split of water to dike (economy: fish against mulberry). The record gives
  no figure for a single pond and is silent on whether a bank was even. The one inset is the GUESS above.
- **Does the design match it.** An offset by one inset draws the same bank's width on every side (the claim at `ponds::held`,
  `rust/phases/src/field/ponds.rs`, "the same bank's width on every side of the pond", citing 0018's `#pond-set-parcel-s`). A
  shrink toward the center, the filed defect, does not.
- **The record's limits, kept.**
  - The corners are drawn rounded, a GUESS (`#pond-corners-rounded`), which E2 excepts from the measure.
  - The least pond is a fallback of the drawing (`#least-pond`): "Where the bank that the village's split asks for is more than
    a parcel holds, the water is still drawn, a tenth of the parcel across" (plan exception PE1, measured and named, excepted from FR-003's closing test).

### The ring canal's corner and the creek mouths (FR-006)

- **What the record says it was.** The ring canal round the inside foot of the dike, on the field side, is the claim at
  `field::polder::ditches` (`rust/phases/src/field/polder.rs`), citing 0019; 0019's drawing page itself says no source read
  names a canal at a dike's inside foot. On a dike-pond block the ring is "drawn no narrower than the block's creeks" (`#ring-canal-width-dike-pond`, a GUESS); and "A creek between
  ponds stops where it meets the ring canal. Its end is drawn to the ring canal's middle line and no farther, never across it
  onto the dike's foot. That is a GUESS, a fallback of this project's drawing" (`#creek-mouth-on-ring-canal`)
  (`research/questions/0019-polders-fields-diked-against-the-fluctuating-water-weitian-waju.drawing.html`).
- **What determines it in reality.** The dike and its gates: 0019 has water cross the dike only at gated sluices (as
  `rust/phases/src/driver/polder.rs` cites it, `sluice_channel`). The record does not say how the ring's trunks met at a corner.
- **Does the design match it.** A toe ending on the drain's centerline draws one continuous ring channel at the corner, which is
  the record's ring canal. The filed defect (the toe ending short of the drain and off its line, as 356 filed it) drew a joint no source describes. The toe on
  the centerline is a drawing convention (the spec's Decisions Recorded), not a claim about the world.

### Rejected

None. No design was dropped on its grounding.

## R4: the XIII baseline and the VI opening bookend (2026-12-01, T05)

Taken on unmodified code, before any build's first edit: the detached pool tree `diagram-backlog-t270` at develop's tip
`6619053eae` (staging's tip `6b56ebdb99` differs from it in no file under `rust/`, `l7r/` or `pool/`). T09 and the closing
read these counts with zero new failures.

| run | pass count |
|---|---|
| `make cohort FIELD=mulberry_dike_fishpond` | 48 of 48 seeds (1 to 48), 0 refused or broke a rule, 763 ms (observed 2026-12-01, method: the cohort run's own wall timer) |
| `make cohort FIELD=polder_grid` | 48 of 48 seeds (1 to 48), 0 refused or broke a rule, 147 ms (observed 2026-12-01, method: the cohort run's own wall timer) |
| `make seeds` | the known-failing pool empty (0 seeds); 200 fresh seeds of each of 3 forms from `600004794`, 0 failed (600 of 600), 8,062 ms (observed 2026-12-01, method: the seeds run's own wall timer) |
| `make maps TIER=hamlets SCOPE=all` | 5 of 5 pool hamlets clean (inashiro, kashikawa, kuwabata, mizuguchi, sawada; each drawn from the build cache), the 48-seed cohort 48 of 48 |

`make seeds` draws its start from the clock, so a later run rolls other seeds: what holds is the pass rate (every fresh seed
clean) and the pool staying empty, not the same seeds.

The bookend's before, `make work-budget` (counted operations, not time):

| stage | ops @10 | ops @20 | exponent | budget | ratio | status |
|---|---|---|---|---|---|---|
| `field.polder` | 3,035 | 4,718 | 0.64 | 4,651 @10, 6,584 @20 | 0.7x | budgeted |
| `waterward.polder` | 4,439 | 5,701 | 0.36 | 3,549 @10, 4,525 @20 (accepted 4,439 @10, 5,701 @20) | 1.3x | accepted |
| `water_frame.polder` | 52 | 52 | 0.00 | - | - | unbudgeted |
| `seat.polder` | 2,091 | 2,747 | 0.39 | - | - | unbudgeted |

The reference hamlet's stages, for the same run: the whole roll 105,831 ops @40 against a budget of 191,192 (0.6x); `field`
44,290 @40 (0.4x, accepted), `seat` 42,701 @40 (1.0x, budgeted), `hem` 18,465 @40 (0.6x), `sink` 319 @40 (0.2x), `water_frame`
56 (1.0x).
