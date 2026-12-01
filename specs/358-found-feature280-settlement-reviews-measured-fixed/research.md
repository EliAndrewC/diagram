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
