// The seat: where the settlement sits on the field's margin, its back to the wind, ranked with the margins the house seating falls
// back down - and the brook's fords, the only places a later way crosses it - decided once, drawn nowhere.
//
// Research:
//     the seat - NONE: the stage's machinery; each rule's claim is at the unit that keeps it

use std::collections::HashMap;
use std::fmt;

use crate::field::fan::Pt;

pub mod exit;
pub mod fords;
pub mod index;
pub mod margins;

// Why no margin seats the settlement, even backed to the hill off the wind or asked for its way out from its band's ends: refused
// by name, and the roll with it - no map is drawn of a hamlet with no seat (`driver::whole`).
#[derive(Debug, PartialEq, Eq)]
pub struct SeatRefused(pub String);

impl fmt::Display for SeatRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// A wall the way out keeps off: a ring and the margin it is kept by (feet).
pub type Wall = (Vec<Pt>, f64);

// What the seat is handed by the driver.
#[derive(Clone)]
pub struct SeatIn {
    // The canvas's width and height (feet).
    pub canvas: Pt,
    // The fall of the land, a unit vector.
    pub fall: Pt,
    // The wind, a unit vector pointing to where it comes from.
    pub wind: Pt,
    // The map's own wind where the back is handed another way than `wind` (a polder's landward shore): the wind the belt's room is
    // asked of; none where the back is the wind's.
    pub belt_wind: Option<Pt>,
    // Whether the settlement shelters behind a village belt (a clustered village's), so the seat asks room for it; a row or a
    // scattered settlement keeps none.
    pub belt: bool,
    // The dot of a margin's back with the wind at or past which the back faces it (`driver::plan`'s `WIND_BACK_MIN_DOT`).
    pub back_min_dot: f64,
    // The field's outline.
    pub outline: Vec<Pt>,
    // The band's half-depth and half-length (feet; `driver::plan`'s `band_extent`, which the canvas is sized by too).
    pub band: Pt,
    // The dry plots' rings.
    pub plots: Vec<Vec<Pt>>,
    // The wet toe below the fields, where the roll lays one.
    pub toe: Vec<Pt>,
    // Whether the toe stops at the fields' lower corners (a comb's fan), so a band's rim is asked it too; a polder's
    // toe spans its ring and is asked at the band's samples alone.
    pub toe_rim: bool,
    // A tail pond's reed fringes.
    pub reeds: Vec<Vec<Pt>>,
    // The brook's course as first laid.
    pub brook: Vec<Pt>,
    // The way out's walls: the wet ground grown by the lane, the outline, the pond's ring at its berth.
    pub walls: Vec<Wall>,
    // The way out's water lines that are no stream: the drain's run off the map, the field's ditches and the farm channels.
    pub lines: Vec<(Pt, Pt)>,
    // The streams' courses, gapped at the fords for the way out and for every later way.
    pub streams: Vec<Vec<Pt>>,
    // The fords' spacing along the brook, half-length (feet) and the bend past which a reach is no crossing place (degrees).
    pub ford: (f64, f64, f64),
}

// The seat on one margin: its center, its along and away units, the band's half-extents, the anchor, and whether its back is
// off the wind.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    // The band's center.
    pub center: Pt,
    // The unit along the margin.
    pub along: Pt,
    // The unit away from the field, the back.
    pub out: Pt,
    // The band's half-length along the margin and half-depth away from it (feet).
    pub band: Pt,
    // The margin's midpoint.
    pub anchor: Pt,
    // Whether the back is off the wind.
    pub offwind: bool,
    // Whether the settlement keeps a village belt's ground behind the band (`SeatIn::belt`).
    pub belt: bool,
}

// What the seat decided: the chosen frame and its ladder, the fords, and the watercourses every later way is routed
// against.
#[derive(Debug)]
pub struct Seated {
    // The chosen margin's frame, then the ladder's, best first.
    pub frames: Vec<Frame>,
    // The fords along the brook.
    pub fords: Vec<Pt>,
    // The streams' segments gapped at the fords.
    pub stream_segs: Vec<(Pt, Pt)>,
    // The counted operations.
    pub counts: HashMap<String, u64>,
}

pub use crate::counts::tally;

// Where along its band a walled-in seat is asked for its way out once no margin is left, in half-lengths either side of its center.
//
// Research:
//     the way out from the band's ends - GUESS research/questions/0081-village-lanes.drawing.html: lanes keep to dry ground and the page is silent on which point of a cluster its way out leaves from; 0.6 of the half-length either side of the center, the stations the band's ground is sampled at (`margins::SAMPLE_ALONG`)
pub const BAND_EXITS: [f64; 2] = [-0.6, 0.6];

// The walled-in seats that have a dry way out from a station of their band (`BAND_EXITS`), in the order the ranking held them.
//
// Research:
//     a seat astride the brook leaves by its open bank - GUESS research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html#seat-astride-brook-windward-corner: a hamlet whose fall runs square across its wind, once every other site beside its fields is refused, takes the windward corner at the head of its fields astride the brook, its track leaving by the open bank; research/questions/0081-village-lanes.drawing.html keeps lanes on dry ground and does not say where a cluster's way out starts, so a band whose center falls in the pocket between the brook, the intake's feeder and the field's corner, the rest of it on open ground, is asked from its band's two stations, and only once no margin is left, each refused or walled in at its center and the hill-backed seat asked where a fall runs into the wind - 8 of 41,000 sweep rolls took it while the toe climbed the windward flank (measured 2026-11-24); none since 449 T432 cut the toe at the fields' lower corners (0 of the same 41,000 rolls, measured 2026-11-25), kept for a site walled in at its center
fn open_at_an_end(
    shut: Vec<Frame>,
    way: &mut exit::Exit,
    counts: &mut HashMap<String, u64>,
) -> Vec<Frame> {
    shut.into_iter()
        .filter(|f| {
            BAND_EXITS.iter().any(|t| {
                let at = (
                    f.center.0 + f.along.0 * f.band.0 * t,
                    f.center.1 + f.along.1 * f.band.0 * t,
                );
                way.has_exit(at, counts)
            })
        })
        .collect()
}

// The seat: the fords opened first, every later way gapped at them; the candidate margins refused and ranked; the head given a
// dry way out of the frame, the next margin taken where it has none; where none is left, the walled-in seats asked again from
// their bands' ends (`open_at_an_end`).
//
// # Errors
// `SeatRefused` where no margin keeps every rule.
//
// Research:
//     a walled-in head gives way - research/questions/0081-village-lanes.drawing.html: lanes keep to dry ground, so a margin whose seat has no dry way out of the frame from its center is dropped and the next in the ranking taken; once none is left the dropped seats are asked again from their bands' ends (`open_at_an_end`), and one with a way out there is kept
//     the fords before the seat - research/questions/0035-villages-beside-their-stream-one-bank-or-both.drawing.html: a way crosses the brook only at a crossing place, so the seat's way out is asked of the brook gapped at them
//     the back to the hill where the wind cannot be backed - GUESS research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: where a map declares a fall toward the wind, no margin is both high and windward, so the cluster takes the high, dry one, its back to the hill and off the wind - once no margin facing the wind is left, each refused or its seat walled in, the margins are ranked again (a fall square across the wind, to its floating point's slack, is not one toward it) with the high side as the wind's, each seat recorded off the wind; its belt still on the windward side, between the houses and the paddy (`margins::ranked`); where the hill-backed ranking leaves none either, the seats walled in at their centers, of both rankings, are asked from their bands' ends, the wind-facing ones first (`open_at_an_end`)
pub fn seat(inp: &SeatIn) -> Result<Seated, SeatRefused> {
    let mut counts = HashMap::new();
    let (spacing, half, bend) = inp.ford;
    let fords = fords::fords(&inp.brook, spacing, half, bend, &mut counts);
    let stream_segs = fords::gapped(&inp.streams, &fords, half, &mut counts);
    let (mut ranked, stopped) = margins::ranked(inp, None, &mut counts);
    // The back to the hill where no margin can turn it to the wind: the margins are ranked again as if the wind came down from the
    // high side, each seat recorded off the wind. Only a fall toward the wind is given this: a rolled fall runs away from it or
    // square across it, and under such a fall a map whose margins facing the wind are all refused is refused by name, never seated
    // off the wind. A fall square across the wind is no fall toward it, whichever way its dot with the wind rounds
    // (`margins::SQUARE_EPS`), or the rounding of a bearing would decide whether a hamlet backs the hill.
    let mut hill = inp.fall.0 * inp.wind.0 + inp.fall.1 * inp.wind.1 > margins::SQUARE_EPS;
    let mut shut: Vec<Frame> = Vec::new();
    let mut lines = inp.lines.clone();
    lines.extend(stream_segs.iter().copied());
    let mut way = exit::Exit::new(&inp.walls, &lines, inp.canvas, &mut counts);
    loop {
        while let Some(head) = ranked.first() {
            if way.has_exit(head.center, &mut counts) {
                break;
            }
            shut.push(ranked.remove(0));
        }
        // The margins are ranked with their backs to the hill only once no margin facing the wind is left, walled in or refused:
        // ranked so only when the first ranking kept none, a site whose one kept margin has no dry way out would be refused with
        // its high margin never tried.
        if !ranked.is_empty() || !hill {
            break;
        }
        hill = false;
        let uphill = SeatIn {
            wind: (-inp.fall.0, -inp.fall.1),
            ..inp.clone()
        };
        // the belt still stands against the map's own wind, on the windward side
        ranked = margins::ranked(&uphill, Some(inp.wind), &mut counts)
            .0
            .into_iter()
            .map(|f| Frame { offwind: true, ..f })
            .collect();
    }
    let mut walled = shut.len();
    if ranked.is_empty() {
        // The way out is asked of the band's ends once nothing is left: a seat's center can stand in the pocket between the brook,
        // the feeder and the field while its band lies on open ground either side.
        ranked = open_at_an_end(shut, &mut way, &mut counts);
        walled -= ranked.len();
    }
    if ranked.is_empty() {
        let [frame, belt, toe, field, reeds, back] = stopped;
        return Err(SeatRefused(format!(
            "no field margin turns its back to the wind clear of the dry hem, the toe and the canvas edge (of the margins facing it: \
             {frame} off the frame, {belt} with the belt off the canvas, {toe} on the toe, {field} on the field, {reeds} in the reeds, \
             {back} with crop behind, {walled} walled in)"
        )));
    }
    tally(&mut counts, "write@frames", 8 * ranked.len() as u64 + 3);
    Ok(Seated {
        frames: ranked,
        fords,
        stream_segs,
        counts,
    })
}

#[cfg(test)]
mod tests;
