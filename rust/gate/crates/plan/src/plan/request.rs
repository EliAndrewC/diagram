// The request that a plan review and the lint judge a section against: a feature's `request.md`, or a standalone task's own file.
//
// A standalone task has no feature, so its home holds no `request.md`: what was asked stands in its file, the title and the words before
// the heading of its section.

use std::path::Path;

use karo_os::plan_text::leading_tasks;
use karo_records::features::{archive, lookup::is_home_dir, task_view};

// The feature directory's whole request, its parts too where it is split; of the standalone tasks' home, the title and the words before
// the section of each open task that a heading in `texts` names, and of no other task, so that one's words are never another's.
pub(super) fn of(spec_dir: &Path, texts: &[&str]) -> String {
    if !is_home_dir(spec_dir) {
        return archive::request::full_with(spec_dir, super::once::text);
    }
    let named: Vec<&str> = texts.iter().flat_map(|t| headed(t)).collect();
    super::once::files(spec_dir)
        .iter()
        .filter(|f| f.open && named.contains(&task_view::own_id(f)))
        .filter_map(|f| f.task.as_ref().ok())
        .map(|t| {
            let asked: Vec<&str> = t
                .text
                .lines()
                .take_while(|l| headed(l).is_empty())
                .collect();
            let asked = asked.join("\n");
            format!("## {}: {}\n\n{}\n\n", t.id, t.title, asked.trim())
        })
        .collect()
}

// The tasks whose own headings stand in `text`.
fn headed(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| l.starts_with('#'))
        .flat_map(|l| leading_tasks(l.trim_start_matches('#').trim_start()))
        .collect()
}
