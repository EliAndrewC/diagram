// What the maps and their research add to a question put to the round arbiter: the room table where it names a fit failure, the research
// claims on what it cites (`question`), and why one on a route is refused with no result over the pool of maps (`question-unstated`).

use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::record::bundle::{findall, head, hit, py_path, py_str, pyre, shown};
use karo_gate_core::record::repo::{tree_of, Fail};
use karo_gate_core::Reply;
use karo_maps_landing::cohort;
use l7r_gate_claims::claims::rows_and_index;

use crate::text;

static ROUTES: LazyLock<Regex> = LazyLock::new(|| pyre(r"(?i)\broutes?\b|\bregress"));
static MAP_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    pyre(
        r"(?i)\bmaps?\b|\bseeds?\b|\bcohorts?\b|\bpool\b|\binashiro\b|\.gen\.py|\bmap-data/|\bhamlets?\b|\bvillages?\b",
    )
});
static NAMED: LazyLock<Regex> =
    LazyLock::new(|| pyre(r"`([A-Za-z_]\w*)`|\b([A-Z][A-Z0-9_]{3,})\b"));
static LOOSE: LazyLock<Regex> = LazyLock::new(|| {
    pyre(r"(?i)\b\d[\d,]*(?:\.\d+)?\s*(?:ft|feet|acres?|px|sq ft|degrees?|%|households?)\b")
});
static VALUE_UNIT: LazyLock<Regex> = LazyLock::new(|| pyre(r"^([\d,.]+)\s*(.*)"));

// The room table's questions, asked of the tree the scripts live in.
fn room(tree: &Path, args: &[&str]) -> Reply {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    cohort::cli(&args, tree)
}

// The sections of a question, `texts` its words and then each file it cites.
//
// # Errors
// The claims cannot be read.
pub fn sections(root: &Path, texts: &[String]) -> Result<Vec<String>, Fail> {
    let tree = tree_of(root);
    let mut parts = Vec::new();
    let detail = texts.first().map_or("", String::as_str);
    if room(&tree, &["names-fit", detail]).code == 0 {
        parts.push(room(&tree, &["room-table"]).stdout);
    }
    parts.extend(claims_section(root, texts)?);
    Ok(parts)
}

// Why a question is refused, or "" where nothing is owed.
#[must_use]
pub fn refusal(why: &str, files: &[(String, String)]) -> String {
    let gaps = pool_unstated(why, files);
    if gaps.is_empty() {
        return String::new();
    }
    format!("{}. Roll the pool under every route the question offers (the sheets: `make rust-test CRATE=rust/building_maps`, the pool sweep; the hamlets: `make cohort`) and cite it - in WHY or a FILES= summary - before asking: `make arbiter-ask SUBJECT=... WHY=\"...\" FILES=\"<the summaries>\"`", gaps.join("; "))
}

// What a route or regression question leaves unstated about the pool of maps; none where nothing is owed.
fn pool_unstated(why: &str, texts: &[(String, String)]) -> Vec<String> {
    if !hit(&ROUTES, why) || !hit(&MAP_WORDS, why) {
        return Vec::new();
    }
    let mut gaps: Vec<String> = texts
        .iter()
        .filter(|(f, t)| {
            py_path(f)
                .file_name()
                .is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with("route"))
                && !t.to_lowercase().contains("pool")
        })
        .map(|(f, _)| format!("{f}: a route's evidence states no pool result"))
        .collect();
    if !why.to_lowercase().contains("pool")
        && !texts.iter().any(|(_, t)| t.to_lowercase().contains("pool"))
    {
        gaps.insert(
            0,
            "the question names a route or a regression and states no pool result".to_owned(),
        );
    }
    gaps
}

// Each research claim on a name or a number that the question or its evidence cites, with its class and last verdict.
fn claims_section(root: &Path, texts: &[String]) -> Result<Vec<String>, Fail> {
    let names: HashSet<String> = texts
        .iter()
        .flat_map(|t| {
            NAMED
                .captures_iter(t)
                .map_while(Result::ok)
                .map(|c| {
                    c.get(1)
                        .or_else(|| c.get(2))
                        .map_or_else(String::new, |m| m.as_str().to_owned())
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let numbers: BTreeSet<String> = texts
        .iter()
        .flat_map(|t| findall(&LOOSE, t, 0))
        .map(|n| karo_text::py_text::split(&n).join(" "))
        .collect();
    if names.is_empty() && numbers.is_empty() {
        return Ok(Vec::new());
    }
    let (cur, index) = rows_and_index(Path::new(&shown(root)))?;
    let mut keys: Vec<&String> = cur
        .as_object()
        .map(|m| m.keys().collect())
        .unwrap_or_default();
    keys.sort();
    let line = |key: &str| {
        let row = &cur[key];
        let backing = text(row, "backing");
        let kind = if backing == "POINTER" {
            "a research page"
        } else {
            backing
        };
        let verdict = index
            .get(key)
            .and_then(|r| r.get("verdict"))
            .map_or_else(|| "none".to_owned(), py_str);
        format!(
            "`{key}` - {kind}: `{}` (last verdict {verdict})",
            text(row, "line")
        )
    };
    let cited = |k: &str| {
        let after = k.split_once("::").map_or("", |p| p.1);
        let unit = after.split_once('#').map_or(after, |p| p.0);
        names.contains(unit.rsplit_once('.').map_or(unit, |p| p.1))
    };
    let mut rows: Vec<String> = keys
        .iter()
        .filter(|k| cited(k))
        .map(|k| format!("- {}", line(k)))
        .collect();
    for n in &numbers {
        let c = VALUE_UNIT.captures(n).ok().flatten();
        let (value, unit) = c.as_ref().map_or(("", ""), |c| {
            (
                c.get(1).map_or("", |m| m.as_str()),
                c.get(2).map_or("", |m| m.as_str()),
            )
        });
        let pat = pyre(&format!(
            r"(?i)(?<![\d.]){}\s*{}",
            fancy_regex::escape(&value.replace(',', "")),
            fancy_regex::escape(head(unit, 2))
        ));
        let hits: Vec<String> = keys
            .iter()
            .filter(|k| hit(&pat, &text(&cur[k.as_str()], "line").replace(',', "")))
            .take(4)
            .map(|k| line(k))
            .collect();
        rows.push(format!(
            "- `{n}`: {}",
            if hits.is_empty() {
                "no claim states it - a measurement, or a value derived from others".to_owned()
            } else {
                hits.join("; ")
            }
        ));
    }
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![format!(
        "## The numbers it names, as the code claims them (research, ours or a convention)\n\n{}\n",
        rows.join("\n")
    )])
}

#[cfg(test)]
mod tests;
