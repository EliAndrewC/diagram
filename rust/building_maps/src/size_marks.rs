// The sized marks a rect table misses: every circle, ellipse, path, line, polyline and polygon of a building map's sheet in feet, named by
// its `data-kind` tag ([`mark_rows`], the second section `make size-table` prints), and the tagged kinds no row names
// ([`untabled_kinds`]). A tree crown, a tub, a road or an arch is drawn as a circle or a stroke, so with the rect table alone a size audit
// would have to measure it by hand.
//
// Research:
//     the size marks - NONE: a sheet's tagged marks measured in feet, deciding nothing about a building

use std::collections::BTreeSet;

use karo_text::pyjson::py_float;
use l7r_gate_research::Error;

use crate::grids::FTPX;
use crate::py::{fmt_g, hypot, round_to, sum};
use crate::tagged::{marks, Mark};

// The element tags a mark row lists (a rect is the rect table's).
pub const MARK_TAGS: [&str; 6] = ["circle", "ellipse", "path", "line", "polyline", "polygon"];
// The kind that marks ink as not highlighted: no table row is owed for it.
pub const NOT_HIGHLIGHTED: &str = "-";

// One sized mark: its tag, kind, box (ft), its line length (ft, the run through its points; 0 for a circle or an ellipse) and stroke (ft).
#[derive(Debug, Clone, PartialEq)]
pub struct MarkRow {
    pub tag: String,
    pub kind: String,
    pub x_px: f64,
    pub y_px: f64,
    pub w_ft: f64,
    pub h_ft: f64,
    pub length_ft: f64,
    pub stroke_ft: f64,
}

fn length(pts: &[(f64, f64)]) -> f64 {
    sum(pts
        .windows(2)
        .map(|p| hypot(p[1].0 - p[0].0, p[1].1 - p[0].1)))
}

// Every tagged circle, ellipse, path, line, polyline and polygon, in feet, largest first.
//
// # Errors
// [`marks`]' refusal.
pub fn mark_rows(svg: &str) -> Result<Vec<MarkRow>, Error> {
    let mut out = Vec::new();
    for m in marks(svg)? {
        let Some(kind) = m.kind.as_deref().filter(|k| *k != NOT_HIGHLIGHTED) else {
            continue;
        };
        if !MARK_TAGS.contains(&m.tag.as_str()) {
            continue;
        }
        let stroke = m.stroke_width()?;
        out.push(MarkRow {
            kind: kind.to_owned(),
            x_px: round_to(m.x, 1),
            y_px: round_to(m.y, 1),
            w_ft: round_to(m.w / FTPX, 1),
            h_ft: round_to(m.h / FTPX, 1),
            length_ft: round_to(length(&m.pts) / FTPX, 1),
            stroke_ft: round_to(stroke / FTPX, 1),
            tag: m.tag,
        });
    }
    // a NaN key (a coordinate past a float's range) has no place in the order and counts as equal to its neighbor, which is safe to
    // ignore: no sheet draws one
    out.sort_by(|a, b| {
        let key = |r: &MarkRow| -(r.w_ft * r.h_ft + r.length_ft);
        key(a)
            .partial_cmp(&key(b))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(out)
}

// A row of either table: a rect with an area, or a mark of [`MARK_TAGS`].
fn sized(m: &Mark) -> bool {
    (m.tag == "rect" && m.w > 0.0 && m.h > 0.0) || MARK_TAGS.contains(&m.tag.as_str())
}

// The tagged kinds that no rect row and no mark row carries, as its own kind or as a kind it is a part of, and so sized nowhere a size
// audit reads. A group kind whose parts carry kinds of their own is listed by its parts' rows. A kind tagged on nothing but captions has
// no drawn extent to size, so it owes no row.
//
// # Errors
// [`marks`]' refusal.
pub fn untabled_kinds(svg: &str) -> Result<Vec<String>, Error> {
    let ms = marks(svg)?;
    let listed: BTreeSet<&str> = ms
        .iter()
        .filter(|m| sized(m))
        .flat_map(|m| m.kind.iter().chain(&m.lineage).map(String::as_str))
        .collect();
    let tagged: BTreeSet<&str> = ms
        .iter()
        .filter(|m| m.tag != "text")
        .filter_map(|m| m.kind.as_deref())
        .collect();
    Ok(tagged
        .difference(&listed)
        .filter(|k| **k != NOT_HIGHLIGHTED)
        .map(|k| (*k).to_owned())
        .collect())
}

// The mark rows as the size table's second section.
#[must_use]
pub fn render(rows: &[MarkRow]) -> String {
    let mut lines = vec![
        format!(
            "marks (circles, ellipses, paths, lines, polygons): {}",
            rows.len()
        ),
        format!(
            "{:>7}{:>7}{:>8}{:>8}  {:<9}{:<14}kind (data-kind)",
            "w ft", "h ft", "run ft", "ink ft", "tag", "at px"
        ),
    ];
    for r in rows {
        lines.push(format!(
            "{:>7}{:>7}{:>8}{:>8}  {:<9}{:<14}{}",
            py_float(r.w_ft),
            py_float(r.h_ft),
            py_float(r.length_ft),
            py_float(r.stroke_ft),
            r.tag,
            format!("{},{}", fmt_g(r.x_px), fmt_g(r.y_px)),
            r.kind
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests;
