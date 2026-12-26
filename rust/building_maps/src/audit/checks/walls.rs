// The wall's checks: its openings measured from the ink ([`wall_openings`]), what stands in a gate's passage ([`passage_blockers`]), a
// structure drawn across a wall's ink ([`structures_on_walls`]) and the aligned gaps between buildings stacked on a shared edge
// ([`aligned_gaps`], [`gap_tag`]).
//
// Research:
//     the wall's checks - NONE: a parsed sheet's walls and buildings measured against the thresholds whose claims stand on each, deciding nothing more

use super::{overlap_px, sort_desc};
use crate::grids::FTPX;
use crate::parse::{ParsedPlan, Rect, WALL_STROKE};
use crate::py::{half_sum, max, min, round_to};

// The gateway zone reaches 3 ft in front of and behind the wall ink: a stone set just inside or just outside the masonry is still in
// the track a cart drives through.
//
// Research:
//     gateway zone depth - GUESS: the gateway zone reaches 9 px (3 ft) in front of and behind the wall ink, the strip where a stone would block a cart track; no page gives it.
pub const PASSAGE_DEPTH_PX: f64 = 9.0;
// Sub-pixel contact is a flush jamb (a gate post abutting the opening edge) plus integer-emit rounding, not an object in the passage.
//
// Research:
//     passage contact floor - NONE: contact under 0.5 px in a passage is a flush jamb plus emit rounding, an audit pixel tolerance.
pub const PASSAGE_CLEAR_MIN_PX: f64 = 0.5;
// A wider gap in the wall is a structural break (a wall drawn around a building that IS part of it), not a gate.
//
// Research:
//     wall opening ceiling - GUESS: no page sets it; a gap wider than 80 px (about 27 ft at 3 px to the foot) in a wall is a structural break, not a gate - a gate-width ceiling above the record's 18-24 ft yamen gatehouse.
pub const OPENING_MAX_PX: f64 = 80.0;
// Sub-pixel contact is a flush abutment plus integer-emit rounding.
//
// Research:
//     wall overlap floor - NONE: contact under 0.5 px with a wall is a flush abutment plus emit rounding, an audit pixel tolerance.
pub const WALL_OVERLAP_MIN_PX: f64 = 0.5;
// A structure stands at least this far clear of the wall's face. The clearance is held across the wall's thickness, never past a segment's
// ends.
//
// Research:
//     least clearance from wall face - GUESS research/questions/0092-compound-walls-neribei-and-tsuijibei.drawing.html: the audit holds a structure at least 1 ft off the wall's face, the least of the page's 'a foot or two', which the page records as a guess.
pub const WALL_FACE_CLEAR_FT: f64 = 1.0;

// An empty gap (ft) between two buildings stacked on a shared edge: "V" or "H", its middle, and whether a kura is one of the pair.
#[derive(Debug, Clone, PartialEq)]
pub struct Gap {
    pub ft: f64,
    pub orient: &'static str,
    pub mx: f64,
    pub my: f64,
    pub kura: bool,
}

// A gap in the compound wall's INK - the passage a cart drives through: its middle, its width (ft), its axis, and the gateway rect
// (`span1..span2` along the wall, `across1..across2` the ink's thickness) that [`passage_blockers`] keeps clear.
#[derive(Debug, Clone, PartialEq)]
pub struct WallOpening {
    pub x: f64,
    pub y: f64,
    pub ft: f64,
    pub horiz: bool,
    pub span1: f64,
    pub span2: f64,
    pub across1: f64,
    pub across2: f64,
}

// A furniture-scale object standing in a gateway, where the traffic goes.
#[derive(Debug, Clone, PartialEq)]
pub struct PassageBlocker {
    pub x: f64,
    pub y: f64,
    pub w_ft: f64,
    pub h_ft: f64,
    pub opening_ft: f64,
}

// A built footprint drawn across the ink of a wall: its center, its size (ft), how far it reaches into the ink and the foot clear of
// its face (ft), and which wall.
#[derive(Debug, Clone, PartialEq)]
pub struct StructureOnWall {
    pub x: f64,
    pub y: f64,
    pub w_ft: f64,
    pub h_ft: f64,
    pub into_ft: f64,
    pub wall: &'static str,
}

// Openings in the compound wall, widest first: each gap narrower than [`OPENING_MAX_PX`] between neighboring bands of the wall's stroke on
// one line. They are measured from the ink (`wall_bands`, which count a stroke's square cap) and not from the ends of the drawn lines,
// because the caps eat 1.5 ft at each end: a gate drawn 13.3 ft wide between those ends is a passage of 10.3 ft.
#[must_use]
pub fn wall_openings(plan: &ParsedPlan) -> Vec<WallOpening> {
    let mut out = Vec::new();
    for horiz in [true, false] {
        let mut groups: Vec<(f64, Vec<&Rect>)> = Vec::new();
        for band in &plan.wall_bands {
            if band.fill != WALL_STROKE || (band.w >= band.h) != horiz {
                continue;
            }
            let line = if horiz {
                band.y + band.h / 2.0
            } else {
                band.x + band.w / 2.0
            };
            let key = round_to(line, 1);
            #[expect(clippy::float_cmp, reason = "a Python dict's key equality")]
            let found = groups.iter_mut().find(|(k, _)| *k == key);
            match found {
                Some((_, segs)) => segs.push(band),
                None => groups.push((key, vec![band])),
            }
        }
        for (key, mut segs) in groups {
            segs.sort_by(|a, b| {
                let (p, q) = if horiz { (a.x, b.x) } else { (a.y, b.y) };
                p.partial_cmp(&q).unwrap_or(std::cmp::Ordering::Equal)
            });
            for pair in segs.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let gap = if horiz { b.x - a.x2() } else { b.y - a.y2() };
                if 0.0 < gap && gap < OPENING_MAX_PX {
                    let mid = if horiz {
                        half_sum(a.x2(), b.x)
                    } else {
                        half_sum(a.y2(), b.y)
                    };
                    let (s1, s2) = if horiz { (a.x2(), b.x) } else { (a.y2(), b.y) };
                    let (t1, t2) = if horiz { (a.y, a.y2()) } else { (a.x, a.x2()) };
                    out.push(WallOpening {
                        x: if horiz { mid } else { key },
                        y: if horiz { key } else { mid },
                        ft: gap / FTPX,
                        horiz,
                        span1: s1,
                        span2: s2,
                        across1: t1,
                        across2: t2,
                    });
                }
            }
        }
    }
    sort_desc(&mut out, |o| o.ft);
    out
}

// Furniture-scale objects (furniture, wells, glyphs, tubs) standing in a gate's passage, largest first: a stone flanks the road and never
// stands in it. The passage is the gateway rect grown [`PASSAGE_DEPTH_PX`] across the wall, and an object counts where it reaches more than
// [`PASSAGE_CLEAR_MIN_PX`] into it both ways. Buildings and ground cover do not count. A main gate whose break is too wide for
// [`wall_openings`] to count, as a gate range's is, is not covered.
#[must_use]
pub fn passage_blockers(plan: &ParsedPlan) -> Vec<PassageBlocker> {
    let mut out = Vec::new();
    for o in wall_openings(plan) {
        let (x1, y1, x2, y2) = if o.horiz {
            (
                o.span1,
                o.across1 - PASSAGE_DEPTH_PX,
                o.span2,
                o.across2 + PASSAGE_DEPTH_PX,
            )
        } else {
            (
                o.across1 - PASSAGE_DEPTH_PX,
                o.span1,
                o.across2 + PASSAGE_DEPTH_PX,
                o.span2,
            )
        };
        for r in plan
            .furniture
            .iter()
            .chain(&plan.wells)
            .chain(&plan.glyphs)
            .chain(&plan.tubs)
        {
            if min(r.x2(), x2) - max(r.x, x1) > PASSAGE_CLEAR_MIN_PX
                && min(r.y2(), y2) - max(r.y, y1) > PASSAGE_CLEAR_MIN_PX
            {
                out.push(PassageBlocker {
                    x: r.x + r.w / 2.0,
                    y: r.y + r.h / 2.0,
                    w_ft: r.w / FTPX,
                    h_ft: r.h / FTPX,
                    opening_ft: o.ft,
                });
            }
        }
    }
    sort_desc(&mut out, |b| b.w_ft * b.h_ft);
    out
}

// `band` grown by `clear` px on both of its long faces (across the wall's thickness), not at its ends.
fn with_clearance(band: &Rect, clear: f64) -> Rect {
    if band.w >= band.h {
        Rect::new(
            band.x,
            band.y - clear,
            band.w,
            band.h + 2.0 * clear,
            &band.fill,
            -1,
        )
    } else {
        Rect::new(
            band.x - clear,
            band.y,
            band.w + 2.0 * clear,
            band.h,
            &band.fill,
            -1,
        )
    }
}

// Structures overlapping the ink of a compound wall or a court divider - grown by [`WALL_FACE_CLEAR_FT`] on its faces - by more than
// `min_px`, worst first. A wall is a built object with real thickness: a structure stands clear of it, or the wall is drawn as segments
// broken around a structure that is part of it.
//
// The fills that count as a structure hold the privies' color too: without it every privy and shed on the sheets went unchecked. A thing
// has to be named a structure here, where the check of buried marks counts any later shape: much stands on a wall's ink by right (gate
// posts, threshold and boundary stones), and nothing may bury a mark. Before one check's default is copied to another, ask whether the
// two fail the same way.
#[must_use]
pub fn structures_on_walls(plan: &ParsedPlan, min_px: f64) -> Vec<StructureOnWall> {
    let mut out = Vec::new();
    let clear = WALL_FACE_CLEAR_FT * FTPX;
    for s in &plan.structures {
        let mut worst: Option<(f64, &'static str)> = None;
        for band in &plan.wall_bands {
            let ov = overlap_px(s.x, s.y, s.x2(), s.y2(), &with_clearance(band, clear));
            if ov > min_px && worst.is_none_or(|(w, _)| ov > w) {
                // every band the parse keeps is inked in one of the two walls' strokes, so one that is not the compound wall's is a
                // divider's
                let wall = if band.fill == WALL_STROKE {
                    "compound wall"
                } else {
                    "court divider"
                };
                worst = Some((ov, wall));
            }
        }
        if let Some((ov, wall)) = worst {
            out.push(StructureOnWall {
                x: s.x + s.w / 2.0,
                y: s.y + s.h / 2.0,
                w_ft: s.w / FTPX,
                h_ft: s.h / FTPX,
                into_ft: ov / FTPX,
                wall,
            });
        }
    }
    sort_desc(&mut out, |r| r.into_ft);
    out
}

// Does a third building, or a drawn practice ground, stand in the corridor between buildings `i` and `j`, its x-interval `(lo, hi)` and
// y-interval `(near, far)`?
fn blocked(
    (buildings, grounds): (&[Rect], &[&Rect]),
    i: usize,
    j: usize,
    x: (f64, f64),
    y: (f64, f64),
) -> bool {
    let within = |r: &Rect| r.x < x.1 && r.x2() > x.0 && r.y < y.1 && r.y2() > y.0;
    buildings
        .iter()
        .enumerate()
        .any(|(k, r)| k != i && k != j && within(r))
        || grounds.iter().any(|r| within(r))
}

// The kind a drawn practice ground is tagged with.
//
// Research: the practice ground's tag - NONE: the name a sheet tags its practice ground with, deciding nothing about the place
pub const PRACTICE_GROUND: &str = "practice ground";

// Empty gaps of 5 to 30 ft between buildings stacked on a shared edge, largest first. Of two gaps whose middles lie within 15 px of each
// other both ways, only the larger is kept.
//
// Research:
//     its search steps and tolerances - GUESS: no source could speak to it, a value of ours (feature 417 T38 pass N13, 2026-10-25) - 30 (reporting window: 10 ft shared edge, gaps from 5 ft)
//     its salts, guards and sentinels - NONE: they decide nothing about the place - 15 (dedupe radius)
//     its reported gap - GUESS: no source could speak to it, a value of ours, the top of the reporting window above - 90 (upper bound on the reported gap, 30 ft: buildings farther apart are not judged for spacing)
//     a practice ground in the gap - CONVENTION: a drawn practice ground (its rects tagged `practice ground`, 0165's drawing page's swept patch of open ground kept for daily keiko) standing in the corridor is ground laid out for a use, read as a third building there is, not the unbuilt slack the report lists (449 T383: Ochiba's practice ground between its tax archive and the senior retainers' quarters was listed as a loose 29.3 ft kura gap)
#[must_use]
pub fn aligned_gaps(plan: &ParsedPlan) -> Vec<Gap> {
    let b = &plan.buildings;
    let grounds: Vec<&Rect> = plan
        .fills
        .iter()
        .filter(|r| plan.label_kinds.get(&r.pos).map(String::as_str) == Some(PRACTICE_GROUND))
        .collect();
    let laid = (b.as_slice(), grounds.as_slice());
    let mut raw = Vec::new();
    for (i, a) in b.iter().enumerate() {
        for (j, c) in b.iter().enumerate() {
            if i == j {
                continue;
            }
            let ox = min(a.x2(), c.x2()) - max(a.x, c.x);
            if ox >= 30.0 && c.y >= a.y2() && (15.0..=90.0).contains(&(c.y - a.y2())) {
                let (xl, xr) = (max(a.x, c.x), min(a.x2(), c.x2()));
                if !blocked(laid, i, j, (xl, xr), (a.y2(), c.y)) {
                    raw.push(Gap {
                        ft: (c.y - a.y2()) / FTPX,
                        orient: "V",
                        mx: half_sum(xl, xr),
                        my: half_sum(a.y2(), c.y),
                        kura: a.is_kura() || c.is_kura(),
                    });
                }
            }
            let oy = min(a.y2(), c.y2()) - max(a.y, c.y);
            if oy >= 30.0 && c.x >= a.x2() && (15.0..=90.0).contains(&(c.x - a.x2())) {
                let (yl, yr) = (max(a.y, c.y), min(a.y2(), c.y2()));
                if !blocked(laid, i, j, (a.x2(), c.x), (yl, yr)) {
                    raw.push(Gap {
                        ft: (c.x - a.x2()) / FTPX,
                        orient: "H",
                        mx: half_sum(a.x2(), c.x),
                        my: half_sum(yl, yr),
                        kura: a.is_kura() || c.is_kura(),
                    });
                }
            }
        }
    }
    sort_desc(&mut raw, |g| g.ft);
    let mut out: Vec<Gap> = Vec::new();
    for gp in raw {
        if !out
            .iter()
            .any(|o| (gp.mx - o.mx).abs() < 15.0 && (gp.my - o.my).abs() < 15.0)
        {
            out.push(gp);
        }
    }
    out
}

// Tags an aligned gap. A kura needs a gap against fire, so its gap can be too tight or too loose; between wooden buildings only too wide a
// gap is a fault.
//
// Research:
//     its figures guessed on 0116 - GUESS research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: 8 (wooden gap over 8 ft is loose)
//     its loose gap - GUESS research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: 10 (a kura fire-gap over 10 ft is loose)
//     its fire-gap floor - GUESS research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: 6 (a kura fire-gap under 6 ft is too tight, the bottom of the page's 6-10 ft)
#[must_use]
pub fn gap_tag(gap: &Gap) -> &'static str {
    if gap.kura {
        if gap.ft < 6.0 {
            "TIGHT (kura gap <6 ft)"
        } else if gap.ft <= 10.0 {
            "fire-gap OK (kura)"
        } else {
            "LOOSE (kura gap >10 ft)"
        }
    } else if gap.ft <= 8.0 {
        "tight"
    } else {
        "LOOSE (wooden >8 ft)"
    }
}
