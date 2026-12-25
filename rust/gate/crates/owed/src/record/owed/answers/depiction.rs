// The modal-depiction answers recorded under an earlier formula of the fingerprint that still answer their pop-up. Without this a change of
// the formula would owe every pop-up its check again, though nothing the check judges had changed.

use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::iso;
use serde_json::Value;

use super::{answered, read_answer};
use crate::record::history::touching;
use crate::record::modals::{self, Modal};
use crate::record::repo::{cat_blobs, universal, Fail};
use crate::record::units::re;

static LINE_NUMBERED: LazyLock<Regex> = LazyLock::new(|| re(r":\d+$"));

// The file a pop-up is read from, its origin less a line number.
fn file_of(m: &Modal) -> &str {
    if LINE_NUMBERED.is_match(&m.origin).unwrap_or(false) {
        m.origin.rsplit_once(':').map_or(m.origin.as_str(), |p| p.0)
    } else {
        m.origin.as_str()
    }
}

// The pop-ups of the units `slugs` as their files stood when their answers were recorded, by slug: one walk of the history and one read of
// the files for them all. A unit has none where it is no depiction's, its answer has no time, no commit held its file then, or that file
// is no `.md`.
#[must_use]
pub fn modals_then(
    root: &Path,
    store_dir: &Path,
    slugs: &[&str],
    modals_now: &[Modal],
) -> HashMap<String, Modal> {
    let asked: Vec<(&str, &str, f64)> = slugs
        .iter()
        .filter_map(|slug| {
            let m = modals::find(modals_now, slug.strip_prefix("modal-depiction:")?)?;
            let rec = read_answer(store_dir, slug);
            let utc = iso::epoch(rec.get("utc").and_then(Value::as_str)?);
            let rel = file_of(m);
            rel.as_bytes()
                .ends_with(b".md")
                .then_some((*slug, rel, utc))
        })
        .collect();
    let mut names: Vec<String> = asked.iter().map(|a| a.1.to_owned()).collect();
    names.sort_unstable();
    names.dedup();
    let walked = touching(root, &names);
    let stood: Vec<(&str, &str, String)> = asked
        .into_iter()
        .filter_map(|(slug, rel, utc)| {
            let then = walked
                .iter()
                .find(|t| t.at <= utc && t.names.contains(rel))?;
            Some((slug, rel, format!("{}:{rel}", then.rev)))
        })
        .collect();
    let objects: Vec<String> = stood.iter().map(|s| s.2.clone()).collect();
    stood
        .iter()
        .zip(cat_blobs(root, &objects))
        .filter_map(|((slug, rel, _), text)| {
            let old = modals::choice_modal(rel, &universal(&text), true)?;
            Some(((*slug).to_owned(), old))
        })
        .collect()
}

// Whether an answer recorded under the first formula still answers its pop-up: the words it read stand, and the `Entry:` list, which that
// formula left out, is as it was at the answer. `then` is [`modals_then`]'s.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn legacy_depiction_answered(
    root: &Path,
    store_dir: &Path,
    slug: &str,
    modals_now: &[Modal],
    then: &HashMap<String, Modal>,
) -> Result<bool, Fail> {
    let Some((old, m)) = then_and_now(slug, modals_now, then) else {
        return Ok(false);
    };
    let fingerprint = modals::legacy_depiction_fingerprint(root, m)?;
    Ok(old.entry() == m.entry() && answered(store_dir, slug, &fingerprint, ""))
}

// Whether an answer recorded under the second formula, which read About as well, still answers its pop-up: what the check judges today is
// unchanged since the answer, whatever became of About. `then` is [`modals_then`]'s.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn amendment1_depiction_answered(
    root: &Path,
    store_dir: &Path,
    slug: &str,
    modals_now: &[Modal],
    then: &HashMap<String, Modal>,
) -> Result<bool, Fail> {
    let Some((old, m)) = then_and_now(slug, modals_now, then) else {
        return Ok(false);
    };
    let fingerprint = modals::amendment1_depiction_fingerprint(root, old)?;
    Ok(answered(store_dir, slug, &fingerprint, "")
        && modals::depiction_fingerprint(root, old)? == modals::depiction_fingerprint(root, m)?)
}

// The pop-up of the unit `slug` as `then` holds it, and as it is.
fn then_and_now<'a>(
    slug: &str,
    modals_now: &'a [Modal],
    then: &'a HashMap<String, Modal>,
) -> Option<(&'a Modal, &'a Modal)> {
    let m = modals::find(modals_now, slug.strip_prefix("modal-depiction:")?)?;
    Some((then.get(slug)?, m))
}
