// What the push's review gate (`scripts/gates/review-gate.sh`) judges each owed unit by, every unit in one run: `reviews owed --landing
// --verdicts`. The gate asks once and reads its lines, where it started several programs for each unit (S1819).
//
// Research: plumbing - NONE: reads the reviews' records, deciding nothing about a map

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_pool::{walk, Walk};

use super::super::owed::Unit;
use super::{carried, folder_key, read_json, text_of, tree, verdict_dir};

// The verdict column of a unit no review has recorded one for.
const UNRECORDED: &str = "none";

// A column's text, `-` for an empty one: the shell's `read` runs two tabs together.
fn cell(text: String) -> String {
    if text.is_empty() {
        "-".to_owned()
    } else {
        text
    }
}

// The unit's sheet as it hashes now, as [`super::content_key_on`] answers it, over a pool walked already.
fn now_key(clone: &Path, slug: &str, on: &str, pool: &Walk) -> String {
    match tree::of_unit(clone, slug) {
        Some(snap) => folder_key(&snap.copy, &snap.on),
        None => pool
            .folder(on)
            .map_or_else(String::new, |m| folder_key(&m.dir, on)),
    }
}

// One line a unit, its columns by tabs: the unit, the kind of the map its name ends in (`-`: no map), the verdict recorded (`none`: no
// record; `-`: one that cannot be read), the engine key it was recorded at, the sheet's content key now, whether the verdict is
// [`carried`] to that sheet (`yes` or `no`), and the unit's occasion.
// PROCESS: REVIEW_OWED_ON_OCCASION.ships_on_verdict
#[must_use]
pub fn rows(clone: &Path, units: &[Unit]) -> String {
    let (pool, dir) = (walk(clone), verdict_dir(clone));
    units.iter().fold(String::new(), |mut out, u| {
        let slug = u.slug();
        let map = slug.rsplit("--").next().unwrap_or_default();
        let kind = pool.folder(map).map_or("-", |m| m.kind.tag());
        let file = dir.join(format!("{slug}.json"));
        let record = read_json(&file).unwrap_or_default();
        let verdict = if file.is_file() {
            cell(text_of(&record, "verdict", ""))
        } else {
            UNRECORDED.to_owned()
        };
        let engine = cell(text_of(&record, "engine_key", ""));
        let now = now_key(clone, &slug, &u.on, &pool);
        let stands = if carried(&record, || now.clone()) {
            "yes"
        } else {
            "no"
        };
        let now = cell(now);
        let _ = writeln!(
            out,
            "{slug}\t{kind}\t{verdict}\t{engine}\t{now}\t{stands}\t{}",
            u.occasion
        );
        out
    })
}

#[cfg(test)]
mod tests;
