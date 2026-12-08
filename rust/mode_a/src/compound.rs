//! What the audit reads of the compound engine (feature 449 T175, `ask:449-engine-order` condition 2): `compound_model`'s three distances
//! and its palette (`KINDS`), and `compound_parts`' three predicates with the box gap they measure by - the ONE rule the draft seats a
//! fire-water tub and a notice board by and the audit holds every sheet to (feature 287, homes H29b). Nothing more of either module:
//! the rest is the drafting engine, the plan's step 3.
//!
//! THE PYTHON IS DELETED: `compound_model.py` and `compound_parts.py` went with T152's rebuild, and the audit's copy of what is here
//! (`pack_audit/engine.py`) with the Python audit, its lockstep retired with it (feature 449 T212; `specs/449-rust-codebase/engine-plan.md`: lockstep tests retire with their Python): this module's own tests pin its behavior, and the pool sweep (`crate::pool_sweep`) puts every pool sheet and red fixture through it. Its claims were carried here by `docs/settings/claims-ports.json`.
//!
//! THE GENERATOR (feature 449 T152): the Mode A compound generator rebuilt in Rust from its derivation
//! (`specs/449-rust-codebase/derivations/T208-compound.md`, judged SOUND and budgeted per pool sheet), never ported - its submodules below,
//! written from the derivation, docs/guidance/maps/buildings.md, docs/guidance/maps/building-programs.md and the pages they cite: the program read from its spec file
//! ([`spec`]), the grid ([`grid`]) and the span search ([`span`]), the buildings and doors seated ([`layout`]), the open ground's sweep
//! ([`ground`]), the parts ([`parts`], [`fixtures`]), the sheet written with its captions declared ([`emit`], [`emit_parts`]) and the command
//! ([`cli`]). The distances and predicates above them are the audit's, and the generator seats by the same ones.
//!
//! Research:
//!     the compound engine's audit rules - NONE: the engine's distances and predicates held as the audit reads them, deciding nothing here that the claims on each do not

pub mod cli;
pub mod emit;
pub mod emit_parts;
pub mod fixtures;
pub mod grid;
pub mod ground;
pub mod layout;
pub mod parts;
pub mod roll;
pub mod span;
pub mod spec;

use l7r_gate_research::Error;

use crate::py::pow_half;
use crate::types::Band;

/// One counted operation of the generator (the crate's `counters` feature; nothing in a drawing build).
pub(crate) fn count(key: &str, n: u64) {
    crate::work_counts::count(key, n);
}

/// One counted operation keyed `<kind>@<f>`, the key built only in the counting build: a drawing build formats nothing.
pub(crate) fn count_at(kind: &str, f: &str, n: u64) {
    #[cfg(feature = "counters")]
    crate::work_counts::count(&format!("{kind}@{f}"), n);
    #[cfg(not(feature = "counters"))]
    let _ = (kind, f, n);
}

/// The size sweep's pairs the generator holds before it writes: the audit's, and the bath under the house.
///
/// Research:
///     size hierarchy - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: the residence the largest domestic building and the small storehouses below the rowhouse, the order only - the generator holds the audit's eleven pairs (a storehouse and the tax archive under the barracks among them) and one more as strictly smaller in area, the bath under the residence; the office hall, residence and rowhouse order is held only as far as the audit's eleven pairs hold it
pub const RANKS: [(&str, &str); 1] = [("bath", "residence")];

/// The knobs the program records, each re-rolled from the sheet's seed by the docs' formula and held to the form recorded.
///
/// # Errors
/// A recorded form the roll does not give.
///
/// Research: several attested forms a knob - CANON: the root CLAUDE.md's research rule (the GM's): several attested forms are a knob rolled from the map's seed, never a choice
pub fn knobs(p: &spec::Program) -> Result<Vec<(String, String)>, Error> {
    let mut out = Vec::new();
    for k in &p.knobs {
        let got = roll::choice(&p.name, &k.key, &k.options)
            .cloned()
            .unwrap_or_default();
        count("rule_check@compound_knob", 1);
        if got != k.value {
            return Err(Error::new(
                "ValueError",
                format!(
                    "the knob {:?} records {:?}, but the sheet's seed rolls {got:?}",
                    k.key, k.value
                ),
            ));
        }
        out.push((k.key.clone(), got));
    }
    Ok(out)
}

/// The compound composed: the knobs held, the spine and gates filed, the buildings and doors seated, the open ground asked, the parts
/// seated, and the size sweep and the privies' zones held.
///
/// # Errors
/// The program refused where a rule cannot hold - never repaired.
pub fn generate(
    p: &spec::Program,
    bands: &[(String, Band)],
) -> Result<(layout::Layout, parts::Seated), Error> {
    let rolled = knobs(p)?;
    let mut l = layout::Layout::new(p);
    l.seat_all(p, bands)?;
    l.seat_doors(p)?;
    ground::open_ground(p, &l)?;
    let mut s = parts::Seated {
        rolls: rolled,
        ..parts::Seated::default()
    };
    fixtures::roji(p, &mut l, &mut s)?;
    parts::bath(p, &mut l, &mut s)?;
    parts::wells(p, &mut l, &mut s)?;
    parts::tubs(p, &mut l, &mut s)?;
    fixtures::privies(p, &mut l, &mut s)?;
    fixtures::board(p, &mut l, &mut s);
    fixtures::tree(p, &mut l, &mut s)?;
    fixtures::practice(p, &mut l, &mut s)?;
    fixtures::garden_sun(p, &l, &s)?;
    composition(p, &l, &s)?;
    Ok((l, s))
}

/// The size sweep's pairs and a privy in each court.
///
/// Research:
///     a privy in each court zone - GUESS research/questions/0101-privies-setchin.drawing.html: the page guesses about one privy to each part of the compound (the barracks, the stables, the servants' row) and records no per-zone rule; the check holds only the minimum that guess implies, a privy in each of the two court zones the divider splits, and passes a program that draws no privy
///     the size ranks before writing - research/questions/0116-the-size-of-a-compound-and-the-rank-of-its-buildings.drawing.html: for each pair of the audit's HIERARCHY and of RANKS, the largest seated building of the smaller kind has less floor area than the largest of the bigger kind, the bath measured by its seated box; the pairs' order is the one their own claims record
fn composition(p: &spec::Program, l: &layout::Layout, s: &parts::Seated) -> Result<(), Error> {
    let area = |kind: &str| -> Option<f64> {
        let mut best: Option<f64> = None;
        for (i, b) in p.buildings.iter().enumerate() {
            if b.kind == kind && l.seats[i].is_some() {
                best = Some(best.map_or(b.w * b.h, |a: f64| a.max(b.w * b.h)));
            }
        }
        if kind == "bath" {
            return s.bath.map(|b| (b.2 - b.0) * (b.3 - b.1));
        }
        best
    };
    for (small, big) in crate::audit::program_rules::HIERARCHY
        .iter()
        .chain(RANKS.iter())
    {
        count("rule_check@compound_ranks", 1);
        if let (Some(a), Some(b)) = (area(small), area(big)) {
            if a >= b {
                return Err(Error::new(
                    "ValueError",
                    format!(
                        "the {small} ({a:.0} sq ft) is not smaller than the {big} ({b:.0} sq ft)"
                    ),
                ));
            }
        }
    }
    for (y0, y1) in [(0.0, p.divider), (p.divider, p.h)] {
        count("rule_check@compound_privies", 1);
        let held = s.privies.iter().any(|pr| {
            let cy = f64::midpoint(pr.bx.1, pr.bx.3);
            y0 <= cy && cy <= y1
        });
        if !held && !s.privies.is_empty() {
            return Err(Error::new(
                "ValueError",
                "a court with no privy - one stands in each zone (0101)".to_owned(),
            ));
        }
    }
    Ok(())
}

/// The sheet written from the composed compound: its text with every caption declared.
///
/// Research:
///     the drawing order - CONVENTION: the grounds, the buildings, then the walls and gates over them (research/questions/0092-compound-walls-neribei-and-tsuijibei.drawing.html), then the small glyphs (research/questions/0090-magistrates-compounds-jinya-and-yamen.drawing.html: small glyphs drawn last), then the captions (research/questions/0242-labels-on-maps-cartographic-label-placement.drawing.html)
#[must_use]
pub fn sheet(p: &spec::Program, l: &layout::Layout, s: &parts::Seated) -> String {
    let mut svg = emit::Svg::new();
    emit::head(&mut svg, p);
    emit::grounds(&mut svg, p, l);
    emit::buildings(&mut svg, p, l);
    emit::frame(&mut svg, p, l);
    emit_parts::parts(&mut svg, s);
    svg.finish()
}

/// A box in feet: `(x, y, x2, y2)`, the engine's `Box`.
pub type FtBox = (f64, f64, f64, f64);

/// How far from its building a fire-water tub may stand (feature 287, homes H29b): the number the audit's `fire_water_adrift` registers
/// - a gutter-fed tub hugs its eaves.
///
/// Research:
///     fire-water tub reach from its building - GUESS: a gutter-fed tub stands within 3.5 ft of its building's eaves; 0100 puts tubs beside a building's door and is silent on the distance.
pub const TUB_MAX_GAP_FT: f64 = 3.5;

/// How far a fire-water tub's center may stand from a door of the building it serves (feature 372 wave 106): research 0100 keeps
/// standing water at a wooden building's ENTRANCE, so a tub stands beside a door. A CONVENTION of this project, the number the audit's
/// `tubs_off_their_doors` registers.
///
/// Research:
///     fire-water tub reach from a door - CONVENTION: a tub's center stands within 10.5 ft of a door of its building, a figure fixed by the kitchen's two tubs beside a 6 ft door; research/questions/0100-fire-and-the-fireproof-storehouses-dozo.drawing.html records how near counts as beside the door, within about 10 ft, as a convention of this project.
pub const TUB_DOOR_MAX_FT: f64 = 10.5;

/// How far from the main gate's opening the compound's notice board may stand (feature 287, homes H29b): the number the audit's
/// `notice_board_adrift` registers. 40 ft since feature 372 wave 104 (it was 20, set while boards stood against the wall).
///
/// Research:
///     board by the gate - GUESS: research/questions/0090-magistrates-compounds-jinya-and-yamen.drawing.html has the notice board within about 15 ft of a gate in the wall, a figure of this project's that no source gives, and does not give one for a board across the road; a board is allowed 40 ft of the opening (feature 372 wave 104), a figure that is ours too, so a board beside the road (0190) can face its gate across the Imperial road's 30 ft (0088)
pub const NOTICE_BOARD_MAX_FT: f64 = 40.0;

/// The Mode A palette: a role, and its (fill, stroke), in the declaration's order (`compound_model.KINDS`; SKILL.md's Palette table).
///
/// Research:
///     the palette's fills - CONVENTION: each palette role's fill and stroke, the slatted granary's pattern among them, is how a sheet shows a building's kind, not its real color.
pub const KINDS: [(&str, (&str, &str)); 8] = [
    ("lord", ("#DDB87A", "#5A3F1E")),
    ("service", ("#C9A57A", "#6B4F2A")),
    ("plain", ("#E8D2A8", "#6B4F2A")),
    ("kura", ("#F2EFE4", "#4A3318")),
    // 0098's raised timber storehouse (takakura): slatted walls on posts, the hand sheets' form (feature 374 wave 128)
    ("takakura", ("url(#granary-slats)", "#5A3F1E")),
    ("shrine", ("#C9876C", "#6B2A18")),
    ("cell", ("#B89868", "#5C4318")),
    ("dark", ("#8C6F3E", "#4A3318")),
];

/// The fill of a palette role (`KINDS[role][0]`); a role the palette does not name is the Python's `KeyError`, which no caller asks.
#[must_use]
pub fn fill(role: &str) -> &'static str {
    KINDS
        .iter()
        .find(|(k, _)| *k == role)
        .map_or("", |(_, (f, _))| f)
}

/// The clear distance between two boxes (0 where they touch or overlap), as the engine's `_gap` takes it: `(dx * dx + dy * dy) ** 0.5`,
/// libm's `pow` and not a square root ([`pow_half`]).
#[must_use]
pub fn gap(a: FtBox, b: FtBox) -> f64 {
    let dx = crate::py::max(crate::py::max(b.0 - a.2, a.0 - b.2), 0.0);
    let dy = crate::py::max(crate::py::max(b.1 - a.3, a.1 - b.3), 0.0);
    pow_half(dx * dx + dy * dy)
}

/// THE ONE PREDICATE of `fire_water_adrift` (feature 287, homes H29b), in feet: a fire-water tub's CENTER stands within [`TUB_MAX_GAP_FT`]
/// of the building whose gutter feeds it.
#[must_use]
pub fn tub_by_its_eaves(tub: (f64, f64), host: FtBox) -> bool {
    gap((tub.0, tub.1, tub.0, tub.1), host) <= TUB_MAX_GAP_FT
}

/// THE ONE PREDICATE of `tubs_off_their_doors` (feature 372 wave 106), in feet: a fire-water tub's CENTER stands within [`TUB_DOOR_MAX_FT`]
/// of the center of one of its building's doors - research 0100's water kept at the entrance.
#[must_use]
pub fn tub_by_its_door(tub: (f64, f64), doors: &[(f64, f64)]) -> bool {
    doors
        .iter()
        .any(|&(dx, dy)| crate::py::hypot(tub.0 - dx, tub.1 - dy) <= TUB_DOOR_MAX_FT)
}

/// THE ONE PREDICATE of `notice_board_adrift` (feature 287, homes H29b), in feet: the nearest edge of the board's box stands within
/// [`NOTICE_BOARD_MAX_FT`] of the middle of a gate opening.
#[must_use]
pub fn board_by_a_gate(board: FtBox, openings: &[(f64, f64)]) -> bool {
    openings
        .iter()
        .any(|&(ox, oy)| gap((ox, oy, ox, oy), board) <= NOTICE_BOARD_MAX_FT)
}

#[cfg(test)]
mod gen_tests;
#[cfg(test)]
mod gen_tests_draw;
#[cfg(test)]
mod gen_tests_ground;
#[cfg(test)]
mod gen_tests_parts;
#[cfg(test)]
mod gen_tests_seat;

#[cfg(test)]
mod tests {
    use super::{board_by_a_gate, fill, gap, tub_by_its_door, tub_by_its_eaves};

    #[test]
    #[expect(clippy::float_cmp, reason = "each figure is the Python's to the bit")]
    fn the_predicates_measure_as_the_engine_s() {
        assert_eq!(gap((0.0, 0.0, 1.0, 1.0), (4.0, 5.0, 6.0, 6.0)), 5.0);
        assert_eq!(gap((0.0, 0.0, 1.0, 1.0), (0.5, 0.5, 2.0, 2.0)), 0.0);
        assert!(tub_by_its_eaves((0.0, 3.5), (0.0, 0.0, 0.0, 0.0)));
        assert!(!tub_by_its_eaves((0.0, 3.6), (0.0, 0.0, 0.0, 0.0)));
        assert!(tub_by_its_door((0.0, 0.0), &[(30.0, 0.0), (10.5, 0.0)]));
        assert!(!tub_by_its_door((0.0, 0.0), &[]));
        // the audit's 40 ft (feature 372's choice, a GUESS; 0090's drawing page still says ~15 ft, restated by 449 T425)
        assert!(board_by_a_gate((40.0, 0.0, 41.0, 1.0), &[(0.0, 0.0)]));
        assert!(!board_by_a_gate((40.1, 0.0, 41.0, 1.0), &[(0.0, 0.0)]));
        assert_eq!((fill("kura"), fill("nothing")), ("#F2EFE4", ""));
    }
}
