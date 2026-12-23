// `l7r-gate plan section <feature> <task[,task]> [--cited]` (451 T501, `make plan-section`): exactly a task's plan sections - every
// heading of its own, a bundle heading naming it included - from plan.md, or from plan-done.md for an archived task, and with `--cited`
// the sections those name by task id, one level. WHY: builders read their sections by grep and sed over the whole plan, 3.68 MB of plan
// text in their tool results over 2026-11-26/27, 14.7% of them (451 T499,
// `docs/process/PLAN_READ_BY_SECTION/measurements/2026-11-27/plan-reads/results.md`), and each result is paid again as cached input every
// later turn (the GM 2026-11-27: token cost is as important as task throughput). A plan decision's id (`D21`) prints that decision's
// section the same way (461 T181: it was read as the task `TD21` and refused). Any other words are a heading's opening text (`Step 2`, `The
// steps`), printing each heading so opening to the next heading of its level or above (474 T22, 472 T32: a 463 step unit, which no task
// heading opens, printed "`TStep`: no section of its own", 2026-12-01).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::sections::{blocks, leading_tasks, re, strip_archive, task_sections};

// The files a task's sections are looked for in, in order: the live plan, then its archive.
const FILES: [&str; 2] = ["plan.md", "plan-done.md"];

// Each file's sections, parsed on first need: plan-done.md only for a task plan.md has no section of, and of a split archive only the
// parts the index names for that task (451 T537: never the 3.6 MB whole).
struct Plans<'a> {
    dir: &'a Path,
    parsed: [Option<BTreeMap<String, String>>; 2],
}

// The text of `name` a reader of `task` opens: plan.md whole, plan-done.md's parts holding the task (or the flat file).
fn text_for(dir: &Path, name: &str, task: &str) -> String {
    if name == "plan.md" {
        // the whole open plan, its rolled-over parts too (477 T238)
        return l7r_records::features::archive::plan_parts::full(dir);
    }
    let archived = l7r_records::features::archive::task_text(
        &l7r_records::features::archive::files(dir),
        name,
        task,
    );
    with_closed(dir, archived)
}

// The whole archived plan of `dir`, `name`, with the text of each finished task that is a file of its own (498 T07).
fn archived(dir: &Path, name: &str) -> String {
    use l7r_records::features::archive;
    with_closed(dir, archive::text(&archive::files(dir), name))
}

// `archived` with the text of each finished task of `dir` that is a file of its own.
fn with_closed(dir: &Path, archived: String) -> String {
    use l7r_records::features::task_view;
    task_view::with_sections(archived, &task_view::of_dir(dir), false)
}

impl Plans<'_> {
    // (the file, the task's own section), or None where neither file holds a heading of the task's own. `task_sections` gives a task
    // with no heading of its own the first heading that mentions it, which is another task's section, so that is no section here.
    fn find(&mut self, task: &str) -> Option<(&'static str, String)> {
        for (i, (name, slot)) in FILES.iter().zip(self.parsed.iter_mut()).enumerate() {
            let fresh;
            let split = self.dir.join(l7r_records::features::archive::DIR).is_dir();
            let sections = if i == 0 || !split {
                slot.get_or_insert_with(|| task_sections(&text_for(self.dir, name, task)))
            } else {
                fresh = task_sections(&text_for(self.dir, name, task));
                &fresh
            };
            let text = sections.get(task).map_or("", String::as_str);
            let title = text
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim();
            if leading_tasks(title).contains(&task) {
                return Some((name, text.to_owned()));
            }
        }
        None
    }
}

// Whether `id` is a plan decision's (`D21`, `D3a`), not a task's.
fn is_decision(id: &str) -> bool {
    let digits = id.strip_prefix('D').unwrap_or("");
    let number = digits.trim_end_matches(|c: char| c.is_ascii_lowercase());
    !number.is_empty()
        && number.len() + 1 >= digits.len()
        && number.chars().all(|c| c.is_ascii_digit())
}

// Decision `id`'s section of `text`: a heading `### D21 - ...` to the next heading of its level or above; an older plan's bold line
// `**D21 - ...`, or a bullet at the line's start `- **D21 <title>.** ...` (`- **D21** ...`, `- **D21, ...`; 477 T59: 49 plans write
// their decisions so, 479's 27 of them), to the next heading or bold or bullet decision; None where `text` defines no such decision.
// Also `process-format-bundle`'s reader of a spec's decision (`243 D1` is 243 spec.md's, 490 T41).
#[must_use]
pub fn decision_in(text: &str, id: &str) -> Option<String> {
    let opens = |rest: &str| rest.strip_prefix(id).is_some_and(|r| r.starts_with(" -"));
    let bullet = |line: &str| {
        line.strip_prefix("- **")
            .and_then(|r| r.strip_prefix(id))
            .is_some_and(|r| r.starts_with(|c: char| !c.is_alphanumeric()))
    };
    let any_decision = |line: &str| {
        line.strip_prefix("- ")
            .unwrap_or(line)
            .strip_prefix("**D")
            .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))
    };
    let mut out = String::new();
    let mut level = None;
    for line in text.split_inclusive('\n') {
        let hashes = line.len() - line.trim_start_matches('#').len();
        let heading = hashes > 0 && line[hashes..].starts_with(' ');
        match level {
            None if heading && opens(&line[hashes + 1..]) => level = Some(hashes),
            None if line.strip_prefix("**").is_some_and(opens) || bullet(line) => level = Some(0),
            None => continue,
            Some(0) if heading || any_decision(line) => break,
            Some(n) if heading && hashes <= n => break,
            Some(_) => {}
        }
        out += line;
    }
    (!out.is_empty()).then_some(out)
}

// Whether `w` is an id a task's or a decision's section is looked up by: `T<n>...`, a bare number, or a decision's.
fn is_id(w: &str) -> bool {
    let task = w.strip_prefix('T').unwrap_or(w);
    task.starts_with(|c: char| c.is_ascii_digit()) || is_decision(w)
}

// The sections of `text` whose heading opens with `query`, case aside, the next character no letter or digit (`Step 2` is never
// `Step 20`): each its heading to the next heading of its level or above.
fn headings_in(text: &str, query: &str) -> Vec<String> {
    let opens = |title: &str| {
        title.len() >= query.len()
            && title.is_char_boundary(query.len())
            && title[..query.len()].eq_ignore_ascii_case(query)
            && !title[query.len()..].starts_with(|c: char| c.is_alphanumeric())
    };
    let mut found: Vec<String> = Vec::new();
    let mut level = None;
    for line in text.split_inclusive('\n') {
        let hashes = line.len() - line.trim_start_matches('#').len();
        let heading = hashes > 0 && line[hashes..].starts_with(' ');
        if heading && level.is_some_and(|n| hashes <= n) {
            level = None;
        }
        if level.is_none() && heading && opens(line[hashes + 1..].trim()) {
            level = Some(hashes);
            found.push(String::new());
        }
        if let (Some(_), Some(out)) = (level, found.last_mut()) {
            *out += line;
        }
    }
    found
}

// (the file, the sections of each heading opening with `query`) from plan.md, else plan-done.md, read whole as a decision's is.
fn heading(dir: &Path, query: &str) -> Option<(&'static str, String)> {
    FILES.into_iter().find_map(|name| {
        let text = if name == "plan.md" {
            l7r_records::features::archive::plan_parts::full(dir)
        } else {
            archived(dir, name)
        };
        let found = headings_in(&text, query);
        (!found.is_empty()).then(|| (name, found.concat()))
    })
}

// (the file, decision `id`'s section) from plan.md, else plan-done.md, of the feature directory `dir` (also `process-format-bundle`'s
// source of a history entry's `<feature> D<n>`, 490 T41). A split archive's index names tasks alone - a decision rides in
// the part of the task before it - so the archive is read whole, only for a decision plan.md does not hold.
#[must_use]
pub fn decision(dir: &Path, id: &str) -> Option<(&'static str, String)> {
    FILES.into_iter().find_map(|name| {
        let text = if name == "plan.md" {
            l7r_records::features::archive::plan_parts::full(dir)
        } else {
            archived(dir, name)
        };
        decision_in(&text, id).map(|s| (name, s))
    })
}

// A task's id or a decision's (`T5`, `D21`, `D3a`): `--cited` follows both (477 T59: a task's section names the decisions it builds).
static CITED_ID: LazyLock<Regex> = LazyLock::new(|| re(r"\b([TD]\d+[a-z]?)\b"));

// The task and decision ids `text` names, in order, once each, but `skip` and an id another feature's number qualifies (`449 T92` in 451's plan is
// 449's task, not 451's T92), across a line break too, and across a list of its ids ("449 T92, T93 and T94": all three 449's; the
// plan review's round 1 on T501) - a list's ids parted only by commas, dashes, spaces, line breaks, "and" or "or".
pub(super) fn cited(text: &str, feature: &str, skip: &[String]) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    let (mut end, mut number) = (None, "");
    for m in CITED_ID.find_iter(text).map_while(Result::ok) {
        let listed = end.is_some_and(|e| {
            text[e..m.start()]
                .split([' ', '\n', ',', '-'])
                .all(|w| matches!(w, "" | "and" | "or"))
        });
        if !listed {
            // a hard-wrapped plan puts "449" at a line's end and "T92" on the next, after its indent
            let before = text[..m.start()].trim_end_matches([' ', '\n']);
            number = &before[before.trim_end_matches(|c: char| c.is_ascii_digit()).len()..];
        }
        end = Some(m.end());
        let id = m.as_str().to_owned();
        if (number.is_empty() || number == feature) && !skip.contains(&id) && !named.contains(&id) {
            named.push(id);
        }
    }
    named
}

// `section <feature> <task[,task]> [--cited]`: the feature's plan must exist; any fourth word but `--cited` is refused with the usage.
pub(super) fn cli(words: &[String], root: &Path) -> crate::Reply {
    let Some(dir) = super::resolve(&words[1], root).filter(|d| d.join("plan.md").is_file()) else {
        return super::fail(
            format!("section: no single feature {} with a plan.md\n", words[1]),
            2,
        );
    };
    match words.get(3).map(String::as_str) {
        None => super::said(show(&dir, &words[2], false)),
        Some("--cited") => super::said(show(&dir, &words[2], true)),
        Some(_) => super::fail(super::USAGE, 2),
    }
}

// The ids `words` names, a bare number read as a task's id, a decision's id as itself.
fn ids(words: &str) -> Vec<String> {
    words
        .split([',', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            if w.starts_with('T') || is_decision(w) {
                w.to_owned()
            } else {
                format!("T{w}")
            }
        })
        .collect()
}

// 477 T26: the findings `make task-add FOLD_INTO=` wrote under `task`'s box in `open` (its tasks.md), the task's work too.
fn folded_notes(out: &mut String, open: &str, task: &str) {
    for note in super::folded::notes(open, task) {
        _ = writeln!(
            out,
            "{task}: folded in under its box, build it with the task: {note}"
        );
    }
}

// The section whose heading opens with `query` (`HEADING=`), added to `out` and its citations to `found`, or the line saying none.
fn by_heading_section<'q>(
    dir: &Path,
    query: &'q str,
    feature: &str,
    out: &mut String,
    printed: &mut Vec<String>,
    found: &mut Vec<(&'q str, Vec<String>)>,
) {
    match heading(dir, query) {
        Some((file, text)) => {
            *out += &section(&format!("{query} ({file})"), &text, printed);
            found.push((query, cited(&text, feature, &[])));
        }
        None => {
            _ = writeln!(
                out,
                "{query}: no heading that opens so in plan.md or plan-done.md"
            );
        }
    }
}

// The output for `words` (`<task[,task]>`, a bare number read as its id, a decision's id as itself) of the feature at `dir`.
pub(super) fn show(dir: &Path, words: &str, cite: bool) -> String {
    let feature = dir.file_name().unwrap_or_default().to_string_lossy();
    let feature = feature.split('-').next().unwrap_or("");
    let query = words.trim();
    let by_heading = query.split([',', ' ']).any(|w| !w.is_empty() && !is_id(w));
    let tasks: Vec<String> = if by_heading { Vec::new() } else { ids(words) };
    let mut plans = Plans {
        dir,
        parsed: [None, None],
    };
    let mut printed: Vec<String> = Vec::new();
    let mut out = String::new();
    // read whole, a rolled-over tasks.md's parts too (477 T330)
    let open = super::once::tasks(dir);
    let mut found: Vec<(&str, Vec<String>)> = Vec::new();
    if by_heading {
        by_heading_section(dir, query, feature, &mut out, &mut printed, &mut found);
    }
    for task in &tasks {
        if is_decision(task) {
            match decision(dir, task) {
                Some((file, text)) => {
                    out += &section(&format!("{task} ({file})"), &text, &mut printed);
                    found.push((task, cited(&text, feature, &tasks)));
                }
                None => {
                    _ = writeln!(
                        out,
                        "{task}: no decision of that id in plan.md or plan-done.md"
                    );
                }
            }
            continue;
        }
        match plans.find(task) {
            Some((file, text)) if only_stub(task, &text) => {
                _ = writeln!(
                    out,
                    "{task}: no plan section for {task} ({file} holds only its unfilled stub; the task line is the brief)"
                );
                // the filer's checklist answers among its blocks (489 T89)
                out += &stub_lines(dir, task);
            }
            Some((file, text)) => {
                out += &section(&format!("{task} ({file})"), &text, &mut printed);
                found.push((task, cited(&text, feature, &tasks)));
            }
            None => {
                _ = writeln!(
                    out,
                    "{task}: no section of its own in plan.md or plan-done.md"
                );
            }
        }
        folded_notes(&mut out, &open, task);
    }
    if cite {
        let mut missing: Vec<String> = Vec::new();
        let mut ids: Vec<(&str, &String)> = Vec::new();
        for (task, named) in &found {
            ids.extend(
                named
                    .iter()
                    .filter(|id| !ids.iter().any(|(_, seen)| seen == id))
                    .map(|id| (*task, id))
                    .collect::<Vec<_>>(),
            );
        }
        for (by, id) in ids {
            let found = if is_decision(id) {
                decision(dir, id)
            } else {
                plans.find(id)
            };
            match found {
                Some((file, text)) => {
                    out += &section(
                        &format!("{id} ({file}, cited by {by})"),
                        &text,
                        &mut printed,
                    );
                }
                None => missing.push(id.clone()),
            }
        }
        if !missing.is_empty() {
            _ = writeln!(
                out,
                "cited with no section of its own: {}",
                missing.join(", ")
            );
        }
    }
    out
}

// `task`'s unfilled stub as it stands in plan.md or a rolled-over part, each run of its blocks under the Read that lets the Edit tool
// fill it, its lines numbered as Read numbers them (497 T80). WHY: over 2026-12-19 01:35Z-13:35Z this command answered 126 times, in
// 58 of 60 tasks, only that a stub stood there, and the builder then looked for it in the plan, which the builder's guard refuses.
fn stub_lines(dir: &Path, task: &str) -> String {
    let feature = dir.file_name().unwrap_or_default().to_string_lossy();
    let mut out = String::new();
    for file in l7r_records::features::archive::plan_parts::files(dir) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let name = file.strip_prefix(dir).unwrap_or(&file).display();
        // the bytes of each run of the task's blocks
        let mut runs: Vec<std::ops::Range<usize>> = Vec::new();
        for (key, block, at) in blocks(&text) {
            if key == "preamble" || !super::template::stub_block(task, &block) {
                continue;
            }
            match runs.last_mut().filter(|run| run.end == at) {
                Some(run) => run.end = at + block.len(),
                None => runs.push(at..at + block.len()),
            }
        }
        for run in runs {
            let first = text[..run.start].matches('\n').count() + 1;
            let lines: Vec<&str> = text[run].trim_end().lines().collect();
            _ = writeln!(
                out,
                "==> its stub, specs/{feature}/{name}:{first} (to fill it: Read that file with offset={first} limit={}, then Edit)",
                lines.len()
            );
            for (n, line) in lines.iter().enumerate() {
                _ = writeln!(out, "{}\t{line}", first + n);
            }
        }
    }
    out
}

// Whether `task`'s section `text` is its unfilled stub alone - every block one of `make task-add`'s template blocks byte for byte
// ([`super::template::stub_block`], the one stub test) - so it has no plan section to print (470 T83: the stub's placeholders were
// printed as if they were the section, 2026-12-03). A section with any block filled in is printed whole.
fn only_stub(task: &str, text: &str) -> bool {
    let mut any = false;
    for (key, block, _) in blocks(text) {
        if key == "preamble" && block.trim().is_empty() {
            continue;
        }
        if !super::template::stub_block(task, &block) {
            return false;
        }
        any = true;
    }
    any
}

// `text`'s blocks under the line `==> <label>`, but a block already printed for another task (a bundle's shared heading), the archive's
// marker lines dropped; a section all of whose blocks are printed is said so in its label's line.
fn section(label: &str, text: &str, printed: &mut Vec<String>) -> String {
    let mut body = String::new();
    for (_, block, _) in blocks(text) {
        if !block.is_empty() && !printed.contains(&block) {
            body += &strip_archive(&block);
            printed.push(block);
        }
    }
    if body.is_empty() {
        format!("==> {label}: its sections are printed above\n")
    } else {
        format!("==> {label}\n{body}")
    }
}
