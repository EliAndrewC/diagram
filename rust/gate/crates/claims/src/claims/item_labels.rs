// Holds a claim's class to the tag of the item it names, so that a change of an item's label reaches the claims on it mechanically and
// needs no review. A claim whose pointer names an item, `research/questions/NNNN-<slug>[.drawing].html#<id>`, carries the class its tag
// says (`l7r_gate_research::record::items`): `GUESS`, `UNRESEARCHED`, `CONVENTION`, `DEVIATION`, or a plain pointer for ATTESTED. When a
// page relabels an item, this names each claim to flip, and the flip moves no fingerprint (`grammar::Claim::normalized`), so it owes
// no impl-drift.
//
// An item that has moved off the page a claim names is followed where that page's split pointers lead to the one page that now tags it.
// The claim then owes no edit: the cited page still directs a reader to the item, and the claim's check reads the reached page anyway
// (`bundle::read_pages`). Its class is held to the tag there. Where no pointer leads to the item, and exactly one other page tags it, the
// message gives the pointer to write.

use std::collections::HashMap;
use std::path::Path;

use l7r_gate_research::record::items::{items, Item};

use super::scope::all_units;
use super::units::Unit;
use crate::record::repo::Fail;

// Every tagged item of every research and drawing page of the record (not of a notes page), each with its page's path.
pub(super) fn every_tag(root: &Path) -> Vec<(String, Item)> {
    let dir = "research/questions";
    let mut names: Vec<String> = std::fs::read_dir(root.join(dir))
        .into_iter()
        .flatten()
        .map_while(std::io::Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| tagged(n))
        .collect();
    names.sort();
    names
        .into_iter()
        .flat_map(|n| tags_of(root, &format!("{dir}/{n}")))
        .collect()
}

// Whether the page named `n` is a research or a drawing page, whose tagged items count.
fn tagged(n: &str) -> bool {
    n.ends_with(".drawing.html")
        || (Path::new(n).extension().is_some_and(|e| e == "html")
            && !n.trim_end_matches(".html").contains('.'))
}

// The tagged items of the one page `file`, a path from `root`, as [`every_tag`] gives them; none of a file that is no such page.
pub(super) fn tags_of(root: &Path, file: &str) -> Vec<(String, Item)> {
    let page = file.strip_prefix("research/questions/");
    if !page.is_some_and(|n| !n.contains('/') && tagged(n)) {
        return Vec::new();
    }
    items(&std::fs::read_to_string(root.join(file)).unwrap_or_default())
        .into_iter()
        .map(|i| (file.to_owned(), i))
        .collect()
}

// The backing to write for a claim on `file#id`, whose item is labeled `label`.
fn backing(label: &str, file: &str, id: &str) -> String {
    let want = if label == "ATTESTED" {
        String::new()
    } else {
        format!("{label} ")
    };
    format!("{want}{file}#{id}")
}

// The claim class an item's label asks for.
fn class_for(label: &str) -> &str {
    if label == "ATTESTED" {
        "POINTER"
    } else {
        label
    }
}

// Each claim on a tagged item whose class is not the one its tag holds, with what to write instead.
#[must_use]
pub fn disagreements(root: &Path, units: &[Unit]) -> Vec<String> {
    let mut pages: HashMap<String, Vec<Item>> = HashMap::new();
    let mut elsewhere: Option<Vec<(String, Item)>> = None;
    let mut out = Vec::new();
    for u in units {
        for c in &u.claims {
            for (file, id) in &c.items {
                let tags = pages.entry(file.clone()).or_insert_with(|| {
                    std::fs::read_to_string(root.join(file))
                        .map_or_else(|_| Vec::new(), |t| items(&t))
                });
                let key = u.key(c);
                match tags.iter().find(|i| &i.id == id) {
                    None => {
                        let all = elsewhere.get_or_insert_with(|| every_tag(root));
                        let moved: Vec<&(String, Item)> = all
                            .iter()
                            .filter(|(f, i)| &i.id == id && f != file)
                            .collect();
                        // the pages that the cited page's split pointers reach, which the claim's check reads too
                        let reached = crate::record::triage::change::follow(
                            std::slice::from_ref(file),
                            |page| std::fs::read_to_string(root.join(page)).unwrap_or_default(),
                            str::to_owned,
                        );
                        let followed: Vec<&&(String, Item)> = moved
                            .iter()
                            .filter(|(page, _)| reached.contains(page))
                            .collect();
                        match followed.as_slice() {
                            [(to, it)] => {
                                if class_for(&it.label) != c.backing {
                                    out.push(format!(
                                        "{key}: is {} but {file}#{id}, moved to {to} by its split, is tagged {} there - write its backing `{}` (the flip owes no impl-drift)",
                                        c.backing,
                                        it.label,
                                        backing(&it.label, file, id)
                                    ));
                                }
                                continue;
                            }
                            [] => {}
                            _ => {
                                out.push(format!("{key}: names {file}#{id}, which pages its split reaches each tag - write the one meant"));
                                continue;
                            }
                        }
                        match moved.as_slice() {
                            [(to, it)] => out.push(format!(
                                "{key}: names {file}#{id}, but the item is tagged on {to} now - write its backing `{}`",
                                backing(&it.label, to, id)
                            )),
                            _ => out.push(format!("{key}: names {file}#{id}, which no tag on that page carries - tag the item, or point at the page alone")),
                        }
                    }
                    Some(it) if class_for(&it.label) != c.backing => {
                        out.push(format!(
                            "{key}: is {} but {file}#{id} is tagged {} - write its backing `{}` (the flip owes no impl-drift)",
                            c.backing,
                            it.label,
                            backing(&it.label, file, id)
                        ));
                    }
                    Some(_) => {}
                }
            }
        }
    }
    out
}

// [`disagreements`] over every unit in scope at `root`.
//
// # Errors
// Where a unit's source cannot be read.
pub fn check(root: &Path) -> Result<Vec<String>, Fail> {
    let units: Vec<Unit> = all_units(root, false)?
        .into_iter()
        .map(|(u, _)| u)
        .collect();
    Ok(disagreements(root, &units))
}

#[cfg(test)]
mod tests;
