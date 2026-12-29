// A filled section takes its stub's place at the hand-in. `make task-add` writes a task's box and its unfilled plan stub
// (`plan::template::stubs`). Where the box reached `staging` before the stub, or the stub came after the tree was handed out, the
// builder wrote its own section in a tree holding no stub, and the hand-in's apply onto the base keeps both: `carry/sections.rs`
// keys a section by its whole heading line, and the stub's `### T<n> (<why: ...>)` is no heading of the builder's. The tick would
// then archive both.
//
// So, after the apply, each of the hand-in's tasks whose unfilled stub stands in its feature's plan (plan.md or a rolled-over part)
// beside another section headed by the task has the stub dropped, staged, and said. A stub that is its task's only section is kept
// (a build half hands in with its section still to come), and a section filled in is never touched: a block is a stub only where it
// is the template's, byte for byte.
//
// A stub the base has done with does not come back either ([`brought_back`]). `carry/sections.rs` drops from plan.md a stub the
// base archived and the builder left alone. But a filing in the builder's tree rolls the plan over (`plan_parts::write_room`),
// which moves the stub into a new `plan/` part: a file the base never held, applied with no conflict and no rule, whose stub the
// tick would archive beside the task's own section. So after the apply every feature whose plan the work changes loses the unfilled
// stub of each task the base holds closed and holds no open section of (`carry::stale_stubs`, the rule the pulls have), with each
// part that empties.

use std::fmt::Write as _;
use std::path::Path;

use karo_records::features::archive::plan_parts;

use super::super::super::carry::{feature_dir, held_at, plan_file, stale_stubs};
use super::super::super::unfinished::{git, lines};

// `plan` without each block of `task`'s unfilled stub (a heading headed by the task and its text to the next heading, the template's
// block byte for byte, `template::stub_block`) where a block of the task that is no stub's stands in `plan` or in `rest` (the plan's
// other files); `None` where `plan` holds no stub block of it, or the stub's blocks are the task's only ones. By block, not the stub
// whole: the apply's section merge puts a task's sections together, so the builder's section lands between the stub's blocks.
fn beside(plan: &str, rest: &str, task: &str) -> Option<String> {
    let heading = karo_text::regex::build(&format!(
        r"^#{{2,6}} (?:[ST][0-9]+[a-z]?, )*{}\b",
        fancy_regex::escape(task)
    ))
    .unwrap_or_else(|e| unreachable!("{e}"));
    let headed = |line: &str| heading.is_match(line).unwrap_or(false);
    let stub = |block: &str| karo_gate_plan::plan::template::stub_block(task, block);
    // a filled block of the task, in `text`: its blocks headed by the task, any one no stub's
    let filled = |text: &str| blocks(text).iter().any(|b| headed(b) && !stub(b));
    let all = blocks(plan);
    let cut: Vec<bool> = all.iter().map(|b| headed(b) && stub(b)).collect();
    if !cut.contains(&true) || !(filled(plan) || filled(rest)) {
        return None;
    }
    Some(
        all.iter()
            .zip(cut)
            .filter(|(_, c)| !c)
            .map(|(b, _)| *b)
            .collect(),
    )
}

// `text` cut at each heading of level 2 to 6: a preamble, then each heading line with its text to the next heading.
fn blocks(text: &str) -> Vec<&str> {
    let mut starts = vec![0];
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let n = line.bytes().take_while(|b| *b == b'#').count();
        if at > 0 && (2..=6).contains(&n) && line[n..].starts_with(' ') {
            starts.push(at);
        }
        at += line.len();
    }
    starts.push(text.len());
    starts.windows(2).map(|w| &text[w[0]..w[1]]).collect()
}

// Each of `tasks`' stubs standing beside its filled section in feature directory `dir` of `tree`, dropped and staged; a line each.
pub fn dropped(tree: &Path, dir: &Path, tasks: &[String]) -> Result<String, String> {
    let files = plan_parts::files(dir);
    let mut texts: Vec<String> = files
        .iter()
        .map(|f| std::fs::read_to_string(f).unwrap_or_default())
        .collect();
    let mut said = String::new();
    for task in tasks {
        for i in 0..texts.len() {
            let rest: String = (0..texts.len())
                .filter(|j| *j != i)
                .map(|j| texts[j].as_str())
                .collect();
            let Some(left) = beside(&texts[i], &rest, task) else {
                continue;
            };
            let rel = files[i]
                .strip_prefix(tree)
                .unwrap_or(&files[i])
                .display()
                .to_string();
            std::fs::write(&files[i], &left).map_err(|e| format!("{rel}: {e}"))?;
            super::super::must(tree, &["add", "--", &rel])?;
            texts[i] = left;
            let _ = writeln!(
                said,
                "hand-in: {rel}: {task}'s unfilled stub dropped - its filled section takes its place (477 T542)"
            );
        }
    }
    Ok(said)
}

// The unfilled stubs of tasks the base (`tree`'s HEAD) has closed, dropped from every plan the applied work changes, staged; a line
// for each file that held one.
pub(super) fn brought_back(tree: &Path) -> Result<String, String> {
    let ask = ["diff", "--cached", "--name-only", "HEAD", "--", "specs"];
    let changed = lines(&super::super::must(tree, &ask)?);
    let mut dirs: Vec<String> = changed
        .iter()
        .filter(|p| plan_file(p))
        .map(|p| feature_dir(p))
        .collect();
    dirs.dedup();
    let mut said = String::new();
    for dir in dirs {
        let show = |rel: &str| {
            let (rc, text) = git(tree, &["show", &format!("HEAD:{dir}{rel}")]).ok()?;
            (rc == 0).then_some(text)
        };
        let (plan, tasks) = (
            plan_parts::full_at(&show, tree, "HEAD", &dir),
            held_at(tree, "HEAD", &dir),
        );
        let at = tree.join(&dir);
        for file in plan_parts::files(&at) {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let (left, ids) = stale_stubs(&text, &[(&plan, &tasks)]);
            if ids.is_empty() {
                continue;
            }
            let rel = file
                .strip_prefix(tree)
                .unwrap_or(&file)
                .display()
                .to_string();
            std::fs::write(&file, left).map_err(|e| format!("{rel}: {e}"))?;
            super::super::must(tree, &["add", "--", &rel])?;
            let _ = writeln!(
                said,
                "hand-in: {rel}: the unfilled stub of {} dropped - the base has closed it and holds no open section of it (494 T68)",
                ids.join(", ")
            );
        }
        // a part the drop emptied leaves the list, staged
        plan_parts::tidy(&at)?;
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::beside;

    #[test]
    fn a_stub_goes_only_beside_another_section_of_its_task() {
        let stub = karo_gate_plan::plan::template::stubs("T7")[1].clone();
        let plan = format!("# P\n\n{stub}\n### T70 (other)\n");
        // the task's only section: kept
        assert_eq!(beside(&plan, "", "T7"), None);
        // beside its filled section in another file, or in its own
        let cut = "# P\n\n### T70 (other)\n".to_owned();
        assert_eq!(beside(&plan, "### T7 (the fix)\n", "T7"), Some(cut.clone()));
        let own = format!("{plan}### T7 (the fix)\n");
        assert_eq!(
            beside(&own, "", "T7"),
            Some(format!("{cut}### T7 (the fix)\n"))
        );
        // no stub of it: nothing
        assert_eq!(beside(&cut, "### T7 (the fix)\n", "T7"), None);
        // the builder's section put between the stub's blocks, as the apply's section merge lays it
        let parts = super::blocks(&stub);
        let between = format!(
            "{}### T7 (the fix)\n\nx\n\n{}",
            parts[0],
            parts[1..].concat()
        );
        assert_eq!(
            beside(&between, "", "T7"),
            Some("### T7 (the fix)\n\nx\n\n".to_owned())
        );
    }

    // A plan rolled over into a part: the stub in plan.md beside its task's section in the part, dropped from plan.md and
    // staged; a plan.md that cannot be written refuses, naming it.
    #[test]
    fn a_stub_beside_its_section_in_a_part_is_dropped_and_an_unwritable_plan_said() {
        use karo_gate_core::ci::fixtures::{git, held_repo, put};
        use karo_records::features::archive::plan_parts::{END, MARK};
        use std::os::unix::fs::PermissionsExt;
        let stub = karo_gate_plan::plan::template::stubs("T7")[1].clone();
        let plan = format!("# P\n\n{MARK}\n- `plan/01-a.md`\n{END}\n\n{stub}");
        let world = |tag: &str| {
            let tree = held_repo(tag);
            put(&tree, "specs/open/features/9-x/plan.md", &plan);
            put(
                &tree,
                "specs/open/features/9-x/plan/01-a.md",
                "### T7 (the fix)\n\nx\n",
            );
            tree
        };
        let tree = world("stubs-part");
        let dir = tree.join("specs/open/features/9-x");
        let said = super::dropped(&tree, &dir, &["T7".to_owned()]).unwrap();
        assert_eq!(
            said,
            "hand-in: specs/open/features/9-x/plan.md: T7's unfilled stub dropped - its filled section takes its place (477 T542)\n"
        );
        let left = std::fs::read_to_string(dir.join("plan.md")).unwrap();
        assert_eq!(left, format!("# P\n\n{MARK}\n- `plan/01-a.md`\n{END}\n\n"));
        assert!(git(&tree, &["diff", "--cached", "--name-only"])
            .contains("specs/open/features/9-x/plan.md"));
        let tree = world("stubs-unwritable");
        let file = tree.join("specs/open/features/9-x/plan.md");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
        let out = super::dropped(
            &tree,
            &tree.join("specs/open/features/9-x"),
            &["T7".to_owned()],
        );
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        let said = out.unwrap_err();
        assert!(said.starts_with("specs/open/features/9-x/plan.md: "),);
    }

    // The base's closed task brought back as a stub in a plan that cannot be written: refused, naming it.
    #[test]
    fn a_stub_brought_back_into_an_unwritable_plan_is_said() {
        use karo_gate_core::ci::fixtures::{git, held_repo, put};
        use std::os::unix::fs::PermissionsExt;
        let tree = held_repo("stubs-back-unwritable");
        put(&tree, "specs/open/features/9-x/plan.md", "# P\n");
        karo_gate_core::ci::fixtures::tasks_done(&tree, "specs/open/features/9-x", &["T7 done"]);
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "T7 closed"]);
        let stub = karo_gate_plan::plan::template::stubs("T7")[1].clone();
        put(
            &tree,
            "specs/open/features/9-x/plan.md",
            &format!("# P\n\n{stub}"),
        );
        git(&tree, &["add", "-A"]);
        let file = tree.join("specs/open/features/9-x/plan.md");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
        let out = super::brought_back(&tree);
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        let said = out.unwrap_err();
        assert!(said.starts_with("specs/open/features/9-x/plan.md: "),);
    }
}
