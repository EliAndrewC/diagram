// What of a filing `develop` can take, the features it moves and the rest of it: each part that cannot go waits by itself and holds
// nothing else back.

use std::path::Path;

use super::super::file_staged::Held;
use super::{laid, moves};

// The commit on `d` that holds as much of `rest` and `ready` as `develop` can take, and why each other part waits added to `held`; none
// where it can take nothing.
pub(super) fn judged(
    tree: &Path,
    at: [&str; 2],
    rest: Option<String>,
    ready: Vec<moves::Move>,
    held: &mut Vec<String>,
) -> Result<Option<String>, String> {
    let ready = match together(tree, at, rest.as_deref(), ready, held)? {
        Together::Stands(f) => return Ok(Some(f)),
        Together::Nothing => return Ok(None),
        Together::Unnamed(ready, why) if ready.len() + usize::from(rest.is_some()) == 1 => {
            held.push(why);
            return Ok(None);
        }
        Together::Unnamed(ready, _) => ready,
    };
    // refused together for what names no feature: each part is asked by itself, and those that stand are asked once more together
    let (mut stand, mut alone) = (Vec::new(), Vec::new());
    for m in ready {
        match fit(tree, at, None, std::slice::from_ref(&m))? {
            Ok(f) => {
                stand.push(m);
                alone.push(f);
            }
            Err(no) => held.push(m.waits(&no.why)),
        }
    }
    let mut rest = rest;
    if rest.is_some() {
        match fit(tree, at, rest.as_deref(), &[])? {
            Ok(f) => alone.push(f),
            Err(no) => {
                held.push(no.why);
                rest = None;
            }
        }
    }
    if alone.len() < 2 {
        return Ok(alone.pop()); // the one part that stands was laid by itself already
    }
    match fit(tree, at, rest.as_deref(), &stand)? {
        Ok(f) => Ok(Some(f)),
        Err(no) => {
            held.push(no.why);
            Ok(None)
        }
    }
}

// What came of the parts laid together ([`together`]).
enum Together {
    // The commit that holds those that stand.
    Stands(String),
    // Each part was refused by its name.
    Nothing,
    // The moves still laid where a refusal names something else, and why.
    Unnamed(Vec<moves::Move>, String),
}

// All the parts laid together, each feature a refusal names set aside in `held` and the others laid again, until they stand.
//
// A round lays the parts, writes the idents' lists and asks every check, some 6 s of a filing of five closed features in a debug build
// (2026-12-25). Each part asked by itself took eight rounds there, and this takes two: the first refusal names all that waits.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.move_laid_whole
fn together(
    tree: &Path,
    at: [&str; 2],
    rest: Option<&str>,
    mut ready: Vec<moves::Move>,
    held: &mut Vec<String>,
) -> Result<Together, String> {
    while rest.is_some() || !ready.is_empty() {
        let no = match fit(tree, at, rest, &ready)? {
            Ok(f) => return Ok(Together::Stands(f)),
            Err(no) => no,
        };
        let moved = |h: &Held| ready.iter().any(|m| m.into == h.dir);
        if no.of.is_empty() || !no.of.iter().all(moved) {
            return Ok(Together::Unnamed(ready, no.why));
        }
        ready.retain(|m| {
            let why = no.of.iter().find(|h| h.dir == m.into);
            held.extend(why.map(|h| m.waits(&refusing(&format!("{} ({})", h.dir, h.why)))));
            why.is_none()
        });
    }
    Ok(Together::Nothing)
}

// Why `develop` cannot take what [`fit`] laid.
struct Unfit {
    why: String,
    // the features alone at fault; none where any reason names no feature
    of: Vec<Held>,
}

fn refusing(why: &str) -> String {
    format!("the landing's first pass would refuse develop for it: {why}")
}

// The commit on `d` that holds `rest` (`develop`'s own tree where none) with `ready` moved there, or why `develop` would be wrong or
// refused with it.
fn fit(
    tree: &Path,
    [d, to]: [&str; 2],
    rest: Option<&str>,
    ready: &[moves::Move],
) -> Result<Result<String, Unfit>, String> {
    let own = format!("{d}^{{tree}}");
    let of = moves::made(tree, rest.unwrap_or(&own), to, ready)?;
    let f = laid(tree, d, to, &of)?;
    let taken = super::super::taken_ids::introduced(tree, d, &f)?;
    if !taken.is_empty() {
        let taken = taken.join("; ");
        return Ok(Err(Unfit {
            why: format!("it would put a task id on a second task line on develop: {taken}"),
            of: Vec::new(),
        }));
    }
    // what the landing's first pass would refuse of `develop` for this move, asked of the commit laid there, which `staging`'s
    // own judgment of the filing (`file_staged/held.rs`) does not read: a review or a verdict it leaned on may stand on `staging` alone
    let no = super::super::file_staged::refused_on_develop(tree, d, &f)?;
    let said = no.said();
    if said.is_empty() {
        return Ok(Ok(f));
    }
    Ok(Err(Unfit {
        why: refusing(&said),
        of: if no.of_all.is_empty() {
            no.of_each
        } else {
            Vec::new()
        },
    }))
}
