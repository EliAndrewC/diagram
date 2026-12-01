# Research: Feature 358 - the dike pond and the polder corner

R1 (M1 and M2, the bank and the rows), R2 (M3, the joints), R4 (the XIII baseline) and R5 (SC-002, M1 to M3 after the
re-roll) are written by their tasks (`plan.md`, Phase 0, Phase 3 and the Constitution Check). R3 is the XII opening bookend, written with the plan.

## R1: FR-003 on Kuwabata, re-measured (M1, M2, PE1; 2026-12-01, 358 T01)

Measured 2026-12-01 at commit `6619053eae` (develop's tip; no commit has touched `rust/phases/src` since Kuwabata's record of
2026-11-28) with the throwaway test pasted whole at the end of R2, run by
`make rust-test CRATE=rust/phases ONLY=t01_kuwabata_measured` and removed before the hand-in. The roll's `ink_classes` equal
`pool/hamlets/kuwabata/kuwabata.driver.json`'s (the record of 2026-11-28), so the stage read is the map drawn.

**The village's inset** (`converted`'s third field): 43.884 ft. 22 parcels, all ponds (3 `pond`, 19 `fry`; no rice), crop
mulberry; 7 rows to the bank, at offsets 3.135, 9.404, 15.673, 21.942, 28.211, 34.480 and 40.750 ft.

**M1, the bank.** Every pond's every side, at both ends of its straight run (corner i's arc end `b` to corner i+1's arc start
`a`), measured from the parcel side's line: 230 figures over the 22 ponds, range 43.884 to 43.884 ft, median 43.884, against the
inset 43.884 - the bank is the inset on every straight run, long sides and short alike (each pond's range, median and each
side's two figures, marked long or short, are in the run's output below). Off by more than `1 ft`: none.

- **No straight run (E2, named, not excepted):** one side, pond 12 side 1 (a short side, 113.5 ft): its two corners' rounding
  arcs meet. Its corner 2 is a reflex corner (215.3 degrees).

**M2, the mulberry rows.** 24,658 crowns, each assigned to the pond whose parcel holds it (none unassigned).

- **On a side's straight run** (the crown's nearest point of its parcel's line lies inside a side): 24,540 crowns, each row's
  range on long sides and on short sides exactly its offset (for example row 0, 3.135 to 3.135 ft on 1,753 short-side and 2,539
  long-side crowns; row 6, 40.750 to 40.750 ft on 962 and 1,755). Off its row's offset by more than `1 ft`: none.
- **At a corner** (the crown's nearest point of its parcel's line is a corner, so no side's straight run; reported apart, the
  measurement's reading): 118 crowns, all at reflex corners of merged pairs (interior 187.9 to 232.2 degrees, ten corners in ten
  ponds). Each stands exactly on its row's offset from its own side's line (largest residual 0.000 ft). Measured to the corner,
  17 stand more than `1 ft` FARTHER than their offset (the bank wider there, never thinner): pond 8 corner 2 (232.2 degrees), 13
  of 34 crowns, up to 3.962 ft; pond 12 corner 2 (215.3 degrees), 4 of 24 crowns, up to 1.694 ft. Every other corner's crowns
  stand within 0.461 ft.

**PE1.** Least ponds (`ponds::held(ring, inset)` refuses): **0**. Rows on the parcel's line (`ponds::pushed_in(ring, offset)`
refuses, with the offsets above): **0**; crowns within `0.1 ft` of a parcel's line in such a parcel: 0. The count is measured:
PE1's branch is empty on Kuwabata.

**The closing test (D2, `1 ft`, GUESS):** no offset pond's bank and no drawn row is more than `1 ft` from its inset or offset on
a straight run, PE1 excepting nothing. **FR-003 is gone on Kuwabata by the closing test.** The 17 crowns at two reflex corners
stand farther than their offset from the corner point only, each on its offset from its own side's line; whether they bear on
FR-003 is T04's to carry into the spec.

## R2: FR-006 on Kuwabata, re-measured (M3; 2026-12-01, 358 T01)

Measured with the same run, commit and test as R1 (the source is pasted whole at the end of this section).

**The drain trunk** (seg `drain`): 2 points, from (3416.0, 3416.0) to (2334.0, 3416.0) in the SVG's feet, `w` 6.202 ft and
`w_tail` 6.202 ft (the block's creek width), drawn at 6.202 ft (`Svg::taper` draws one line, the taper under 0.2 ft).

**The joints** (every channel whose first or last point lies within its own half width plus the drain's of the drain's
centerline): 8.

| channel | kind | end, SVG feet | gap to the drain's end (ft) | to its centerline (ft) | drawn widths, channel / drain (ft) | reading |
|---|---|---|---|---|---|---|
| `w_toe` (#1) | pond canal | last (3416.0, 3416.0) | 0.000 | 0.000 | 6.202 / 6.202 | toe on the line and at the end |
| `e_toe` (#2) | pond canal | last (2334.0, 3416.0) | 0.000 | 0.000 | 6.202 / 6.202 | toe on the line and at the end |
| column (#4) | pond canal | last (3239.1, 3412.8) | 176.930 | 3.232 | 6.202 / 6.202 | creek mouth: drawn end short by 0.133 (0.101 from the SVG's one-decimal points) - SHORT |
| column (#5) | pond canal | last (3057.3, 3412.9) | 358.698 | 3.136 | 6.202 / 6.202 | creek mouth: short by 0.054 (0.016) |
| column (#6) | pond canal | last (2874.8, 3413.2) | 540.788 | 2.769 | 6.202 / 6.202 | creek mouth: past the line by 0.326 (0.296) |
| column (#7) | pond canal | last (2692.3, 3412.6) | 358.298 | 3.413 | 6.202 / 6.202 | creek mouth: drawn end short by 0.441 (0.420 from the SVG's one-decimal points) - SHORT |
| column (#8) | pond canal | last (2510.7, 3413.0) | 176.678 | 3.040 | 6.202 / 6.202 | creek mouth: past the line by 0.041 (0.086) |
| `outfall_join` (#10) | drainage ditch | first (2334.0, 3416.0) | 0.000 | 0.000 | 6.202 / 6.202 | reported, not judged |

A creek mouth's drawn end is its course end plus its round cap's half width (3.101 ft), carried along its last segment to the
drain's line (PE2, D3); "short by" is how far that drawn end stops short of the drain's centerline, a negative figure past it.

**The closing test (D3, `0.1 ft`, GUESS):** neither toe's course end is more than `0.1 ft` from the drain's centerline (both
0.000) nor from the drain's end (both 0.000). **FR-006 is gone on Kuwabata by the closing test.** The ring's corner is one
continuous channel: each toe ends on the drain's end point at the drain's width.

**The creek mouths short past `0.1 ft` (PE2, recorded by name; they neither close nor build FR-006):**

- column #4, course end (3239.1, 3412.8), drawn tip (3239.2, 3415.9): short by 0.133 ft (0.101 ft from the SVG's points).
- column #7, course end (2692.3, 3412.6), drawn tip (2691.5, 3415.6): short by 0.441 ft (0.420 ft from the SVG's points).

So T03 is owed: the glyph check of these two mouths at 7x, its outcome recorded here beside their figures.

### The run's output (R1 and R2)

```
the roll's ink_classes equal the record's: "ink_classes": {"-": 1, "drainage ditch": 3, "fish pond": 3, "fry pond": 19, "marsh": 9, "mulberry dike": 24681, "paddy": 16, "perimeter dike": 1511, "pond": 1, "pond canal": 26, "sluice gate": 10, "wet paddy": 6},
inset 43.884 ft; parcels 22; crop mulberry

== M1 (FR-003, the bank) ==
pond 0 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 160.0]: 43.884 43.884; s1[short 156.9]: 43.884 43.884; s2[long 195.3]: 43.884 43.884; s3[short 151.7]: 43.884 43.884; s4[long 171.0]: 43.884 43.884; s5[long 171.0]: 43.884 43.884;
pond 1 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 155.0]: 43.884 43.884; s1[long 174.7]: 43.884 43.884; s2[short 135.8]: 43.884 43.884; s3[short 124.3]: 43.884 43.884; s4[long 171.0]: 43.884 43.884; s5[long 171.0]: 43.884 43.884;
pond 2 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 126.7]: 43.884 43.884; s1[long 176.4]: 43.884 43.884; s2[long 193.3]: 43.884 43.884; s3[short 160.0]: 43.884 43.884; s4[long 171.0]: 43.884 43.884; s5[long 171.0]: 43.884 43.884;
pond 3 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 160.0]: 43.884 43.884; s1[short 156.4]: 43.884 43.884; s2[long 221.1]: 43.884 43.884; s3[short 140.9]: 43.884 43.884; s4[long 196.6]: 43.884 43.884; s5[short 153.5]: 43.884 43.884;
pond 4 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[long 143.2]: 43.884 43.884; s1[long 180.2]: 43.884 43.884; s2[short 107.9]: 43.884 43.884; s3[short 117.3]: 43.884 43.884; s4[short 132.2]: 43.884 43.884; s5[long 174.7]: 43.884 43.884;
pond 5 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 119.2]: 43.884 43.884; s1[long 182.8]: 43.884 43.884; s2[long 206.9]: 43.884 43.884; s3[short 160.0]: 43.884 43.884; s4[long 198.4]: 43.884 43.884; s5[long 179.3]: 43.884 43.884;
pond 6 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 160.0]: 43.884 43.884; s1[short 159.0]: 43.884 43.884; s2[long 182.2]: 43.884 43.884; s3[short 148.4]: 43.884 43.884;
pond 7 (pond, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 185.3]: 43.884 43.884; s1[long 256.0]: 43.884 43.884; s2[short 196.2]: 43.884 43.884; s3[long 221.3]: 43.884 43.884; s4[short 188.4]: 43.884 43.884; s5[long 230.3]: 43.884 43.884;
pond 8 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[long 219.9]: 43.884 43.884; s1[short 93.4]: 43.884 43.884; s2[short 154.1]: 43.884 43.884; s3[long 188.9]: 43.884 43.884; s4[long 173.4]: 43.884 43.884; s5[short 101.9]: 43.884 43.884;
pond 9 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[long 186.2]: 43.884 43.884; s1[short 174.1]: 43.884 43.884; s2[short 160.0]: 43.884 43.884; s3[long 189.2]: 43.884 43.884;
pond 10 (pond, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 160.0]: 43.884 43.884; s1[short 135.8]: 43.884 43.884; s2[long 221.3]: 43.884 43.884; s3[long 214.9]: 43.884 43.884; s4[long 250.7]: 43.884 43.884; s5[short 168.5]: 43.884 43.884;
pond 11 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[long 216.8]: 43.884 43.884; s1[short 168.4]: 43.884 43.884; s2[long 227.8]: 43.884 43.884; s3[short 179.1]: 43.884 43.884;
pond 12 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[long 228.7]: 43.884 43.884; s1[short 113.5]: no straight run; s2[long 175.3]: 43.884 43.884; s3[long 190.1]: 43.884 43.884; s4[short 155.1]: 43.884 43.884; s5[short 95.0]: 43.884 43.884;
pond 13 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[long 186.1]: 43.884 43.884; s1[long 208.6]: 43.884 43.884; s2[short 160.0]: 43.884 43.884; s3[short 177.4]: 43.884 43.884;
pond 14 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[long 160.0]: 43.884 43.884; s1[long 151.0]: 43.884 43.884; s2[long 155.6]: 43.884 43.884; s3[short 124.7]: 43.884 43.884;
pond 15 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 154.5]: 43.884 43.884; s1[long 209.4]: 43.884 43.884; s2[long 181.5]: 43.884 43.884; s3[short 124.1]: 43.884 43.884; s4[long 182.1]: 43.884 43.884; s5[long 222.3]: 43.884 43.884;
pond 16 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 128.0]: 43.884 43.884; s1[short 129.9]: 43.884 43.884; s2[long 164.3]: 43.884 43.884; s3[long 145.7]: 43.884 43.884; s4[long 176.2]: 43.884 43.884; s5[short 115.6]: 43.884 43.884;
pond 17 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 145.3]: 43.884 43.884; s1[long 175.8]: 43.884 43.884; s2[short 160.0]: 43.884 43.884; s3[long 208.5]: 43.884 43.884;
pond 18 (pond, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 160.0]: 43.884 43.884; s1[long 171.0]: 43.884 43.884; s2[long 171.0]: 43.884 43.884; s3[short 132.7]: 43.884 43.884; s4[long 204.9]: 43.884 43.884; s5[short 166.2]: 43.884 43.884;
pond 19 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 129.3]: 43.884 43.884; s1[long 160.0]: 43.884 43.884; s2[short 132.1]: 43.884 43.884; s3[long 167.8]: 43.884 43.884;
pond 20 (fry, 6 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 135.7]: 43.884 43.884; s1[long 171.0]: 43.884 43.884; s2[long 171.0]: 43.884 43.884; s3[short 144.2]: 43.884 43.884; s4[long 163.3]: 43.884 43.884; s5[short 133.2]: 43.884 43.884;
pond 21 (fry, 4 corners): range 43.884..43.884, median 43.884 (inset 43.884); s0[short 143.8]: 43.884 43.884; s1[long 160.0]: 43.884 43.884; s2[long 160.0]: 43.884 43.884; s3[long 171.4]: 43.884 43.884;
M1 judged (offset ponds): 230 figures, range 43.884..43.884, median 43.884; off by > 1 ft: 0 []; least ponds (PE1): 0 []; sides with no straight run: 1 ["pond 12 side 1 (short, 113.5 ft)"]

== M2 (FR-003, the mulberry rows) ==
rows 7, offsets [3.135, 9.404, 15.673, 21.942, 28.211, 34.480, 40.750]
row 0 (offset 3.135) short sides: 1753 crowns, range 3.135..3.135, median 3.135
row 0 (offset 3.135) long sides: 2539 crowns, range 3.135..3.135, median 3.135
row 1 (offset 9.404) short sides: 1627 crowns, range 9.404..9.404, median 9.404
row 1 (offset 9.404) long sides: 2407 crowns, range 9.404..9.404, median 9.404
row 2 (offset 15.673) short sides: 1493 crowns, range 15.673..15.673, median 15.673
row 2 (offset 15.673) long sides: 2275 crowns, range 15.673..15.673, median 15.673
row 3 (offset 21.942) short sides: 1363 crowns, range 21.942..21.942, median 21.942
row 3 (offset 21.942) long sides: 2144 crowns, range 21.942..21.942, median 21.942
row 4 (offset 28.211) short sides: 1231 crowns, range 28.211..28.211, median 28.211
row 4 (offset 28.211) long sides: 2012 crowns, range 28.211..28.211, median 28.211
row 5 (offset 34.480) short sides: 1096 crowns, range 34.480..34.480, median 34.480
row 5 (offset 34.480) long sides: 1883 crowns, range 34.480..34.480, median 34.480
row 6 (offset 40.750) short sides: 962 crowns, range 40.750..40.750, median 40.750
row 6 (offset 40.750) long sides: 1755 crowns, range 40.750..40.750, median 40.750
M2 judged (drawn rows, straight runs): crowns 24540, off by > 1 ft: 0 []; unassigned 0; rows on the parcel's line (PE1): 0 []; their crowns within 0.1 ft of the line: 0
crowns whose nearest point of the parcel's line is a corner (no straight run; reported apart): 118; of them farther from the corner than their row's offset by > 1 ft: 17; each from its own side's line against its row's offset, largest residual 0.000 ft
  pond 0 corner 2 (interior 190.9 deg, reflex): 6 crowns, to the corner minus their row's offset 0.000..0.126, 0 past 1 ft
  pond 3 corner 2 (interior 201.5 deg, reflex): 14 crowns, to the corner minus their row's offset 0.000..0.461, 0 past 1 ft
  pond 4 corner 5 (interior 187.9 deg, reflex): 5 crowns, to the corner minus their row's offset 0.008..0.073, 0 past 1 ft
  pond 5 corner 5 (interior 189.1 deg, reflex): 3 crowns, to the corner minus their row's offset 0.014..0.114, 0 past 1 ft
  pond 7 corner 5 (interior 188.8 deg, reflex): 7 crowns, to the corner minus their row's offset 0.005..0.051, 0 past 1 ft
  pond 8 corner 2 (interior 232.2 deg, reflex): 34 crowns, to the corner minus their row's offset 0.000..3.962, 13 past 1 ft
  pond 10 corner 2 (interior 191.5 deg, reflex): 7 crowns, to the corner minus their row's offset 0.013..0.100, 0 past 1 ft
  pond 12 corner 2 (interior 215.3 deg, reflex): 24 crowns, to the corner minus their row's offset 0.001..1.694, 4 past 1 ft
  pond 15 corner 5 (interior 194.6 deg, reflex): 8 crowns, to the corner minus their row's offset 0.000..0.291, 0 past 1 ft
  pond 16 corner 2 (interior 198.5 deg, reflex): 10 crowns, to the corner minus their row's offset 0.003..0.290, 0 past 1 ft

== M3 (FR-006, the joints on the drain) ==
drain: 2 points, w 6.202 to w_tail 6.202, drawn widths [6.202], ends (3416.0, 3416.0) and (2334.0, 3416.0)
#1 w_toe (lateral, pond canal) last end (3416.0, 3416.0): gap to the drain's nearest end 0.000, to its centerline 0.000; drawn widths 6.202 / drain 6.202; toe: on the line or at the end
#2 e_toe (main, pond canal) last end (2334.0, 3416.0): gap to the drain's nearest end 0.000, to its centerline 0.000; drawn widths 6.202 / drain 6.202; toe: on the line or at the end
#4 column (lateral, pond canal) last end (3239.1, 3412.8): gap to the drain's nearest end 176.930, to its centerline 3.232; drawn widths 6.202 / drain 6.202; creek mouth (PE2): course end to the drain's line along its course 3.234, drawn end short by 0.133 (from the SVG's one-decimal points 0.101), drawn tip (3239.2, 3415.9) - SHORT
#5 column (lateral, pond canal) last end (3057.3, 3412.9): gap to the drain's nearest end 358.698, to its centerline 3.136; drawn widths 6.202 / drain 6.202; creek mouth (PE2): course end to the drain's line along its course 3.155, drawn end short by 0.054 (from the SVG's one-decimal points 0.016), drawn tip (3057.7, 3415.9)
#6 column (lateral, pond canal) last end (2874.8, 3413.2): gap to the drain's nearest end 540.788, to its centerline 2.769; drawn widths 6.202 / drain 6.202; creek mouth (PE2): course end to the drain's line along its course 2.775, drawn end short by -0.326 (from the SVG's one-decimal points -0.296), drawn tip (2874.6, 3416.3)
#7 column (lateral, pond canal) last end (2692.3, 3412.6): gap to the drain's nearest end 358.298, to its centerline 3.413; drawn widths 6.202 / drain 6.202; creek mouth (PE2): course end to the drain's line along its course 3.542, drawn end short by 0.441 (from the SVG's one-decimal points 0.420), drawn tip (2691.5, 3415.6) - SHORT
#8 column (lateral, pond canal) last end (2510.7, 3413.0): gap to the drain's nearest end 176.678, to its centerline 3.040; drawn widths 6.202 / drain 6.202; creek mouth (PE2): course end to the drain's line along its course 3.060, drawn end short by -0.041 (from the SVG's one-decimal points -0.086), drawn tip (2510.3, 3416.0)
#10 outfall_join (drain, drainage ditch) first end (2334.0, 3416.0): gap to the drain's nearest end 0.000, to its centerline 0.000; drawn widths 6.202 / drain 6.202; reported, not judged
M3: joints 8; toes short and off the line: 0 []; creek mouths short past 0.1 ft: 2 ["column #4 at (3239.1, 3412.8) short 0.133", "column #7 at (2692.3, 3412.6) short 0.441"]

CLOSING TESTS: FR-003 gone (offset ponds' banks and drawn rows on straight runs, PE1 excepted); FR-006 gone (the toes)
```

### The throwaway test (R1 and R2), pasted whole

Appended to `rust/phases/src/field/polder/tests.rs` and run with `make rust-test CRATE=rust/phases ONLY=t01_kuwabata_measured`
(`T01_OUT=<file>` writes the output to a file as well); removed before the hand-in. Its constants `BANK_TOL_FT` (`1 ft`) and
`JOINT_TOL_FT` (`0.1 ft`) are the plan's GUESS knobs (D2, D3).

```rust
/// THROWAWAY (feature 358 T01, removed before the hand-in; its source is pasted whole into the feature's research.md, R1 and
/// R2): Kuwabata rolled through `driver::roll`, its polder stage read - M1 the dike ponds' banks, M2 the mulberry rows, PE1 the
/// least ponds and the rows on the parcel's line, M3 the joints on the drain trunk. Writes its figures to `$T01_OUT` and stdout.
mod t01 {
    use crate::driver::{manifest, roll, spec::parse};
    use crate::field::fan::Pt;
    use crate::field::geom::{dist, inside, seg_dist, signed_area, unit};
    use crate::field::landuse::MULBERRY_FT;
    use crate::field::polder::Ditch;
    use crate::field::ponds::{held, pushed_in};
    use std::fmt::Write as _;

    /// FR-003's closing test: a bank or a drawn row more than this from its inset or offset is still there (GUESS, D2).
    const BANK_TOL_FT: f64 = 1.0;
    /// FR-006's closing test, and a crown on the parcel's line: the SVG's one decimal (GUESS, D3).
    const JOINT_TOL_FT: f64 = 0.1;

    /// A point's distance from the infinite line through `a` and `b`.
    fn line_dist(p: Pt, a: Pt, b: Pt) -> f64 {
        let u = unit(a, b);
        ((p.0 - a.0) * u.1 - (p.1 - a.1) * u.0).abs()
    }

    fn median(v: &[f64]) -> f64 {
        let mut v = v.to_vec();
        v.sort_by(f64::total_cmp);
        let n = v.len();
        if n % 2 == 1 {
            v[n / 2]
        } else {
            (v[n / 2 - 1] + v[n / 2]) / 2.0
        }
    }

    fn range(v: &[f64]) -> (f64, f64) {
        (
            v.iter().copied().fold(f64::INFINITY, f64::min),
            v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    }

    /// Each segment's drawn width, as `Svg::taper` draws it.
    fn drawn_widths(d: &Ditch) -> Vec<f64> {
        let segs = d.pts.len() - 1;
        if (d.w_tail - d.w).abs() < 0.2 || d.pts.len() < 3 {
            return vec![d.w.max(d.w_tail); segs];
        }
        let lens: Vec<f64> = d.pts.windows(2).map(|s| dist(s[0], s[1])).collect();
        let total: f64 = lens.iter().sum::<f64>().max(1e-9);
        let mut at = 0.0;
        lens.iter()
            .map(|len| {
                let t = (at + len / 2.0) / total;
                at += len;
                (d.w * d.w + (d.w_tail * d.w_tail - d.w * d.w) * t).max(0.0).sqrt()
            })
            .collect()
    }

    /// The polyline's nearest segment to `p`: its index and the distance.
    fn nearest_seg(p: Pt, pts: &[Pt]) -> (usize, f64) {
        pts.windows(2)
            .enumerate()
            .map(|(i, s)| (i, seg_dist(p, s[0], s[1])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap()
    }

    /// How far along its course `u` from `e` a creek's end reaches the line through `a` and `b`.
    fn reach_along(e: Pt, u: Pt, a: Pt, b: Pt) -> f64 {
        let v = unit(a, b);
        let nrm = (-v.1, v.0);
        let h = (e.0 - a.0) * nrm.0 + (e.1 - a.1) * nrm.1;
        let dn = u.0 * nrm.0 + u.1 * nrm.1;
        if dn.abs() > 1e-9 {
            -h / dn
        } else {
            f64::INFINITY
        }
    }

    /// A ring's side lengths and whether each is long (at least the ring's mean side).
    fn sides(ring: &[Pt]) -> (Vec<f64>, Vec<bool>) {
        let n = ring.len();
        let lens: Vec<f64> = (0..n).map(|i| dist(ring[i], ring[(i + 1) % n])).collect();
        #[expect(clippy::cast_precision_loss, reason = "a parcel's few corners")]
        let mean = lens.iter().sum::<f64>() / n as f64;
        let long = lens.iter().map(|&l| l >= mean).collect();
        (lens, long)
    }

    #[test]
    #[expect(clippy::too_many_lines, reason = "a throwaway measurement")]
    fn t01_kuwabata_measured() {
        let spec = include_str!("../../../../../pool/hamlets/kuwabata/kuwabata.spec.json");
        let r = roll(&parse(spec).unwrap()).unwrap();
        let record = include_str!("../../../../../pool/hamlets/kuwabata/kuwabata.driver.json");
        let ink = |t: &str| {
            t.lines()
                .map(str::trim)
                .find(|l| l.starts_with("\"ink_classes\""))
                .map(str::to_owned)
        };
        assert_eq!(ink(&manifest(&r)), ink(record), "the roll is not the map drawn");
        let s = r.polder.as_ref().unwrap();
        let (parcels, crops, inset) = s.converted.as_ref().unwrap();
        let inset = *inset;
        let mut o = String::new();
        let _ = writeln!(o, "the roll's ink_classes equal the record's: {}", ink(record).unwrap());
        let _ = writeln!(o, "inset {inset:.3} ft; parcels {}; crop {}", parcels.len(), crops.crop);

        // M1: the bank at both ends of each side's straight run; PE1's least ponds named
        let _ = writeln!(o, "\n== M1 (FR-003, the bank) ==");
        let (mut least, mut no_run, mut bank_bad, mut judged) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (k, p) in parcels.iter().enumerate() {
            if p.kind == "rice" {
                continue;
            }
            let ring = &p.ring;
            let n = ring.len();
            let pts = &p.water.as_ref().unwrap().1;
            let is_least = held(ring, inset).is_none();
            let (lens, long) = sides(ring);
            let (mut figs, mut each) = (Vec::new(), String::new());
            for i in 0..n {
                // corner i's arc end `b` and corner i+1's arc start `a`: the water's straight run along parcel side i
                let (b, a) = (pts[3 * i + 2], pts[(3 * (i + 1)) % (3 * n)]);
                let (p0, p1) = (ring[i], ring[(i + 1) % n]);
                let class = if long[i] { "long" } else { "short" };
                if dist(a, b) < 1e-6 {
                    no_run.push(format!("pond {k} side {i} ({class}, {:.1} ft)", lens[i]));
                    let _ = write!(each, " s{i}[{class} {:.1}]: no straight run;", lens[i]);
                    continue;
                }
                let (d0, d1) = (line_dist(b, p0, p1), line_dist(a, p0, p1));
                figs.extend([d0, d1]);
                let _ = write!(each, " s{i}[{class} {:.1}]: {d0:.3} {d1:.3};", lens[i]);
                if !is_least {
                    judged.extend([d0, d1]);
                    for d in [d0, d1] {
                        if (d - inset).abs() > BANK_TOL_FT {
                            bank_bad.push(format!("pond {k} side {i}: {d:.3}"));
                        }
                    }
                }
            }
            let (lo, hi) = range(&figs);
            let tag = if is_least { " LEAST (PE1)" } else { "" };
            let _ = writeln!(
                o,
                "pond {k} ({}, {n} corners){tag}: range {lo:.3}..{hi:.3}, median {:.3} (inset {inset:.3});{each}",
                p.kind,
                median(&figs)
            );
            if is_least {
                least.push(k);
            }
        }
        let (lo, hi) = range(&judged);
        let _ = writeln!(
            o,
            "M1 judged (offset ponds): {} figures, range {lo:.3}..{hi:.3}, median {:.3}; off by > {BANK_TOL_FT} ft: {} {bank_bad:?}; least ponds (PE1): {} {least:?}; sides with no straight run: {} {no_run:?}",
            judged.len(),
            median(&judged),
            bank_bad.len(),
            least.len(),
            no_run.len()
        );

        // M2: each crown against its row's offset; PE1's refused rows named
        let _ = writeln!(o, "\n== M2 (FR-003, the mulberry rows) ==");
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a bank's few rows")]
        let rows = ((inset / MULBERRY_FT.0).floor() as usize).max(1);
        #[expect(clippy::cast_precision_loss, reason = "a bank's few rows")]
        let offsets: Vec<f64> = (0..rows).map(|r| (r as f64 + 0.5) * inset / rows as f64).collect();
        let _ = writeln!(o, "rows {rows}, offsets {offsets:.3?}");
        let ponds: Vec<usize> = (0..parcels.len()).filter(|&k| parcels[k].kind != "rice").collect();
        let refused: Vec<Vec<usize>> = parcels
            .iter()
            .map(|p| {
                if p.kind == "rice" {
                    return Vec::new();
                }
                (0..rows).filter(|&r| pushed_in(&p.ring, offsets[r]).is_none()).collect()
            })
            .collect();
        let edge_dist = |c: Pt, ring: &[Pt]| {
            (0..ring.len())
                .map(|i| seg_dist(c, ring[i], ring[(i + 1) % ring.len()]))
                .fold(f64::INFINITY, f64::min)
        };
        let mut by_row: Vec<[Vec<f64>; 2]> = vec![[Vec::new(), Vec::new()]; rows];
        let (mut on_line, mut at_corner, mut row_bad, mut unassigned) = (Vec::new(), Vec::new(), Vec::new(), 0);
        for &(x, y, _) in &crops.crowns {
            let c = (x, y);
            let home = ponds
                .iter()
                .copied()
                .find(|&k| inside(c, &parcels[k].ring))
                .or_else(|| {
                    ponds
                        .iter()
                        .copied()
                        .min_by(|&a, &b| edge_dist(c, &parcels[a].ring).total_cmp(&edge_dist(c, &parcels[b].ring)))
                });
            let Some(k) = home else {
                unassigned += 1;
                continue;
            };
            let ring = &parcels[k].ring;
            let n = ring.len();
            let (_, long) = sides(ring);
            let (j, d) = (0..n)
                .map(|i| (i, seg_dist(c, ring[i], ring[(i + 1) % n])))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            if !refused[k].is_empty() && d <= JOINT_TOL_FT {
                on_line.push((k, refused[k].clone(), j, d, c));
                continue;
            }
            let drawn = || (0..rows).filter(|r| !refused[k].contains(r));
            // a crown whose nearest point of its parcel's line is a corner, not a side's straight run
            let (p0, p1) = (ring[j], ring[(j + 1) % n]);
            let len2 = (p1.0 - p0.0).powi(2) + (p1.1 - p0.1).powi(2);
            let t = ((c.0 - p0.0) * (p1.0 - p0.0) + (c.1 - p0.1) * (p1.1 - p0.1)) / len2;
            let corner = if t <= 1e-9 {
                Some(j)
            } else if t >= 1.0 - 1e-9 {
                Some((j + 1) % n)
            } else {
                None
            };
            if let Some(v) = corner {
                let (pv, nv) = (ring[(v + n - 1) % n], ring[(v + 1) % n]);
                let (a1, a2) = (unit(ring[v], pv), unit(ring[v], nv));
                let angle = (a1.0 * a2.0 + a1.1 * a2.1).clamp(-1.0, 1.0).acos().to_degrees();
                let cross = (ring[v].0 - pv.0) * (nv.1 - ring[v].1) - (ring[v].1 - pv.1) * (nv.0 - ring[v].0);
                let reflex = cross * signed_area(ring) < 0.0;
                let interior = if reflex { 360.0 - angle } else { angle };
                // the row it runs on: of its two adjacent sides' lines and the drawn rows, the pair whose offset it stands nearest
                let (to_line, row) = [line_dist(c, pv, ring[v]), line_dist(c, ring[v], nv)]
                    .into_iter()
                    .flat_map(|l| drawn().map(move |r| (l, r)))
                    .min_by(|a, b| (a.0 - offsets[a.1]).abs().total_cmp(&(b.0 - offsets[b.1]).abs()))
                    .unwrap();
                at_corner.push((k, row, v, interior, reflex, d, to_line, offsets[row], c));
                continue;
            }
            let row = drawn()
                .min_by(|&a, &b| (d - offsets[a]).abs().total_cmp(&(d - offsets[b]).abs()))
                .unwrap();
            by_row[row][usize::from(long[j])].push(d);
            if (d - offsets[row]).abs() > BANK_TOL_FT {
                row_bad.push(format!("pond {k} row {row} side {j}: {d:.3} at ({x:.1}, {y:.1})"));
            }
        }
        for (row, by_side) in by_row.iter().enumerate() {
            for (long, v) in by_side.iter().enumerate() {
                if v.is_empty() {
                    continue;
                }
                let (lo, hi) = range(v);
                let _ = writeln!(
                    o,
                    "row {row} (offset {:.3}) {} sides: {} crowns, range {lo:.3}..{hi:.3}, median {:.3}",
                    offsets[row],
                    if long == 1 { "long" } else { "short" },
                    v.len(),
                    median(v)
                );
            }
        }
        let refused_named: Vec<String> = refused
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("pond {k} rows {v:?}"))
            .collect();
        let _ = writeln!(
            o,
            "M2 judged (drawn rows, straight runs): crowns {}, off by > {BANK_TOL_FT} ft: {} {row_bad:?}; unassigned {unassigned}; rows on the parcel's line (PE1): {} {refused_named:?}; their crowns within {JOINT_TOL_FT} ft of the line: {}",
            by_row.iter().flatten().map(Vec::len).sum::<usize>(),
            row_bad.len(),
            refused_named.len(),
            on_line.len()
        );
        for (k, rs, j, d, c) in &on_line {
            let _ = writeln!(o, "  on the line: pond {k} rows {rs:?} side {j}: {d:.3} at ({:.1}, {:.1})", c.0, c.1);
        }
        let corner_off: Vec<_> = at_corner.iter().filter(|q| (q.5 - q.7).abs() > BANK_TOL_FT).collect();
        let own_line: Vec<f64> = at_corner.iter().map(|q| (q.6 - q.7).abs()).collect();
        let _ = writeln!(
            o,
            "crowns whose nearest point of the parcel's line is a corner (no straight run; reported apart): {}; of them farther from the corner than their row's offset by > {BANK_TOL_FT} ft: {}; each from its own side's line against its row's offset, largest residual {:.3} ft",
            at_corner.len(),
            corner_off.len(),
            range(&own_line).1
        );
        let mut corners: Vec<(usize, usize, f64, bool)> = at_corner.iter().map(|q| (q.0, q.2, q.3, q.4)).collect();
        corners.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        corners.dedup_by(|a, b| (a.0, a.1) == (b.0, b.1));
        for (k, v, interior, reflex) in corners {
            let here: Vec<_> = at_corner.iter().filter(|q| q.0 == k && q.2 == v).collect();
            let over: Vec<f64> = here.iter().map(|q| q.5 - q.7).collect();
            let (lo, hi) = range(&over);
            let _ = writeln!(
                o,
                "  pond {k} corner {v} (interior {interior:.1} deg{}): {} crowns, to the corner minus their row's offset {lo:.3}..{hi:.3}, {} past {BANK_TOL_FT} ft",
                if reflex { ", reflex" } else { "" },
                here.len(),
                over.iter().filter(|x| x.abs() > BANK_TOL_FT).count()
            );
        }

        // M3: the joints on the drain trunk
        let _ = writeln!(o, "\n== M3 (FR-006, the joints on the drain) ==");
        let ditches = &s.polder.ditches;
        let drain = ditches.iter().find(|d| d.seg == "drain").unwrap();
        let drain_w = drawn_widths(drain);
        let last_pt = drain.pts[drain.pts.len() - 1];
        let _ = writeln!(
            o,
            "drain: {} points, w {:.3} to w_tail {:.3}, drawn widths {drain_w:.3?}, ends ({:.1}, {:.1}) and ({:.1}, {:.1})",
            drain.pts.len(),
            drain.w,
            drain.w_tail,
            drain.pts[0].0,
            drain.pts[0].1,
            last_pt.0,
            last_pt.1
        );
        let (mut toes_bad, mut short_mouths, mut joints) = (Vec::new(), Vec::new(), 0);
        for (idx, d) in ditches.iter().enumerate() {
            if std::ptr::eq(d, drain) {
                continue;
            }
            let widths = drawn_widths(d);
            let last = d.pts.len() - 1;
            for (end, e, prev, w) in [
                ("first", d.pts[0], d.pts[1], widths[0]),
                ("last", d.pts[last], d.pts[last - 1], widths[widths.len() - 1]),
            ] {
                let (si, dc) = nearest_seg(e, &drain.pts);
                let dw = drain_w[si];
                if dc > w / 2.0 + dw / 2.0 {
                    continue;
                }
                joints += 1;
                let gap = dist(e, drain.pts[0]).min(dist(e, last_pt));
                let kind = if d.role == "drain" || d.seg == "drain" {
                    "drainage ditch"
                } else {
                    "pond canal"
                };
                let mut verdict = String::new();
                match d.seg {
                    "w_toe" | "e_toe" => {
                        let still = dc > JOINT_TOL_FT && gap > JOINT_TOL_FT;
                        let _ = write!(
                            verdict,
                            "toe: {}",
                            if still { "SHORT AND OFF THE LINE" } else { "on the line or at the end" }
                        );
                        if still {
                            toes_bad.push(format!("{} #{idx}", d.seg));
                        }
                    }
                    "outfall_join" => verdict.push_str("reported, not judged"),
                    "column" | "row" => {
                        // the drawn end: the course end plus its round cap's half width, along its last segment
                        let (a, b) = (drain.pts[si], drain.pts[si + 1]);
                        let reach = reach_along(e, unit(prev, e), a, b);
                        let short = reach - w / 2.0;
                        // the same from the points as the SVG writes them, at one decimal
                        let r1 = |p: Pt| ((p.0 * 10.0).round() / 10.0, (p.1 * 10.0).round() / 10.0);
                        let short_svg = reach_along(r1(e), unit(r1(prev), r1(e)), r1(a), r1(b)) - w / 2.0;
                        let u = unit(prev, e);
                        let tip = (e.0 + u.0 * w / 2.0, e.1 + u.1 * w / 2.0);
                        let is_short = short > JOINT_TOL_FT;
                        let _ = write!(
                            verdict,
                            "creek mouth (PE2): course end to the drain's line along its course {reach:.3}, drawn end short by {short:.3} (from the SVG's one-decimal points {short_svg:.3}), drawn tip ({:.1}, {:.1}){}",
                            tip.0,
                            tip.1,
                            if is_short { " - SHORT" } else { "" }
                        );
                        if is_short {
                            short_mouths.push(format!("{} #{idx} at ({:.1}, {:.1}) short {short:.3}", d.seg, e.0, e.1));
                        }
                    }
                    other => {
                        let _ = write!(verdict, "{other}: reported");
                    }
                }
                let _ = writeln!(
                    o,
                    "#{idx} {} ({}, {kind}) {end} end ({:.1}, {:.1}): gap to the drain's nearest end {gap:.3}, to its centerline {dc:.3}; drawn widths {w:.3} / drain {dw:.3}; {verdict}",
                    d.seg,
                    d.role,
                    e.0,
                    e.1
                );
            }
        }
        let _ = writeln!(
            o,
            "M3: joints {joints}; toes short and off the line: {} {toes_bad:?}; creek mouths short past {JOINT_TOL_FT} ft: {} {short_mouths:?}",
            toes_bad.len(),
            short_mouths.len()
        );
        let _ = writeln!(
            o,
            "\nCLOSING TESTS: FR-003 {} (offset ponds' banks and drawn rows on straight runs, PE1 excepted); FR-006 {} (the toes)",
            if bank_bad.is_empty() && row_bad.is_empty() { "gone" } else { "still there" },
            if toes_bad.is_empty() { "gone" } else { "still there" }
        );
        if let Ok(path) = std::env::var("T01_OUT") {
            std::fs::write(path, &o).unwrap();
        }
        println!("{o}");
    }
}
```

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
