//! AN OPEN FEATURE WITH NO QUEUE (470 T16, found 2026-12-01): features 467-474 - 115 open tasks, their specs FAITHFUL - had neither a
//! `queue.txt` nor a started task, so the class walk ([`crate::guards::set_down_hooks::open_bugfix`], which read the started and
//! queued features) and the policy's unlisted walk (which puts forward the features the record names `all` or `floor`) passed every
//! one over, and `make builder-next` said "0 of 6 builders in flight" with every tree free. A feature named here is walked by both:
//! its class work ranks in its class, and its other open boxes at its form, each briefed as an unlisted task is. Under the builder
//! tier (FR-012) nothing is queued, so its boxes are its list, as a queue's READY lines are a queued feature's.
//!
//! A BUILDERS' QUEUE NAMES ONLY ITS LINES (470 T68, found 2026-12-02): until T68 any `queue.txt` walked its feature out, so features
//! 467, 469, 470, 472 and 473 - 50 open tasks, 473's queue only its header - offered none but their class work once their queues'
//! lines were landed or in flight, and `make builder-next` named no pick and no reason with a slot free. A builders' queue now quiets
//! only the tasks its lines name (the unlisted walk's `listed`); its feature's other open boxes are offered at its form.
//!
//! WHICH FEATURE: a directory under `specs/` with a `tasks.md`, no `queue.txt` of another form than the builders' (a page session's
//! queue is no builder's), a spec whose `**Status**:` opens with none of Done, Superseded, Withdrawn, Deferred or
//! Draft, and whose `## Review history`'s last verdict - its last line naming FAITHFUL or CHANGES REQUIRED - is FAITHFUL (an
//! amendment's round under review hands out none until it is faithful again). Its open boxes, set-downs and holds are the walks' own.
// GUARD_EDIT_OK: feature 470 T16 - a new reading, the open FAITHFUL features no queue or start names

use std::path::Path;

/// The closing and not-yet-open Status words, lowercased: [`crate::speckit::CLOSING`]'s three, and the two that hold a feature back.
const NOT_OPEN: [&str; 5] = ["done", "superseded", "withdrawn", "deferred", "draft"];

/// Is the spec text `spec` open and its last verdict FAITHFUL?
#[must_use]
pub fn ready(spec: &str) -> bool {
    held_back(spec).is_none()
}

// GUARD_EDIT_OK: feature 477 T63 - the one condition that holds a feature back named, where one reason named three
/// Why the spec text `spec` is not [`ready`], the one condition that holds (477 T63: `make builder-next` said "not open and FAITHFUL,
/// or set down" for 479, whose verdict was FAITHFUL and whose Status opened Draft): its Status word, no Status line, or its last
/// verdict; `None` where it is ready.
#[must_use]
pub fn held_back(spec: &str) -> Option<String> {
    let Some(status) = spec
        .lines()
        .find_map(|l| l.trim().strip_prefix("**Status**:"))
        .map(str::trim)
    else {
        return Some("its spec has no Status line".to_owned());
    };
    let lower = status.to_lowercase();
    if let Some(w) = NOT_OPEN.iter().find(|w| lower.starts_with(*w)) {
        return Some(format!(
            "its spec's Status is {}, not open",
            status.get(..w.len()).unwrap_or(w)
        ));
    }
    let history = spec
        .split_once("## Review history")
        .map_or("", |(_, rest)| rest);
    let history = history.split("\n## ").next().unwrap_or("");
    match history
        .lines()
        .filter(|l| l.contains("FAITHFUL") || l.contains("CHANGES REQUIRED"))
        .next_back()
    {
        None => Some("its spec's Review history holds no verdict, so none FAITHFUL".to_owned()),
        Some(l) if l.contains("CHANGES REQUIRED") => {
            Some("its spec's last verdict is CHANGES REQUIRED, not FAITHFUL".to_owned())
        }
        Some(_) => None,
    }
}

/// Does the feature directory `dir` hold a `queue.txt` of another form than the builders' (a page session's), which walks it out?
fn foreign_queue(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join(super::FILE)).is_ok_and(|t| super::parse(&t).is_err())
}

/// The feature directories' names under `clone/specs` this module names, in name order (the module's doc).
#[must_use]
pub fn features(clone: &Path) -> Vec<String> {
    // GUARD_EDIT_OK: feature 470 T135 - read once a ranking (three walks asked it)
    super::memo::kept("unqueued", clone, || read_features(clone))
}

/// [`features`] read afresh.
fn read_features(clone: &Path) -> Vec<String> {
    let dirs: Vec<_> = std::fs::read_dir(clone.join("specs"))
        .map(|d| {
            d.filter_map(Result::ok)
                .map(|e| e.path())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
        .into_iter()
        .filter(|d| d.join("tasks.md").is_file() && !foreign_queue(d))
        .collect();
    // every spec in one read (472 T12, `facts::spec_texts`), not a `git show` each
    let specs = super::facts::spec_texts(&dirs, "spec.md");
    let mut out: Vec<String> = dirs
        .iter()
        .zip(&specs)
        .filter(|(_, s)| ready(s))
        .filter_map(|(d, _)| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::ready;

    #[test]
    fn a_spec_is_ready_when_open_and_its_last_verdict_is_faithful() {
        let h =
            "\n## Review history\n\n- round 1: CHANGES REQUIRED, 2 items.\n- round 2: FAITHFUL.\n";
        assert!(ready(&format!("**Status**: Open\n{h}")));
        assert!(ready(&format!(
            "**Status**: Started 2026-11-28\n{h}\n## Next\n\nCHANGES REQUIRED quoted after\n"
        )));
        for s in [
            "Done 2026",
            "Superseded by 9",
            "Withdrawn",
            "Deferred - later",
            "Draft",
            "draft",
        ] {
            assert!(!ready(&format!("**Status**: {s}\n{h}")), "{s}");
        }
        assert!(!ready(h), "no status line");
        assert!(!ready("**Status**: Open\n"), "no review history");
        assert!(!ready(&format!(
            "**Status**: Open\n{h}- round 3: CHANGES REQUIRED, 1 item.\n"
        )));
        assert!(ready(&format!(
            "**Status**: Open\n{h}- amended in place.\n"
        )));
    }
}
