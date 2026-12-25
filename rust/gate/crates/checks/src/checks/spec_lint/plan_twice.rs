// Check 9: a task's plan section stands once across the plan's files, `plan.md` and the parts it lists. A hand merge or a re-file can
// leave an unfilled `make task-add` stub beside the written section, and a tool that reads the stub then judges the wrong text with
// nothing said.
//
// A section is a task's run of `## ` or `### ` headings led by its id (its section, then its Approach), as the roll-over cuts it
// (`plan_parts`'s `cuts`). A bundle's heading leads each of its tasks, and a heading inside a code fence leads nothing.

use std::collections::BTreeMap;
use std::path::Path;

use l7r_base::plan_text::{leading_tasks, STUB_TITLE};
use l7r_records::features::archive::plan_parts;

use super::read;

// Check 9's fix.
pub(super) const TWICE: &str = "- a hand merge or re-file laid it again (477 T479): keep the written copy, remove the other (an unfilled `make task-add` stub most often), and drop a part it empties from plan.md's list";

// Check 9: each task's plan section after its first, at its heading's line, naming where the first stands (feature-relative). It is
// said where the two stand in different files, or where either is an unfilled `make task-add` stub (its heading's title is
// `STUB_TITLE`). Two written sections of one task in one file are left alone, because an unsplit plan of the old layout wrote a task's
// sub-sections apart.
// PROCESS: SPEC_WORKING_FILES_WHOLE.plan_section_stands_once
pub(super) fn check_plan_twice(spec_dir: &Path) -> Vec<String> {
    let mut first: BTreeMap<String, (String, String, bool)> = BTreeMap::new();
    let mut bad = Vec::new();
    for file in plan_parts::files(spec_dir) {
        let name = file
            .strip_prefix(spec_dir)
            .unwrap_or(&file)
            .to_string_lossy()
            .into_owned();
        let text = read(&file);
        let (mut fenced, mut last) = (false, Vec::new());
        for (n, line) in text.lines().enumerate() {
            if line.starts_with("```") {
                fenced = !fenced;
                continue;
            }
            if fenced || !(line.starts_with("## ") || line.starts_with("### ")) {
                continue;
            }
            let title = line.trim_start_matches('#').trim();
            let led = leading_tasks(title);
            if led.is_empty() || led == last || addendum(title) {
                continue;
            }
            let here = format!("{name}:{}", n + 1);
            let stub = title.ends_with(STUB_TITLE);
            for id in &led {
                match first.get(*id) {
                    Some((was, in_file, was_stub)) if *in_file != name || *was_stub || stub => bad
                        .push(format!(
                            "{}:{}: task {id}'s plan section stands twice, first at {was} {TWICE}",
                            file.display(),
                            n + 1
                        )),
                    Some(_) => {}
                    None => {
                        first.insert((*id).to_owned(), (here.clone(), name.clone(), stub));
                    }
                }
            }
            last = led;
        }
    }
    bad
}

// Whether a task's heading titled `title` adds to its section rather than opening one: its Approach (checklist part A, or a range's
// "shared approach"), a lettered part (`part B`, `part C`) or its performance checklist. A builder may write any of these after other
// tasks' sections.
fn addendum(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let lettered = words.windows(2).any(|w| {
        w[0] == "part" && w[1].len() == 1 && w[1].bytes().all(|b| b.is_ascii_alphabetic())
    });
    lettered
        || repair(&words)
        || lower.contains("approach")
        || lower.contains("performance checklist")
}

// Whether a heading's words name a repair's own section, `### T<n> repair r<m> (<why>)`, written for a repair of an archived task. It
// opens no second copy of the task's section, in the same part or in one of its own; read as one, it would refuse every `make decide`
// of the feature.
fn repair(words: &[&str]) -> bool {
    words.windows(2).any(|w| {
        w[0] == "repair"
            && w[1].len() > 1
            && w[1].starts_with('r')
            && w[1][1..].bytes().all(|b| b.is_ascii_digit())
    })
}
