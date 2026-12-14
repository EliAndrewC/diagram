//! Check 9 (477 T479): a task's plan section stands once across the plan's files - `plan.md` and the parts it lists (477 T238).
//! A section is a task's run of `## ` or `### ` headings led by its id (its section, then its Approach), as the roll-over cuts it
//! (`plan_parts`'s `cuts`); a bundle's heading leads each of its tasks; a heading inside a code fence leads nothing. WHY: on
//! 2026-12-12/13 the session's hand merges and re-files left 477's T462 twice - a `make task-add` stub in
//! `plan/54-t460-to-t462.md` beside the landed section in `plan/55-t462.md` - and `make arbiter-ruled` recorded the stub's blocks
//! CLEAR; nothing said so.

use std::collections::BTreeMap;
use std::path::Path;

use l7r_shared::plan_text::{leading_tasks, STUB_TITLE};
use l7r_shared::speckit::archive::plan_parts;

use super::read;

/// Check 9's fix.
pub(super) const TWICE: &str = "- a hand merge or re-file laid it again (477 T479): keep the written copy, remove the other (an unfilled `make task-add` stub most often), and drop a part it empties from plan.md's list";

/// Check 9: each task's plan section after its first, at its heading's line, naming where the first stands (feature-relative) -
/// where the two stand in different files, or either is an unfilled `make task-add` stub (its heading's title `STUB_TITLE`). Two
/// written sections of one task in one file are left alone: an unsplit plan of the old layout wrote a task's sub-sections apart
/// (417's ticked T31, its conversions C2 and C1 at lines 131 and 491; observed 2026-12-13, method: this check run over every
/// feature's plan).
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
            if led.is_empty() || led == last || addendum(title) || repair(title) {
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

/// Whether a task's heading titled `title` adds to its section rather than opening one: its Approach (checklist part A, or a
/// range's "shared approach"), a lettered part (`part B`, `part C`) or its performance checklist, which a builder may write after
/// other tasks' sections (417's T44 part B and T31 part C, 444's T37 Approach; observed 2026-12-13, method: this check run over
/// every feature's plan).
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

/// Whether a heading's words name a repair's own section, `### T<n> repair r<m> (<why>)` (477 T342's form for an archived task's
/// repair), which opens no second copy of T<n>'s: 477's `plan/80-t488-repair-r514.md` was named T488's twice, refusing every
/// `make decide` of the feature (477 T520, observed 2026-12-14).
fn repair(words: &[&str]) -> bool {
    words.windows(2).any(|w| {
        w[0] == "repair"
            && w[1].len() > 1
            && w[1].starts_with('r')
            && w[1][1..].bytes().all(|b| b.is_ascii_digit())
    })
}

/// Whether `title` heads a lane repair's own section, `T<n> repair r<m> (<why>)` (`scripts/container/builder/fix.md`, 477 T342): a
/// section of its own, judged and capped from its own first heading, never its task's again (477 T522: 477's T488 repair r514, rolled
/// into a part of its own, refused every `make decide` of the feature, 2026-12-14).
fn repair(title: &str) -> bool {
    let words: Vec<&str> = title.split_whitespace().collect();
    words.get(1) == Some(&"repair")
        && words.get(2).is_some_and(|r| {
            r.strip_prefix('r')
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
}
