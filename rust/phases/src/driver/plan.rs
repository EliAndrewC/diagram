// The site plan: what is settled before anything is placed - the canvas from the acreage and the seat's room, the fall and the
// water frame's 21 knobs (`water_frame::roll_plan`), the fan's own rolls and a dike-pond's forms.
//
// Research:
//     the plan's rolls - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: each knob's form rolled per hamlet from the seed, only where the map's form uses it

use std::collections::BTreeMap;

use super::spec::Spec;
use crate::pyrand::knob_rng;
use crate::water_frame::{admitted, roll_plan};

// The water frame's 21 knobs in the order they roll, each with its table (a table's weights its repeated entries) and branch.
//
// Research:
//     the knobs' tables - GUESS: the tables no page cited here speaks to (`water_sink`, `bamboo`, `grove_sides`, `grove_flank`, `well_siting`, `manure_form`, the copse's and the notice board's siting, `plot_size`'s three sizes and their weights, and `lane_web`'s two forms at even odds), rolled per hamlet as the deleted `hamletgen/consts*.py` held them (feature 444 T19); a table a page records is cited below
//     the row's leeward groves - research/questions/0033-row-villages-resson.drawing.html, research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: `row_shelter` is a row village's roll, at even odds, between its leeward row drawn with full groves like the row across the street (`own_grove`) and drawn after the farm the row across already shelters, its windward grove thin (`sheltered`) - both forms on 0033's page, the even odds a GUESS there; neither is a village shelter belt, every row farm keeping a grove of its own and no belt drawn for a row or a scattered settlement (0031)
//     a row's line, sides and wells - GUESS research/questions/0033-row-villages-resson.drawing.html: a row along a street laid out first or along the paddy's dry edge (`row_line`), its farms on one side of the street or on both (`row_sides`), a well at every farm or wells shared along the street (`row_water`), each rolled per settlement at even odds, the even odds a GUESS there
//     a hamlet's plot size rolled - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: a hamlet chooses its plot size by chance from a table of its own, its plots never laid out in even rows (`plot_size`; the table's sizes and weights the GUESS above)
//     the intake and the brook's side - GUESS research/questions/0059-where-the-ditch-leaves-the-brook-the-intake-and-its-weir-toshuko-and-seki.drawing.html: whether a hamlet has a weir or a bare mouth chosen at random with even odds (`intake`), a GUESS there; and which side of the fan the brook runs down (`brook_side`), the left or the right at even odds as the page's 1:2:1 has its two sides - the side alone is rolled here, whether the intake stands on that shoulder or at the center of the head being the field stage's `intake_place` (`driver.rs` `FIELD_KNOBS`, shoulder or center at even odds), the two together the page's left, center and right at 1:2:1
//     the lane web on no scattered settlement - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: a scattered settlement draws no lanes among its farms, so `lane_web` is rolled only for a clustered or a row settlement (`not_dispersed`)
//     the farm water - GUESS: research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html records a channel or a well at even odds as a guess
//     the grain drift - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: eight degrees either way on a hamlet's
//     the cluster's shape - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: the lump and the line along a levee or a road are the attested forms (round, elongated); the crescent a GUESS there
//     the lane forms - GUESS: research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html records the spine, the T, the Y and the cross as guesses
//     the settlement form's shares - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: half clustered, three in ten scattered, two in ten as rows
// no setting: `medium` here is a size of field, no effort
pub const KNOBS: [(&str, &[&str], &str); 21] = [
    (
        "settlement_form",
        &[
            "nucleated",
            "nucleated",
            "nucleated",
            "nucleated",
            "nucleated",
            "dispersed",
            "dispersed",
            "dispersed",
            "linear",
            "linear",
        ],
        "all",
    ),
    (
        "cluster_shape",
        &["round", "round", "elongated", "crescent"],
        "all",
    ),
    ("water_sink", &["pond", "pond", "offmap"], "all"),
    ("lane_skeleton", &["spine", "T", "Y", "cross"], "all"),
    ("lane_web", &["alleys", "back_lane"], "not_dispersed"),
    (
        "bamboo",
        &["homestead", "homestead", "thicket", "both", "none"],
        "all",
    ),
    (
        "grove_sides",
        &["2", "2", "2", "2", "2", "3", "3", "3", "4", "4"],
        "not_nucleated",
    ),
    ("grove_flank", &["-1", "1"], "not_nucleated"),
    ("row_line", &["street", "edge"], "linear"),
    ("row_sides", &["one", "both"], "linear"),
    ("row_water", &["own", "shared"], "linear"),
    ("row_shelter", &["own_grove", "sheltered"], "linear"),
    ("well_siting", &["lane", "cluster"], "all"),
    ("farm_water", &["channel", "well"], "dispersed"),
    ("manure_form", &["heap", "pit"], "all"),
    ("copse_siting", &["among_the_houses"], "all"),
    ("kosatsuba_siting", &["frontage"], "all"),
    (
        "plot_size",
        &["small_irregular", "medium", "medium", "large_block"],
        "all",
    ),
    ("grain_drift", &["-8", "-4", "0", "0", "4", "8"], "all"),
    ("intake", &["weir", "open"], "brook"),
    ("brook_side", &["1", "-1"], "brook"),
];

// The polder archetypes: the two kinds of field diked out of standing water.
//
// Research:
//     the polder archetypes - research/questions/0019-polders-fields-diked-against-the-fluctuating-water-weitian-waju.drawing.html: the rice polder and the dike-pond block, both fields diked out of standing water, each laying out its inside its own way - the rice polder on a surveyed grid, the dike-pond block as a mosaic or a chessboard of ponds
pub const POLDERS: [&str; 2] = ["polder_grid", "mulberry_dike_fishpond"];

// A dike-pond block's arrangement, rolled where the spec is silent.
//
// Research:
//     the dike-pond's layout - research/questions/0019-polders-fields-diked-against-the-fluctuating-water-weitian-waju.drawing.html: two layouts recorded, a mosaic and a chessboard (`grid`), the mosaic about two hamlets in three - the odds a GUESS there
const POND_LAYOUTS: [&str; 3] = ["mosaic", "mosaic", "grid"];
// Research:
//     the dike crop's shares - research/questions/0026-mulberry-and-other-crops-on-pond-dikes-sangji-guoji.drawing.html: half the hamlets plant mulberry, a third fruit and a sixth tea, a GUESS - three, two and one of six, one crop to a hamlet
const DIKE_CROPS: [&str; 6] = ["mulberry", "mulberry", "mulberry", "fruit", "fruit", "tea"];
// What a dike-pond block's leftover parcels hold.
//
// Research:
//     the leftover parcels - GUESS: the page silent on them; rice or pond at even odds (the deleted `LEFTOVER_FORMS`)
const LEFTOVER_FORMS: [&str; 2] = ["rice", "pond"];
// Whether a dike-pond hamlet keeps a fry-pond village.
//
// Research:
//     the fry ponds - GUESS: the page silent on them; one dike-pond hamlet in four (the deleted `FRY_FORMS`)
const FRY_FORMS: [&str; 4] = ["none", "none", "none", "fry_village"];
// Research:
//     the fan's aspect - GUESS: rolled per hamlet from its table (the deleted `FAN_ASPECTS`)
const FAN_ASPECTS: [f64; 5] = [0.88, 0.95, 1.0, 1.08, 1.16];
// The head race's lead (ft from the intake to the division), rolled.
//
// Research:
//     the head race's lead - GUESS: rolled per hamlet from its table (the deleted `HEAD_RACE_LEAD`)
const HEAD_LEAD: [f64; 3] = [80.0, 105.0, 130.0];
// The ground a homestead takes (ft square), sizing the settlement's band.
//
// Research:
//     band area - CONVENTION: a square of 104 ft a side for each household (some 305 tsubo), the room the maps need to seat their houses and not the size of a lot, as research/questions/0285-how-big-was-a-farmhouses-lot-in-a-clustered-village.drawing.html records it; it stands above the typical lot of about 90-180 tsubo (research/questions/0285-how-big-was-a-farmhouses-lot-in-a-clustered-village.html); households times this squared
const HOMESTEAD_GROUND_FT: f64 = 104.0;
// The seat's standoff off the field (ft), one part of the room the canvas keeps on every side (`seat_room`).
//
// Research:
//     the seat's room - GUESS: the deleted `SEAT_STANDOFF` 12 ft and `BELT_REACH` 146 ft, the belt's band 100 ft deep inside the drawn 80 to 120 ft (0071), a convention
const SEAT_STANDOFF: f64 = 12.0;
// The shelter belt's reach behind the windward fringe (ft).
//
// Research:
//     the belt's reach - research/questions/0072-shelter-belts-on-a-villages-windward-side-bofurin.drawing.html: a stand within 150 ft of a farmhouse on a hamlet's; 146 ft, the deleted `BELT_REACH`, read as the room the canvas keeps past the band for it (`seat_room`)
const BELT_REACH: f64 = 146.0;
// A fan's overhang of its square, carried on every side of the canvas.
//
// Research:
//     the fan's overhang - GUESS: 0.22, the largest measured 0.20 with a plot row's margin (the deleted `FAN_OVERHANG`)
const FAN_OVERHANG: f64 = 0.22;
// How far a seat's back may turn from the wind and still count as facing it: the least dot product of the two, the cosine of 45
// degrees.
//
// Research:
//     the back to the wind - GUESS research/questions/0072-shelter-belts-on-a-villages-windward-side-bofurin.drawing.html: the settlement laid out with its back to the wind, the page giving no tolerance; within 45 degrees, carried from the deleted Python `WIND_BACK_MIN_DOT`; it gates the seat's margin, not the fall
pub const WIND_BACK_MIN_DOT: f64 = std::f64::consts::FRAC_1_SQRT_2;

// Research:
//     the plan - NONE: the record's type
#[derive(Debug, Clone)]
pub struct Plan {
    pub name: String,
    pub seed: i64,
    pub households: u32,
    pub archetype: String,
    pub windward: String,
    pub down_deg: f64,
    pub water_flow: f64,
    pub rolled: BTreeMap<String, String>,
    pub fan_aspect: f64,
    pub head_lead: f64,
    pub offtakes: (Vec<f64>, Vec<f64>),
    pub w: f64,
    pub h: f64,
    pub pins: BTreeMap<String, String>,
    // A dike-pond block's arrangement, dikes' crop, leftover parcels and fry ponds ("grid", "mulberry", "rice", "none" on any other field).
    pub pond_layout: String,
    pub dike_crop: String,
    pub leftover: String,
    pub fry_form: String,
    // The water frame's counted work (`water_frame::roll_plan`'s), the plan being stage 1.
    pub counts: std::collections::HashMap<String, u64>,
}

impl Plan {
    // A rolled knob's form, as its table holds it.
    //
    // Research:
    //     the knob's form - NONE: a lookup of what was rolled
    #[must_use]
    pub fn knob(&self, name: &str) -> &str {
        self.rolled.get(name).map_or("", String::as_str)
    }
}

fn pick<T: Copy>(seed: i64, name: &str, table: &[T]) -> T {
    table[knob_rng(seed, name).randbelow(u32::try_from(table.len()).unwrap_or(u32::MAX)) as usize]
}

// The delivery-ditch fractions of each canal by household band.
//
// Research:
//     delivery-ditch count and fractions - GUESS: no source could speak to it, a value of ours (feature 417 T36 pass P7, 2026-10-25); 2, 3 or 4 by household band
#[must_use]
pub fn offtakes_for(households: u32) -> (Vec<f64>, Vec<f64>) {
    if households < 11 {
        (vec![0.36, 0.93], vec![0.55])
    } else if households < 21 {
        (vec![0.30, 0.62, 0.93], vec![0.55])
    } else {
        (vec![0.26, 0.52, 0.78, 0.93], vec![0.6])
    }
}

// The settlement band's half-depth and half-length (ft) by its households and cluster shape.
//
// Research:
//     band aspect by shape - GUESS: no source could speak to it, a value of ours (feature 417 T36 pass P7, 2026-10-25); round 2.2, crescent and split 3, elongated 5
//     band floors and caps - GUESS: no source could speak to it, a value of ours (feature 417 T36 pass P7, 2026-10-25); half-depth 112 to 300 ft, half-length 240 to 1,100 ft
#[must_use]
pub fn band_extent(households: u32, shape: &str) -> (f64, f64) {
    let asp = match shape {
        "round" => 2.2,
        "elongated" => 5.0,
        _ => 3.0,
    };
    let area = f64::from(households) * HOMESTEAD_GROUND_FT * HOMESTEAD_GROUND_FT;
    let dep = (area / (asp * std::f64::consts::PI))
        .sqrt()
        .clamp(112.0, 300.0);
    let lat = (area / (std::f64::consts::PI * dep)).clamp(240.0, 1100.0);
    (dep, lat)
}

// Whether a settlement of this form shelters behind a village belt: a clustered village does; a row or a scattered settlement,
// its farms each in a grove of its own, does not.
//
// Research:
//     the belt a clustered village's alone - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: where farms carry their own groves no village shelter belt is drawn - a scattered or a row settlement draws a grove at each farm, a clustered village shelters behind one belt at its edge; a form this table does not name (a hand-written spec's) keeps the belt, the stage's behavior before 449 T417
#[must_use]
pub fn keeps_belt(form: &str) -> bool {
    !matches!(form, "linear" | "dispersed")
}

// The room the canvas keeps beyond the fan on every side, for the seat with its belt where the settlement keeps one.
//
// Research:
//     the seat's room - GUESS: a closed-form bound from the seat's own quantities - its depth and standoff, then the farther of its half-length and its windward fringe plus the belt's reach
//     no belt's reach for a row or a scattered settlement - research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: no village shelter belt is drawn where farms carry their own groves, so the canvas keeps no belt's reach round its seat (`keeps_belt`, 449 T417); the windward fringe alone, the same GUESS bound without the belt
#[must_use]
pub fn seat_room(households: u32, shape: &str, belt: bool) -> f64 {
    let (dep, lat) = band_extent(households, shape);
    let reach = if belt { BELT_REACH } else { 0.0 };
    dep + SEAT_STANDOFF + lat.max(WIND_BACK_MIN_DOT * lat + dep + reach)
}

// The canvas's side (ft): the field's square from its acreage, the fan's overhang and the seat's room all round, to 50 ft.
//
// Research:
//     the canvas - GUESS: a fan fills about 40% of its own box (the deleted `canvas_for`), the span doubled and rounded to 50 ft; working ground the crop cuts away
#[must_use]
pub fn canvas_side(households: u32, shape: &str, belt: bool) -> f64 {
    let field = f64::from(households) * crate::field::ACRES_PER_HOUSEHOLD * 43_560.0;
    let span = ((field / 0.40).sqrt() * 2.0 / 50.0).round() * 50.0;
    ((span * (1.0 + 2.0 * FAN_OVERHANG) + 2.0 * seat_room(households, shape, belt)) / 50.0).round()
        * 50.0
}

// A rolled knob's form, or `or` where it was not rolled.
//
// Research:
//     the knob's form - NONE: a lookup of what was rolled
fn rolled_or<'a>(rolled: &'a BTreeMap<String, String>, name: &str, or: &'a str) -> &'a str {
    rolled.get(name).map_or(or, String::as_str)
}

// Research:
//     the fall backs the wind - DEVIATION research/questions/0031-clustered-and-scattered-villages-shuson-sanson.drawing.html: a rolled fall only from the falls that leave a windward margin (`water_frame::admitted`)
//     regional wind - research/questions/0072-shelter-belts-on-a-villages-windward-side-bofurin.drawing.html: the northwest unless declared
//     water flow follows the fall - DEVIATION research/questions/0054-which-way-water-flows-and-how-channels-bend-and-join.drawing.html: a hamlet's bearing taken from its land's fall unless the hamlet declares one (`Spec::water_flow`), a declared one standing only within the page's strict 90 degrees of the fall (`spec::follows`); against a declared fall the spec is refused (`spec::parse`), against a rolled one see the next claim
//     a declared bearing off a rolled fall - GUESS: research/questions/0054-which-way-water-flows-and-how-channels-bend-and-join.drawing.html silent on which yields when a hamlet declares its bearing, leaves its fall to the roll, and the roll lands 90 degrees or more off it; the bearing yields and the water runs down the rolled fall, so the page's bound holds (no water with a net uphill run) and the hamlet is still drawn - the easier route, taken over rolling a fall to fit (a polder under a northwest wind admits two falls, east and north, and a bearing to the southwest fits neither, so a second rule would still be owed) and over refusing a spec for what its seed rolled; no pool spec declares a bearing and all five declare their fall, so the case meets no map (measured 2026-11-24, feature 449 T416)
//     no brook knobs on a polder - research/questions/0019-polders-fields-diked-against-the-fluctuating-water-weitian-waju.drawing.html: a polder diked out of standing water has no brook, so no intake or brook side is rolled
//     the field's archetype - DEVIATION research/questions/0019-polders-fields-diked-against-the-fluctuating-water-weitian-waju.drawing.html: a polder drawn only when the map asks for one, only the valley fan dealt at random - the polder and the dike-pond attested, their random dealing a known gap
#[must_use]
pub fn plan(spec: &Spec) -> Plan {
    let archetype = spec
        .field_archetype
        .clone()
        .unwrap_or_else(|| "valley_paddy".to_owned());
    let windward = spec.windward.clone().unwrap_or_else(|| "NW".to_owned());
    let polder = POLDERS.contains(&archetype.as_str());
    let pinned = |name: &str| -> Option<String> {
        match name {
            "settlement_form" => spec.settlement_form.clone(),
            "water_sink" => spec.water_sink.clone(),
            "intake" => spec.intake.clone(),
            "brook_side" => spec.brook_side.map(|s| s.to_string()),
            _ => spec.pins.get(name).cloned(),
        }
    };
    let forms: Vec<String> = pinned("settlement_form").map_or_else(
        || KNOBS[0].1.iter().map(|s| (*s).to_owned()).collect(),
        |p| vec![p],
    );
    let knobs: Vec<(String, u32, bool, String)> = KNOBS
        .iter()
        .map(|(name, table, branch)| {
            let branch = match (*branch, polder) {
                ("brook", true) => "off",
                ("brook", false) => "all",
                (b, _) => b,
            };
            (
                (*name).to_owned(),
                u32::try_from(table.len()).unwrap_or(u32::MAX),
                pinned(name).is_some(),
                branch.to_owned(),
            )
        })
        .collect();
    let (fall, picks, counts) = roll_plan(
        spec.seed,
        &admitted(&windward, polder),
        spec.down_deg.is_some(),
        &forms,
        &knobs,
    );
    let down_deg = spec.down_deg.or(fall).unwrap_or(0.0);
    let rolled: BTreeMap<String, String> = KNOBS
        .iter()
        .zip(&picks)
        .enumerate()
        .map(|(i, ((name, table, _), pick))| {
            let v = if i == 0 {
                forms[pick.map_or(0, |k| k as usize).min(forms.len() - 1)].clone()
            } else {
                pinned(name).unwrap_or_else(|| (*table)[pick.map_or(0, |k| k as usize)].to_owned())
            };
            ((*name).to_owned(), v)
        })
        .collect();
    let dikepond = archetype == "mulberry_dike_fishpond";
    let form = |given: &Option<String>, name: &str, table: &[&str], other: &str| -> String {
        if dikepond {
            given
                .clone()
                .unwrap_or_else(|| pick(spec.seed, name, table).to_owned())
        } else {
            other.to_owned()
        }
    };
    let pond_layout = form(&spec.pond_layout, "pond_layout", &POND_LAYOUTS, "grid");
    let dike_crop = form(&spec.dike_crop, "dike_crop", &DIKE_CROPS, "mulberry");
    let leftover = form(&spec.leftover, "leftover", &LEFTOVER_FORMS, "rice");
    let fry_form = form(&None, "fry_form", &FRY_FORMS, "none");
    let side = canvas_side(
        spec.households,
        rolled_or(&rolled, "cluster_shape", "crescent"),
        keeps_belt(rolled_or(&rolled, "settlement_form", "")),
    );
    Plan {
        name: spec.name.clone(),
        seed: spec.seed,
        households: spec.households,
        archetype,
        windward,
        down_deg,
        // a declared bearing stands within 90 degrees of the fall; off a ROLLED fall it yields to the fall (the claim above:
        // 0054 silent on which yields, its bound kept and the hamlet drawn; parse refuses the pair when both are declared)
        water_flow: spec
            .water_flow
            .filter(|w| crate::driver::spec::follows(*w, down_deg))
            .unwrap_or(down_deg),
        fan_aspect: pick(spec.seed, "fan_aspect", &FAN_ASPECTS),
        head_lead: pick(spec.seed, "head_lead", &HEAD_LEAD),
        offtakes: offtakes_for(spec.households),
        w: side,
        h: side,
        rolled,
        pins: spec.pins.clone(),
        pond_layout,
        dike_crop,
        leftover,
        fry_form,
        counts,
    }
}

#[cfg(test)]
mod tests {
    use super::{band_extent, canvas_side, keeps_belt, offtakes_for, plan, seat_room};
    use crate::driver::spec::parse;

    #[test]
    fn the_canvas_holds_the_fan_and_the_seat_s_room() {
        assert_eq!(offtakes_for(10).0.len(), 2);
        assert_eq!(offtakes_for(15).0.len(), 3);
        assert_eq!(offtakes_for(25).0.len(), 4);
        let (dep, lat) = band_extent(15, "round");
        assert!((112.0..=300.0).contains(&dep) && (240.0..=1100.0).contains(&lat));
        assert!(band_extent(15, "elongated").0 < dep);
        assert!(seat_room(15, "round", true) > lat);
        let side = canvas_side(15, "round", true);
        assert!(side > 0.0 && (side / 50.0).fract() == 0.0);
        // a row or a scattered settlement keeps no belt, so its canvas keeps no belt's reach round the seat
        assert!(
            keeps_belt("nucleated")
                && keeps_belt("")
                && !keeps_belt("linear")
                && !keeps_belt("dispersed")
        );
        let bare = seat_room(15, "round", false);
        assert!(bare > lat && bare < seat_room(15, "round", true));
        assert!(canvas_side(15, "round", false) < side);
    }

    #[test]
    fn the_water_flows_down_the_fall_unless_the_hamlet_declares_a_bearing() {
        let fall = plan(&parse(r#"{"name": "a", "seed": 4, "down_deg": 225}"#).unwrap());
        assert!((fall.water_flow - 225.0).abs() < 1e-9);
        let declared = plan(
            &parse(r#"{"name": "a", "seed": 4, "down_deg": 225, "water_flow": 200}"#).unwrap(),
        );
        assert!((declared.water_flow - 200.0).abs() < 1e-9);
        // against a ROLLED fall: a bearing within 90 degrees of it stands, one square against it yields to the fall
        let fall = plan(&parse(r#"{"name": "a", "seed": 4}"#).unwrap()).down_deg;
        let near = (fall + 30.0).rem_euclid(360.0);
        let stands = plan(
            &parse(&format!(
                r#"{{"name": "a", "seed": 4, "water_flow": {near}}}"#
            ))
            .unwrap(),
        );
        assert!((stands.down_deg - fall).abs() < 1e-9 && (stands.water_flow - near).abs() < 1e-9);
        let against = (fall + 180.0).rem_euclid(360.0);
        let yields = plan(
            &parse(&format!(
                r#"{{"name": "a", "seed": 4, "water_flow": {against}}}"#
            ))
            .unwrap(),
        );
        assert!((yields.down_deg - fall).abs() < 1e-9 && (yields.water_flow - fall).abs() < 1e-9);
    }

    #[test]
    fn a_pinned_value_stands_and_a_rolled_one_is_from_its_table() {
        let p = plan(&parse(r#"{"name": "Sawada", "seed": 24, "households": 19, "down_deg": 225, "water_sink": "offmap", "intake": "open", "settlement_form": "nucleated"}"#).unwrap());
        assert_eq!(
            (
                p.down_deg,
                p.knob("water_sink"),
                p.knob("intake"),
                p.knob("settlement_form")
            ),
            (225.0, "offmap", "open", "nucleated")
        );
        assert!(["round", "elongated", "crescent"].contains(&p.knob("cluster_shape")));
        assert_eq!(p.knob("row_line"), "street");
        let q = plan(&parse(r#"{"name": "R", "seed": 7}"#).unwrap());
        assert!([0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0].contains(&q.down_deg));
        let polder = plan(&parse(r#"{"name": "K", "seed": 21, "households": 16, "field_archetype": "mulberry_dike_fishpond", "brook_side": -1}"#).unwrap());
        assert_eq!(polder.knob("brook_side"), "-1");
        assert_eq!(polder.knob("intake"), "weir");
        assert!(
            ["mosaic", "grid"].contains(&polder.pond_layout.as_str())
                && ["rice", "pond"].contains(&polder.leftover.as_str())
        );
        assert_eq!(
            (
                p.pond_layout.as_str(),
                p.dike_crop.as_str(),
                p.leftover.as_str(),
                p.fry_form.as_str()
            ),
            ("grid", "mulberry", "rice", "none")
        );
        assert_eq!(p.knob("no_such_knob"), "");
    }
}
