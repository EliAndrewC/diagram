// A DAY OF THE COORDINATING SESSION'S PAST ITS LINE, on its way to a task of its own. The count of its turns finds one as the day ends
// (`make session-turns`'s, in the lane's watch crate), and the promotion's runner files it beside the next batch's run (the tier crate's
// `snapshot/busy_day.rs`): the two crates know nothing of each other, so the day waits here between them, in the lane's directory.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

fn file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join("busy-day.json")
}

// Keeps `day` to be filed: what its task's title says of it, and its figures. A day still waiting is written over by the newer one,
// whose table shows them both.
//
// # Errors
// The file could not be written.
pub fn keep(common: &Path, day: &str, said: &str, figures: &str) -> std::io::Result<()> {
    let kept = json!({"day": day, "said": said, "figures": figures});
    std::fs::write(file(common), kept.to_string())
}

// The day waiting, its words and its figures.
#[must_use]
pub fn waiting(common: &Path) -> Option<[String; 3]> {
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(file(common)).ok()?).ok()?;
    let of = |k: &str| kept[k].as_str().map(str::to_owned);
    Some([of("day")?, of("said")?, of("figures")?])
}

// Forgets the day waiting: it is filed, or an open task holds the matter.
pub fn done(common: &Path) {
    let _ = std::fs::remove_file(file(common));
}

// The answers `make task-add` is given, as its recipe hands them on.
#[must_use]
pub fn answers(day: &str, said: &str) -> Vec<(&'static str, String)> {
    let title = format!("on {day} the coordinating session {said}: whether that is too many for the work done is settled first, then the largest cause is taken away or handed to a helper");
    let rest = [
        ("TASK_KIND", "local/tooling"),
        ("TASK_RULE", "unsettled"),
        ("TASK_PRIORITY", "no"),
        ("TASK_BLOCKING", "0"),
        ("TASK_RESEARCH", "rendering"),
        // its aim is fewer wakes and turns
        ("TASK_TYPE", "Lane, Token-efficiency"),
        ("TASK_SORT", "changed"),
        ("TASK_SPEEDUP", "no: a count of wakes and commands"),
        (
            "TASK_LANDS_CODE",
            "the lane or a guard, where a cause is taken away",
        ),
        ("TASK_DOCS_MINUTES", "0"),
    ];
    let mut all = vec![("TASK_TITLE", title)];
    all.extend(rest.map(|(k, v)| (k, v.to_owned())));
    all
}
