// AN OPEN FEATURE NO START NAMES: the walk that reads the started features ([`crate::builder_queue::readings::open_bugfix`]) would pass
// over one however many open tasks it holds, and `make builder-next` would name no pick with every tree free. A feature named here is
// walked: its class work ranks in its class, and its other open boxes at its form, each briefed as any task is.
//
// WHICH FEATURE: a directory under `specs/` with a `tasks.md`, a spec whose `**Status**:` opens with none of Done, Superseded, Withdrawn,
// Deferred or Draft, and whose `## Review history`'s last verdict - its last line naming FAITHFUL or CHANGES REQUIRED - is FAITHFUL (an
// amendment's round under review hands out none until it is faithful again). Its open boxes, set-downs and holds are the walks' own.

use std::path::Path;

// The closing and not-yet-open Status words, lowercased: [`karo_records::features::CLOSING`]'s three, and the two that hold a feature back.
const NOT_OPEN: [&str; 5] = ["done", "superseded", "withdrawn", "deferred", "draft"];

// Is the spec text `spec` open and its last verdict FAITHFUL?
#[must_use]
pub fn ready(spec: &str) -> bool {
    held_back(spec).is_none()
}

// Why the spec text `spec` is not [`ready`], the one condition that holds named, so the reader knows which to mend: its Status word, no
// Status line, or its last verdict; `None` where it is ready.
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
        Some(l) if karo_records::features::refusal::says_not_faithful(l) => {
            Some("its spec's last verdict is NOT FAITHFUL".to_owned())
        }
        Some(_) => None,
    }
}

// Why a feature the policy's unlisted walk reached (by its class work) is not put forward, from the causes checked in turn, so that no
// cause is named that was not found: its spec ([`held_back`]), its set-down since its last start
// (`set_down`, the log's own reading), the open features' reading that failed (`unread`,
// [`crate::builder_queue::readings::open_unqueued`]'s error), its log unread, and else a reason that names no cause.
#[must_use]
pub fn not_forward(spec: &str, set_down: Result<bool, String>, unread: Option<&str>) -> String {
    if let Some(held) = held_back(spec) {
        return held;
    }
    match (set_down, unread) {
        (Ok(true), _) => "set down since its last start".to_owned(),
        (_, Some(e)) => format!("the open features could not be read: {e}"),
        (Err(e), None) => format!("its set-down or start log could not be read: {e}"),
        (Ok(false), None) => {
            "not among the open features put forward, its Status, verdict and set-downs clear"
                .to_owned()
        }
    }
}

// The feature directories' names under `clone/specs` this module names, in name order (the module's doc).
#[must_use]
pub fn features(clone: &Path) -> Vec<String> {
    // kept for the ranking, whose walks each ask it
    super::memo::kept("unqueued", clone, || read_features(clone))
}

// [`features`] read afresh.
fn read_features(clone: &Path) -> Vec<String> {
    let dirs: Vec<_> = karo_records::features::spec_dir::all(clone)
        .into_iter()
        .filter(|d| karo_records::features::spec_dir::has_tasks(d))
        .collect();
    // the task index reads only the specs that moved since it kept them, and those in one git call
    let facts = super::task_index::spec_facts(&dirs);
    let mut out: Vec<String> = dirs
        .iter()
        .zip(&facts)
        .filter(|(_, f)| f.ready)
        .filter_map(|(d, _)| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    // the standalone tasks have no spec to be ruled on: each is put forward as it is filed (498 T24)
    let home = karo_records::features::spec_dir::dir(clone, karo_text::names::STANDALONE);
    if home.is_dir() {
        out.push(karo_records::features::spec_dir::name(&home));
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::{held_back, not_forward, ready};

    // Each cause is said only where it was checked and holds, in turn; "set down" only where the log says so.
    #[test]
    fn a_feature_not_put_forward_is_said_by_the_cause_that_holds() {
        let open = "**Status**: Open\n## Review history\n- round 1: FAITHFUL.\n";
        let say = |spec: &str, down: Result<bool, String>, unread: Option<&str>| {
            not_forward(spec, down, unread)
        };
        assert_eq!(
            say("**Status**: Draft\n", Ok(true), None),
            "its spec's Status is Draft, not open"
        );
        assert_eq!(
            say(open, Ok(true), Some("e")),
            "set down since its last start"
        );
        assert_eq!(
            say(open, Ok(false), Some("tasks.md: bad")),
            "the open features could not be read: tasks.md: bad"
        );
        assert_eq!(
            say(open, Err("log: bad".to_owned()), None),
            "its set-down or start log could not be read: log: bad"
        );
        assert_eq!(
            say(open, Ok(false), None),
            "not among the open features put forward, its Status, verdict and set-downs clear"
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
        // a refusal in its own words is no pass, its NOT bolded or not
        for refused in ["NOT FAITHFUL", "**NOT** FAITHFUL"] {
            let said = held_back(&format!("**Status**: Open\n{h}- round 3: {refused}.\n"));
            let want = Some("its spec's last verdict is NOT FAITHFUL");
            assert_eq!(said.as_deref(), want, "{refused}");
        }
        assert!(ready(&format!(
            "**Status**: Open\n{h}- amended in place.\n"
        )));
    }
}
