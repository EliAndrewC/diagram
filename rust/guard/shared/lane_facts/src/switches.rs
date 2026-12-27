// The research switch's one reader: the `research` entry of `.settings/switches.toml`, `open` (research runs when a decision
// needs it) or `deferred` (no search pass and no page session starts unasked, and a physical task's boxes may be answered
// `deferred: UNRESEARCHED`). The guard, the tick and the switches tool (`l7r-gate switches`) all read it here, since the guard
// builds on no gate crate.
//
// A missing or malformed entry reads `open`, a malformed one saying MALFORMED in its why. `open` is the state in which the
// research rules bind, so a broken file never silently defers research.
//
// A file missing from a tree of this project reads `open` too, but does not mean that the switch was never set: research may have
// been deferred in it. So `missing` is set and `why` is [`l7r_base::settings::missing`]'s sentence, for the guard to refuse a
// research start with and `make switches` to show.

use std::path::Path;

use l7r_text::settings_file::{entries, SWITCHES};
use serde_json::{Map, Value};

// The record by the name it had before it was TOML, which a tree on an older base still holds and the tests of every reader write. A
// reader asks [`SWITCHES`] which of the two a tree holds.
pub const FILE: &str = SWITCHES.before;
// The research axis' states, the default first.
pub const RESEARCH_STATES: [&str; 2] = ["open", "deferred"];
// The answer a deferred research box carries on its own line.
pub const DEFERRED_ANSWER: &str = "deferred: UNRESEARCHED";

// The research axis as read: its state and, where thrown, why, by whom and when; `why` names a malformed entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Research {
    pub state: String,
    pub why: String,
    pub who: String,
    pub utc: String,
    // The record is missing from a tree of this project: `why` says which file, where and from which build.
    pub missing: bool,
}

impl Research {
    // Is research deferred?
    #[must_use]
    pub fn deferred(&self) -> bool {
        self.state == "deferred"
    }

    fn open(why: String) -> Self {
        Self {
            state: "open".to_owned(),
            why,
            ..Self::default()
        }
    }
}

fn text(raw: &Value, key: &str) -> String {
    raw[key].as_str().unwrap_or_default().to_owned()
}

// PROCESS: RESEARCH_WAITS_ON_SWITCH.open_is_silent
// The research axis of `data`, the file's parsed text (`None` where it did not parse).
#[must_use]
pub fn research_of(data: Option<&Map<String, Value>>) -> Research {
    let Some(data) = data else {
        return Research::open(
            "the switch record is MALFORMED - research reads open, its rules in force".to_owned(),
        );
    };
    let Some(raw) = data.get("research") else {
        return Research::open(String::new());
    };
    let state = raw["state"].as_str().unwrap_or_default();
    if !RESEARCH_STATES.contains(&state) {
        return Research::open(format!(
            "the research entry is MALFORMED (state {}, not one of ('open', 'deferred')) - research reads open, its rules in force",
            raw["state"]
        ));
    }
    Research {
        state: state.to_owned(),
        why: text(raw, "why"),
        who: text(raw, "who"),
        utc: text(raw, "utc"),
        missing: false,
    }
}

// PROCESS: RESEARCH_WAITS_ON_SWITCH.missing_record_refused
// PROCESS: MISSING_SETTINGS_RECORD_SAID.rule_kept_meanwhile
// The research axis of the repository at `root`; no file is the default, `open`, said where `root` is a tree of this project.
#[must_use]
pub fn research(root: &Path) -> Research {
    let file = SWITCHES.at(root);
    if let Some(gone) = l7r_base::settings::missing(root, file) {
        return Research {
            missing: true,
            ..Research::open(gone)
        };
    }
    let Ok(body) = std::fs::read_to_string(root.join(file)) else {
        return Research::open(String::new());
    };
    research_of(entries(file, &body).ok().as_ref())
}

#[cfg(test)]
mod tests;
