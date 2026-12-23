// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL
//
// AN OVERFLOW FEATURE NEEDS NO NEW APPROVAL (489 T53; the GM, 2026-12-18: his approval "should not apply to "overflow" features,
// i.e. when we exceed 99 tasks in a feature and a new one is filed"). Its spec names the feature it overflowed from in place of a
// quote ([`FORM`]), and the line stands only where the repository shows it: that predecessor has filed every task its cap allows,
// and either `make task-move` carried a task of it into the new feature (`specs/task-map.tsv`, 489 D5, D9) or its spec's
// `**Successors**:` line names the new feature (the cap's refusal, 489 D3). Every other new feature still needs the GM's words.
// WHY (2026-12-18): 492 to 495, claimed by 489 T07's move, had their four spec cycles refused at commit, no cycle's transcript
// holding the GM's words, and 153 tasks waited about 4 hours for his answer.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use l7r_records::features::{feature_dirs, lookup, moved, py_name, successors, tasks, TASK_CAP};

// The overflow line's form, for a refusal to print; the date is the GM's standing words'.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.overflow_line
pub const FORM: &str = "**Approved**: overflow of <predecessor's number> (the GM, 2026-12-18)";

static LINE: LazyLock<Regex> = LazyLock::new(|| {
    super::re(r"(?m)^\*\*Approved\*\*: overflow of (\d{3,}) \(the GM, 2026-12-18\)[ \t]*$")
});

// The predecessor the spec text `text`'s overflow line names, none without a well-formed one.
pub(super) fn predecessor(text: &str) -> Option<String> {
    let found = LINE.captures(text).ok().flatten()?;
    Some(found[1].to_owned())
}

// [`problem`] of the spec text `text`'s overflow line, for feature `number` in the repository `top`; none without such a line. The
// map and the predecessor's spec are read as the spec is: the tree's where `worktree`, else the index's. Apart from its caller,
// which is generic: a closure there is compiled once a caller, and the copy no test drives is a line coverage refuses.
pub(super) fn asked(text: &str, top: &str, number: &str, worktree: bool) -> Option<&'static str> {
    let from = predecessor(text)?;
    let read = |rel: &str| super::text_of(top, rel, worktree);
    Some(problem(Path::new(top), number, &from, &read))
}

// Nothing where feature `number` is `from`'s overflow in the repository `top`, else `overflow-unnamed` (no successor of it) or
// `overflow-under-cap`. `read` gives a file of the repository as the command would commit it. The GM's "i.e. when we exceed 99
// tasks" is asked on both routes: a feature moved out of one under the cap is no overflow.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.overflow_line
fn problem(top: &Path, number: &str, from: &str, read: &dyn Fn(&str) -> String) -> &'static str {
    let opens = format!("{from}-");
    let dir = feature_dirs(&top.join("specs"))
        .into_iter()
        .find(|d| py_name(d).starts_with(&opens));
    let Some(dir) = dir.filter(|_| from != number) else {
        return "overflow-unnamed";
    };
    let carried = moved::parse(&read(moved::MAP))
        .unwrap_or_default()
        .iter()
        .any(|m| m.from.0 == from && m.to.0 == number);
    let named = || {
        successors(&read(&format!("{}/spec.md", lookup::place_of(&dir).1)))
            .iter()
            .any(|n| n == number)
    };
    if !carried && !named() {
        "overflow-unnamed"
    } else if filed(&dir) + 1 < TASK_CAP {
        "overflow-under-cap"
    } else {
        ""
    }
}

// How many tasks the feature at `dir` has ever filed: its boxes, open, done or moved away, and the ids handed out to other trees.
// The cap's own count (`task_add::id::count`) leaves out the moved ones, so a feature emptied by its move would read under the cap.
fn filed(dir: &Path) -> usize {
    let number =
        |id: &str| -> Option<u128> { id.trim_matches(|c: char| !c.is_ascii_digit()).parse().ok() };
    tasks::all_text(dir)
        .unwrap_or_default()
        .lines()
        .filter_map(tasks::line_id)
        .filter_map(number)
        .chain(tasks::reserved(dir))
        .collect::<BTreeSet<u128>>()
        .len()
}
