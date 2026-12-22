// The decision a conversion replaced, in its process-format bundle (500 T85, the GM 2026-12-22: no new conversion starts until a
// wrong one's cause is fixed): `decision.md` as it stood at the conversion's base commit, found in git, for the standards' rule
// `old_rules_kept`. WHY: 500 T58's conversion narrowed EXPENSIVE_RUN_NOT_REPEATED's reset from an engine edit to a `.py` edit and
// passed process-format four times, its bundles never holding the text it replaced, so no reader could see the change.

use std::path::Path;
use std::process::Command;

use super::place;

// What git prints for `args` under `root`, None where it fails.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&done.stdout).into_owned())
}

// The commit holding the decision the ident `name` was converted from, and its text: HEAD where the conversion stands uncommitted,
// else the parent of the last commit that took `decision.md` out. None for an ident first written in the new layout.
fn old(root: &Path, name: &str) -> Option<(String, String)> {
    let path = format!("{}decision.md", place(name));
    let at = |rev: &str| -> Option<(String, String)> {
        let sha = git(root, &["rev-parse", "--short=10", "--verify", "-q", rev])?;
        let text = git(root, &["show", &format!("{rev}:{path}")])?;
        Some((sha.trim().to_owned(), text))
    };
    at("HEAD").or_else(|| {
        let args = ["log", "-1", "--diff-filter=D", "--format=%H", "--", &path];
        at(&format!("{}^", git(root, &args)?.trim()))
    })
}

// The bundle's section on the decision `name` was converted from, a later run's where `later`; empty where there is none.
pub(super) fn section(root: &Path, name: &str, later: bool) -> String {
    let Some((commit, text)) = old(root, name) else {
        return String::new();
    };
    let which = if later {
        "On this later run, rule each old rule the diff touches or the previous verdict rules BROKEN under `old_rules_kept`; the rest are context."
    } else {
        "Rule EVERY old rule in it."
    };
    format!(
        "\n## The old decision this directory replaced ({}decision.md at {commit}), for `old_rules_kept`\n\n{which} An old rule is each thing it says is refused, let through, reset, counted, escaped or limited, with its condition and its figure: KEPT, CHANGED or LOST in the ident's files below. CHANGED or LOST is `old_rules_kept: BROKEN` unless a history.md entry records the ruling that changed the rule; a task that changed the code is none, unless the entry gives the ruling it carried out, nor is an entry that describes the code or files its fault. Reply under `old_rules_kept` with one line for each old rule ruled, `old rule: \"<its words>\" - KEPT | CHANGED | LOST`, so none is passed over; then, for EACH broken one, a whole block of its own opening `old_rules_kept: BROKEN`, a finding each: the close-out reads one finding a BROKEN line.\n\n{}",
        place(name),
        super::review::fenced(&text)
    )
}
