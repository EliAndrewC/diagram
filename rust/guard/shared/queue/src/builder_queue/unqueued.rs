// AN OPEN FEATURE WITH NO QUEUE (470 T16, found 2026-12-01): features 467-474 - 115 open tasks, their specs FAITHFUL - had neither a
// `queue.txt` nor a started task, so the class walk ([`crate::builder_queue::readings::open_bugfix`], which read the started and
// queued features) and the policy's unlisted walk (which puts forward the features the record names `all` or `floor`) passed every
// one over, and `make builder-next` said "0 of 6 builders in flight" with every tree free. A feature named here is walked by both:
// its class work ranks in its class, and its other open boxes at its form, each briefed as an unlisted task is. Under the builder
// tier (FR-012) nothing is queued, so its boxes are its list, as a queue's READY lines are a queued feature's.
//
// A BUILDERS' QUEUE NAMES ONLY ITS LINES (470 T68, found 2026-12-02): until T68 any `queue.txt` walked its feature out, so features
// 467, 469, 470, 472 and 473 - 50 open tasks, 473's queue only its header - offered none but their class work once their queues'
// lines were landed or in flight, and `make builder-next` named no pick and no reason with a slot free. A builders' queue now quiets
// only the tasks its lines name (the unlisted walk's `listed`); its feature's other open boxes are offered at its form.
//
// WHICH FEATURE: a directory under `specs/` with a `tasks.md`, no `queue.txt` of another form than the builders' (a page session's
// queue is no builder's), a spec whose `**Status**:` opens with none of Done, Superseded, Withdrawn, Deferred or
// Draft, and whose `## Review history`'s last verdict - its last line naming FAITHFUL or CHANGES REQUIRED - is FAITHFUL (an
// amendment's round under review hands out none until it is faithful again). Its open boxes, set-downs and holds are the walks' own.
// GUARD_EDIT_OK: feature 470 T16 - a new reading, the open FAITHFUL features no queue or start names

use std::path::Path;

// The closing and not-yet-open Status words, lowercased: [`l7r_records::features::CLOSING`]'s three, and the two that hold a feature back.
const NOT_OPEN: [&str; 5] = ["done", "superseded", "withdrawn", "deferred", "draft"];

// Is the spec text `spec` open and its last verdict FAITHFUL?
#[must_use]
pub fn ready(spec: &str) -> bool {
    held_back(spec).is_none()
}

// GUARD_EDIT_OK: feature 477 T63 - the one condition that holds a feature back named, where one reason named three
// Why the spec text `spec` is not [`ready`], the one condition that holds (477 T63: `make builder-next` said "not open and FAITHFUL,
// or set down" for 479, whose verdict was FAITHFUL and whose Status opened Draft): its Status word, no Status line, or its last
// verdict; `None` where it is ready.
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

// GUARD_EDIT_OK: feature 477 T66 - the reason a feature is not put forward names only a cause it checked
// Why a feature the policy's unlisted walk reached (by its class work) is not put forward, from the causes checked in turn: its spec
// ([`held_back`]), a page session's queue (`foreign`), its set-down since its last start (`set_down`, the log's own reading), the
// open features' reading that failed (`unread`, [`crate::builder_queue::readings::open_unqueued`]'s error), its log unread, and
// else a reason that names no cause (477 T66: "set down since its last start" was said where nothing was set down).
#[must_use]
pub fn not_forward(
    spec: &str,
    foreign: bool,
    set_down: Result<bool, String>,
    unread: Option<&str>,
) -> String {
    if let Some(held) = held_back(spec) {
        return held;
    }
    if foreign {
        return "its queue.txt is a page session's, not a builders' queue".to_owned();
    }
    match (set_down, unread) {
        (Ok(true), _) => "set down since its last start".to_owned(),
        (_, Some(e)) => format!("the open features could not be read: {e}"),
        (Err(e), None) => format!("its set-down or start log could not be read: {e}"),
        (Ok(false), None) => {
            "not among the open features put forward, its Status, verdict, queue and set-downs clear"
                .to_owned()
        }
    }
}

// Does the feature directory `dir` hold a `queue.txt` of another form than the builders' (a page session's), which walks it out?
pub(crate) fn foreign_queue(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join(l7r_base::names::QUEUE_FILE))
        .is_ok_and(|t| super::parse(&t).is_err())
}

// The feature directories' names under `clone/specs` this module names, in name order (the module's doc).
#[must_use]
pub fn features(clone: &Path) -> Vec<String> {
    // GUARD_EDIT_OK: feature 470 T135 - read once a ranking (three walks asked it)
    super::memo::kept("unqueued", clone, || read_features(clone))
}

// [`features`] read afresh.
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
    // every spec in one read (472 T12, `facts::spec_texts`), not a `git show` each; and only those whose feature moved since the
    // task index kept it (477 T356, the GM's index: closed features skipped) - GUARD_EDIT_OK: feature 477 T356
    let facts = super::task_index::spec_facts(&dirs);
    let mut out: Vec<String> = dirs
        .iter()
        .zip(&facts)
        .filter(|(_, f)| f.ready)
        .filter_map(|(d, _)| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::{not_forward, ready};

    // 477 T66: each cause said only where it was checked and holds, in turn; "set down" only where the log says so.
    #[test]
    fn a_feature_not_put_forward_is_said_by_the_cause_that_holds() {
        let open = "**Status**: Open\n## Review history\n- round 1: FAITHFUL.\n";
        let say = |spec: &str, foreign: bool, down: Result<bool, String>, unread: Option<&str>| {
            not_forward(spec, foreign, down, unread)
        };
        assert_eq!(
            say("**Status**: Draft\n", true, Ok(true), None),
            "its spec's Status is Draft, not open"
        );
        assert_eq!(
            say(open, true, Ok(true), None),
            "its queue.txt is a page session's, not a builders' queue"
        );
        assert_eq!(
            say(open, false, Ok(true), Some("e")),
            "set down since its last start"
        );
        assert_eq!(
            say(open, false, Ok(false), Some("tasks.md: bad")),
            "the open features could not be read: tasks.md: bad"
        );
        assert_eq!(
            say(open, false, Err("log: bad".to_owned()), None),
            "its set-down or start log could not be read: log: bad"
        );
        assert_eq!(
            say(open, false, Ok(false), None),
            "not among the open features put forward, its Status, verdict, queue and set-downs clear"
        );
    }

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
