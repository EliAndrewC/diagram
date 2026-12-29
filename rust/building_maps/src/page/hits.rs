// What takes the pointer on the page: fat invisible copies of thin marks, a scatter's recorded footprint as an invisible region, and the
// layer of lifted boxes clipped clear of every recorded structure.
//
// Research:
//     the page's hit geometry - NONE: invisible copies and regions that only move the pointer, each sizing a CONVENTION claimed beside it

use std::fmt::Write as _;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_os::html_text::escape;
use l7r_gate_research::pyre::py;
use l7r_gate_research::Error;
use serde_json::Value;

use super::value::{float_of, items, unpack2};
use crate::py::{fixed, max};
use crate::tags::{ClsTag, Key};

// Per thin class, its fat invisible hit copy: (stroke factor, stroke floor px, bead radius factor). A mark drawn this thin is hard to keep
// the pointer on; each class is widened by how hard it proved to hit when tried by hand.
//
// Research: the thin marks' hit widths - CONVENTION: the widening each thin class's invisible hit copy takes, tuned by the GM by hand on 2026-08-28; it changes what the pointer finds, never what is drawn
pub const HIT_WIDEN: [(&str, (f64, f64, f64)); 7] = [
    ("bund", (8.0, 12.0, 6.0)),
    ("bund beans", (8.0, 12.0, 6.0)),
    ("irrigation ditch", (6.0, 9.0, 4.5)),
    ("drainage ditch", (6.0, 9.0, 4.5)),
    ("pond canal", (6.0, 9.0, 4.5)),
    ("stream", (1.5, 12.0, 4.5)),
    ("village lane", (4.0, 6.0, 3.0)),
];

// The classes whose hit box rides above the ink instead of inside its own class group: only for a mark that cannot be hit any other way.
// None is needed today; the mechanism stays, tested on a stand-in ([`hit_layer_with`]).
//
// Research: the lifted boxes - CONVENTION: no class's hit box is lifted above the ink today; lifting every box was tried and blanketed the map (feature 153)
pub const HIT_ON_TOP: [&str; 0] = [];

// The order among the lifted ones, the hardest to hit last, since the last drawn wins; a lifted class missing here comes after them all.
//
// Research: the lifted boxes' order - CONVENTION: the order a lifted box wins in, hardest to hit last
pub const HIT_PRIORITY: [&str; 7] = [
    "stream",
    "village lane",
    "bund",
    "bund beans",
    "irrigation ditch",
    "drainage ditch",
    "pond canal",
];

// The structures a lifted box must not swallow: each a rect in the manifest, held clear as a hole of the layer's clip, because a lifted
// box can otherwise take the pointer over most of a small building beside it. Every key listed records `x/y/w/h`.
//
// Research: the keep-clear structures - CONVENTION: a lifted hit box may beat open ground and area fills, never another feature's drawn glyph
pub const HIT_KEEP_CLEAR: [&str; 7] = [
    "houses",
    "byres",
    "farm_sheds",
    "retirement_houses",
    "farm_fixtures",
    "pig_sties",
    "kosatsuba",
];

// Which recorded footprints become hit regions, by class: without one, scrubland answers the pointer only on its single trees and strokes.
//
// Research: the scatter's hit regions - CONVENTION: a scatter feature takes the pointer over its recorded footprint wherever nothing drawn above it does
pub const HIT_REGIONS: [(&str, &[(&str, &str)]); 4] = [
    (
        "commons",
        &[
            ("grazing", "scrub and rough grazing"),
            ("commons", "scrub and rough grazing"),
            ("woodland", "woodland commons"),
        ],
    ),
    ("marshes", &[("*", "marsh")]),
    (
        "village_groves",
        &[("windbreak", "windbreak"), ("copse", "copse")],
    ),
    (
        "bamboo_stands",
        &[
            ("homestead", "homestead bamboo"),
            ("*", "shared bamboo grove"),
        ],
    ),
];

// The widening of a mark whose class has none of its own: the stroke's factor, its floor and a bead's radius factor.
//
// Research: the default hit width - CONVENTION: four times the drawn width with a 6 px floor, the GM's "three or four times the width"
pub const HIT_DEFAULT: (f64, f64, f64) = (4.0, 6.0, 3.0);

static STROKE_W: LazyLock<Regex> = LazyLock::new(|| py(r#"stroke-width="([\d.]+)""#));
static GROUP_W: LazyLock<Regex> = LazyLock::new(|| py(r#"<g [^>]*stroke-width="([\d.]+)""#));
static STROKED: LazyLock<Regex> = LazyLock::new(|| py(r"<(line|path|polygon|polyline) ([^>]*?)/>"));
// An attribute is matched only at its own name: without the boundary `d="a"` is taken out of `id="a"` or `grid="a"`, and the copy of a path
// that carries an id gets two `d`s.
static GEOM: LazyLock<Regex> =
    LazyLock::new(|| py(r#"(?<![\w:.-])(?:points|d|x1|y1|x2|y2)="[^"]*""#));
static BEAD: LazyLock<Regex> =
    LazyLock::new(|| py(r#"<circle cx="([-\d.]+)" cy="([-\d.]+)" r="([-\d.]+)"[^>]*/>"#));
pub(super) static ATTR_STROKE: LazyLock<Regex> = LazyLock::new(|| py(r#"\sstroke="[^"]*""#));
pub(super) static ATTR_FILL: LazyLock<Regex> = LazyLock::new(|| py(r#"\sfill="[^"]*""#));

// The widening of `key`, when it is a thin class.
#[must_use]
pub fn widen(key: &str) -> Option<(f64, f64, f64)> {
    HIT_WIDEN.iter().find(|(k, _)| *k == key).map(|(_, w)| *w)
}

// The fat invisible copies of every open stroked mark and every bead in one classed string; a filled shape already takes the pointer over
// its body.
//
// # Errors
// A stroke width or radius that is no number: the patterns' `[\d.]+` also takes `1.2.3`.
//
// Research: the thin marks' hit copies - CONVENTION: a stroked mark's invisible copy its factor times its drawn width with a floor, a bead's its radius times its factor, never under half the floor; a filled shape takes the pointer over its own body
pub fn hit_copies(s: &str, (factor, floor, bead): (f64, f64, f64)) -> Result<String, Error> {
    let width = |w: f64| max(factor * w, floor);
    let mut out = String::new();
    let default_w = match GROUP_W.captures(s).ok().flatten() {
        Some(c) => crate::py::float(&c[1])?,
        None => 1.0,
    };
    for c in STROKED.captures_iter(s).map_while(Result::ok) {
        let (tag, attrs) = (&c[1], &c[2]);
        let open_fill = !attrs.contains("fill=\"none\"");
        if (tag == "polygon" || tag == "polyline") && open_fill {
            continue; // a filled shape already takes the pointer over its whole body
        }
        if tag == "path" && open_fill && !attrs.contains("stroke") {
            continue;
        }
        let w = match STROKE_W.captures(attrs).ok().flatten() {
            Some(m) => crate::py::float(&m[1])?,
            None => default_w,
        };
        let geom: Vec<&str> = GEOM
            .find_iter(attrs)
            .map_while(Result::ok)
            .map(|m| m.as_str())
            .collect();
        let _ = write!(
            out,
            "<{tag} {} fill=\"none\" class=\"hit\" style=\"pointer-events: stroke; stroke-width: {}px\"/>",
            geom.join(" "),
            fixed(width(w), 1)
        );
    }
    for c in BEAD.captures_iter(s).map_while(Result::ok) {
        let r = crate::py::float(&c[3])?;
        let _ = write!(
            out,
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" class=\"hit\" style=\"pointer-events: fill\"/>",
            &c[1],
            &c[2],
            fixed(max(bead * r, floor / 2.0), 1)
        );
    }
    Ok(out)
}

// A class group's opening tag; `planted` adds the token that keeps a feature's greenery legible while it is lit.
#[must_use]
pub fn open(key: &str, planted: bool) -> String {
    format!(
        "<g class=\"f f-{}{}\" data-k=\"{}\">",
        l7r_gate_registry::about::slug(key),
        if planted { " planted" } else { "" },
        escape(key, true)
    )
}

// The widened copies that stay inside their class group: every widened class but the lifted ones.
fn inline_hits(s: &str, key: &str) -> Result<String, Error> {
    match widen(key) {
        Some(w) if !HIT_ON_TOP.contains(&key) => hit_copies(s, w),
        _ => Ok(String::new()),
    }
}

// The HTML form of one drawn string: unchanged when unclassed or ruled out; inside its class group when classed; a fill copy and a stroke
// copy for a `Split`; piece by piece for `Parts`.
//
// # Errors
// The merge's or the hit copies' refusal.
//
// Research: a class's group - CONVENTION: a split element lights its fill and its stroke apart (spec US3), a planting keeps its greenery legible when lit (feature 153)
pub fn wrap(s: &str, tag: &ClsTag) -> Result<String, Error> {
    if tag.is_ruled_out() || s.is_empty() {
        return Ok(s.to_owned());
    }
    match tag {
        ClsTag::Key(Key { name, planted }) => Ok(open(name, *planted)
            + &super::merge::merge_primitives(s)?
            + &inline_hits(s, name)?
            + "</g>"),
        ClsTag::Split { fill, stroke } => {
            let fill_copy = ATTR_STROKE.replace_all(s, " stroke=\"none\"");
            let stroke_copy = ATTR_FILL.replace_all(s, " fill=\"none\"");
            Ok(open(fill, false)
                + &fill_copy
                + "</g>"
                + &open(stroke, false)
                + &stroke_copy
                + &inline_hits(&stroke_copy, stroke)?
                + "</g>")
        }
        ClsTag::Parts(parts) => {
            let mut out = String::new();
            for (c, piece) in parts {
                out += &match c {
                    Some(k) => wrap(piece, &ClsTag::Key(k.clone()))?,
                    None => piece.clone(),
                };
            }
            Ok(out)
        }
        ClsTag::Unruled => Ok(s.to_owned()),
    }
}

// A wrapped string that is a part of other kinds carries them as `data-in` after `data-k`: the id map finds a group by its `class` with
// `data-k` directly behind it, and a `data-in` between the two would have the part named as its parent.
//
// # Errors
// An opening tag with no `>`; [`wrap`] always writes one.
//
// Research: a part lights with its parent - CONVENTION: the kinds a piece is part of ride as `data-in` after `data-k` (feature 264)
pub fn part_of(wrapped: &str, kinds: &[String]) -> Result<String, Error> {
    if kinds.is_empty() || !wrapped.starts_with("<g class=\"f ") {
        return Ok(wrapped.to_owned());
    }
    let Some(end) = wrapped.find('>') else {
        return Err(Error::new("ValueError", "substring not found"));
    };
    Ok(format!(
        "{} data-in=\"{}\"{}",
        &wrapped[..end],
        escape(&kinds.join("|"), true),
        &wrapped[end..]
    ))
}

// Invisible footprint polygons for the scatter classes present, at the bottom of the stack: `fill="none"` with `pointer-events: fill`
// hit-tests the area without painting it. A record with a cover gives the shape its scatter really fills, holes and all; scrub with no cover
// recorded gets no region.
//
// # Errors
// Records that are no list, or a ring's point that is not a pair of numbers.
//
// Research: the scatter's hit regions - CONVENTION: a recorded footprint, or its cover's own shape with its holes (feature 298), takes the pointer at the bottom of the stack
pub fn hit_regions(
    manifest: Option<&Value>,
    present: &std::collections::BTreeSet<String>,
) -> Result<String, Error> {
    let Some(manifest) = manifest.filter(|m| karo_text::pyjson::truthy(m)) else {
        return Ok(String::new());
    };
    let mut out = String::new();
    for (key, roles) in HIT_REGIONS {
        let role_of = |r: &str| roles.iter().find(|(k, _)| *k == r).map(|(_, c)| *c);
        for rec in items(manifest.get(key))? {
            let Value::Object(rec) = &rec else { continue };
            if !rec.get("poly").is_some_and(karo_text::pyjson::truthy) {
                continue;
            }
            let role = rec
                .get("role")
                .map_or_else(|| "*".to_owned(), karo_text::pyjson::py_str);
            let Some(cls) = role_of(&role).or_else(|| role_of("*")) else {
                continue;
            };
            if !present.contains(cls) {
                continue;
            }
            let rings = if rec.contains_key("cover") || cls == "scrub and rough grazing" {
                rec.get("cover").cloned().unwrap_or(Value::Null)
            } else {
                Value::Array(vec![rec["poly"].clone()])
            };
            if !karo_text::pyjson::truthy(&rings) {
                continue;
            }
            let mut d = String::new();
            for ring in items(Some(&rings))? {
                let mut pts = Vec::new();
                for p in items(Some(&ring))? {
                    let (x, y) = unpack2(&p)?;
                    pts.push(format!(
                        "{},{}",
                        fixed(float_of(&x)?, 1),
                        fixed(float_of(&y)?, 1)
                    ));
                }
                let _ = write!(d, "M{}Z", pts.join("L"));
            }
            let _ = write!(
                out,
                "{}<path class=\"hit\" d=\"{d}\" fill-rule=\"evenodd\" fill=\"none\" style=\"pointer-events: fill\"/></g>",
                open(cls, false)
            );
        }
    }
    Ok(out)
}

// (class, the ink a widened copy is taken from) for one drawn string: a `Split` widens its stroke class only.
fn hit_pieces(s: &str, tag: &ClsTag, out: &mut Vec<(String, String)>) {
    match tag {
        ClsTag::Key(k) => out.push((k.name.clone(), s.to_owned())),
        ClsTag::Split { stroke, .. } => {
            out.push((
                stroke.clone(),
                ATTR_FILL.replace_all(s, " fill=\"none\"").into_owned(),
            ));
        }
        ClsTag::Parts(parts) => {
            for (c, piece) in parts {
                if let Some(k) = c {
                    out.push((k.name.clone(), piece.clone()));
                }
            }
        }
        ClsTag::Unruled => {}
    }
}

// Every widened hit copy of a lifted class in one layer, the hardest to hit last, clipped clear of the recorded structures; `on_top` names
// the lifted classes ([`HIT_ON_TOP`] on a page).
//
// # Errors
// The hit copies' refusal, or the clip's.
//
// Research: the lifted boxes' layer - CONVENTION: one layer above the ink, hardest-to-hit last, clipped clear of every recorded structure (feature 153)
pub fn hit_layer_with(
    strings: &[String],
    tags: &[ClsTag],
    manifest: Option<&Value>,
    on_top: &[&str],
) -> Result<String, Error> {
    let mut per: Vec<(String, Vec<String>)> = Vec::new();
    for (s, tag) in strings.iter().zip(tags) {
        let mut pieces = Vec::new();
        hit_pieces(s, tag, &mut pieces);
        for (key, piece) in pieces {
            let Some(w) = widen(&key).filter(|_| on_top.contains(&key.as_str())) else {
                continue;
            };
            let copies = hit_copies(&piece, w)?;
            if copies.is_empty() {
                continue;
            }
            match per.iter_mut().find(|(k, _)| *k == key) {
                Some((_, list)) => list.push(copies),
                None => per.push((key, vec![copies])),
            }
        }
    }
    let rank = |k: &str| {
        HIT_PRIORITY
            .iter()
            .position(|p| *p == k)
            .unwrap_or(HIT_PRIORITY.len())
    };
    per.sort_by(|(a, _), (b, _)| (rank(a), a).cmp(&(rank(b), b)));
    let (clip, attr) = keep_clear_clip(manifest)?;
    let mut out = clip;
    for (k, copies) in per {
        let g = open(&k, false);
        let _ = write!(out, "{}{attr}>{}</g>", &g[..g.len() - 1], copies.concat());
    }
    Ok(out)
}

// [`hit_layer_with`] the page's own lifted classes.
//
// # Errors
// As [`hit_layer_with`].
pub fn hit_layer(
    strings: &[String],
    tags: &[ClsTag],
    manifest: Option<&Value>,
) -> Result<String, Error> {
    hit_layer_with(strings, tags, manifest, &HIT_ON_TOP)
}

// A record's `x`, `y`, `w`, `h` and rotation in radians, or none where one of them is no number: such a record is skipped, not refused.
fn footprint(rec: &serde_json::Map<String, Value>) -> Option<[f64; 5]> {
    let f = |k: &str| rec.get(k).and_then(|v| float_of(v).ok());
    let rot = match rec.get("rot") {
        Some(v) if karo_text::pyjson::truthy(v) => float_of(v).ok()?,
        _ => 0.0,
    };
    Some([f("x")?, f("y")?, f("w")?, f("h")?, rot.to_radians()])
}

// (the clipPath, the attribute that applies it): the map less every recorded structure's footprint. Each hole is the axis-aligned box of
// the rotated footprint, padded by the tenth of a pixel the coordinates are rounded to; the box of a record's `poly` is held clear too.
//
// # Errors
// Records that are no list, or a `poly` point that does not begin with two numbers.
//
// Research: the keep-clear clip - CONVENTION: each structure's rotated box padded by the tenth of a pixel its coordinates are rounded to, and any polygon its record carries, held clear of a lifted box
pub fn keep_clear_clip(manifest: Option<&Value>) -> Result<(String, String), Error> {
    let mut holes: Vec<String> = Vec::new();
    for key in HIT_KEEP_CLEAR {
        for rec in items(manifest.and_then(|m| m.get(key)))? {
            let Value::Object(rec) = &rec else { continue };
            let Some([x, y, w, h, rot]) = footprint(rec) else {
                continue;
            };
            let bw = (w * rot.cos()).abs() + (h * rot.sin()).abs() + 0.2;
            let bh = (w * rot.sin()).abs() + (h * rot.cos()).abs() + 0.2;
            holes.push(format!(
                "M{},{}h{}v{}h{}Z",
                fixed(x - bw / 2.0, 1),
                fixed(y - bh / 2.0, 1),
                fixed(bw, 1),
                fixed(bh, 1),
                fixed(-bw, 1)
            ));
            if let Some(Value::Array(pts)) = rec.get("poly") {
                if pts.len() > 2 {
                    let coord = |i: usize| -> Result<Vec<f64>, Error> {
                        pts.iter()
                            .map(|q| super::value::index(q, i).and_then(|v| float_of(&v)))
                            .collect()
                    };
                    let (xs, ys) = (coord(0)?, coord(1)?);
                    let (x0, x1) = super::value::span(&xs);
                    let (y0, y1) = super::value::span(&ys);
                    let (ew, eh) = (x1 - x0 + 0.2, y1 - y0 + 0.2);
                    holes.push(format!(
                        "M{},{}h{}v{}h{}Z",
                        fixed(x0 - 0.1, 1),
                        fixed(y0 - 0.1, 1),
                        fixed(ew, 1),
                        fixed(eh, 1),
                        fixed(-ew, 1)
                    ));
                }
            }
        }
    }
    if holes.is_empty() {
        return Ok((String::new(), String::new()));
    }
    Ok((
        format!(
            "<clipPath id=\"hit-keep-clear\"><path clip-rule=\"evenodd\" d=\"M-99999,-99999h199998v199998h-199998Z{}\"/></clipPath>",
            holes.concat()
        ),
        " clip-path=\"url(#hit-keep-clear)\"".to_owned(),
    ))
}

#[cfg(test)]
mod tests;
