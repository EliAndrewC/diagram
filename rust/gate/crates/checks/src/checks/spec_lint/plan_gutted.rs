// Check 12: a `make task-add` stub's heading stands over its body. Two stubs are alike but for their ids, so a text merge of two added at
// one place takes the body once and marks a conflict around the headings alone, and both sides kept of each leave one of the two tasks
// its headings with nothing under them. The next plan review of the feature, another task's, is then refused for the lost items.
//
// Read are the stub's two headings, `### <task> (<why: ...>)` and `### <task> Approach (checklist part A)`, outside a code fence. A body
// is any line with words before the next heading, a line of markers (`<!-- ... -->`) aside: prose with no numbered item is one.

use std::path::Path;

use l7r_base::plan_text::{leading_tasks, STUB_TITLE};
use l7r_records::features::archive::plan_parts;

use super::read;

// The title, after the id, of a stub's second heading.
const APPROACH: &str = "Approach (checklist part A)";

// Check 12's fix.
pub(super) const GUTTED: &str = "has nothing under it - a merge of two stubs kept both headings and one body: copy the body under the same heading of another unfilled stub (it is the same for every task), or, where the task is closed, remove its headings";

// Check 12: each stub heading of the plan's files with no words under it, at its line.
// PROCESS: GUESS - no process decision owns this check yet.
pub(super) fn check_plan_gutted(spec_dir: &Path) -> Vec<String> {
    let mut bad = Vec::new();
    for file in plan_parts::files(spec_dir) {
        let text = read(&file);
        let mut fenced = false;
        // the stub heading no words have followed yet: its line and its title
        let mut open: Option<(usize, &str)> = None;
        // past the last line, a heading's place, which closes the last section
        for (n, line) in text.lines().chain(["#"]).enumerate() {
            let heading = !fenced && line.starts_with('#');
            if heading {
                bad.extend(open.take().map(|(at, title)| {
                    format!(
                        "{}:{at}: the plan heading `{title}` {GUTTED}",
                        file.display()
                    )
                }));
                let title = line.trim_start_matches('#').trim();
                let stub = title.ends_with(STUB_TITLE) || title.ends_with(APPROACH);
                open = Some((n + 1, title)).filter(|_| stub && !leading_tasks(title).is_empty());
            } else if !line.trim().is_empty() && !line.starts_with("<!--") {
                open = None;
            }
            fenced ^= line.starts_with("```");
        }
    }
    bad
}
