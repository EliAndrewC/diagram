//! THE PLAN SECTIONS `make task-add` WROTE, FILED WITH ITS BOX (462 T628): since 462 T626 step 2 committed a feature's tasks.md but
//! left its plan.md, so the section task-add writes beside each box stayed uncommitted and every filing needed a second
//! `make file-staged FILES=` (2026-12-01: 358 T15's and 462 T627's sections). A changed `specs/<feature>/plan.md` is the
//! coordinator's where its only change from HEAD is the sections headed by the ids the clone's tasks.md of that feature adds - each
//! heading `#`s and the id first (`### T628 (...)`, `### T628 Approach ...`, a `SECTION=` file's own), to the next heading no deeper
//! than it - so a plan.md that also holds any other change, or a section under an id HEAD's tasks.md already had, is left and named.

use std::path::Path;

use super::super::unfinished::git;

/// The ids of a tasks.md's boxes (`- [ ] T628 ...`, `- [x] T05 ...`), as task-add numbers them.
fn ids(tasks: &str) -> Vec<String> {
    tasks
        .lines()
        .filter_map(|l| {
            let rest = l.trim_start().strip_prefix("- [")?;
            let rest = rest.get(3..).filter(|_| rest.get(1..3) == Some("] "))?;
            let id: String = rest
                .split(|c: char| !c.is_ascii_alphanumeric())
                .next()?
                .to_owned();
            (id.len() > 1
                && id.starts_with('T')
                && id[1..].starts_with(|c: char| c.is_ascii_digit()))
            .then_some(id)
        })
        .collect()
}

/// A heading line's level, none for a line that is no heading.
fn level(line: &str) -> Option<usize> {
    let n = line.bytes().take_while(|b| *b == b'#').count();
    (n > 0 && line[n..].starts_with(' ')).then_some(n)
}

/// Whether a heading's title opens with `id` itself (`T10` and not `T100` or `T10a`).
fn headed_by(line: &str, n: usize, id: &str) -> bool {
    line[n + 1..]
        .strip_prefix(id)
        .is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric()))
}

/// `plan` with every section headed by one of `ids` taken out: its heading to the next heading no deeper than it.
fn without(plan: &str, ids: &[String]) -> String {
    let mut out = String::with_capacity(plan.len());
    let mut cut: Option<usize> = None;
    for line in plan.split_inclusive('\n') {
        if let Some(n) = level(line) {
            if cut.is_some_and(|c| n <= c) {
                cut = None;
            }
            if cut.is_none() && n >= 2 && ids.iter().any(|id| headed_by(line, n, id)) {
                cut = Some(n);
            }
        }
        if cut.is_none() {
            out.push_str(line);
        }
    }
    out
}

/// Whether the clone's changed `path` is a feature's plan.md whose only change from HEAD is the sections of the boxes its tasks.md
/// adds - what `make task-add` wrote beside them.
pub(super) fn task_add_s(tree: &Path, path: &str) -> Result<bool, String> {
    let Some(dir) = path.strip_suffix("/plan.md") else {
        return Ok(false);
    };
    let mut parts = dir.split('/');
    let (Some("specs"), Some(feature), None) = (parts.next(), parts.next(), parts.next()) else {
        return Ok(false);
    };
    if feature.is_empty() {
        return Ok(false);
    }
    let at_head = |rel: &str| -> Result<Option<String>, String> {
        let (rc, out) = git(tree, &["show", &format!("HEAD:{rel}")])?;
        Ok((rc == 0).then_some(out))
    };
    let tasks = format!("{dir}/tasks.md");
    // the plan read whole on both sides, its rolled-over parts too, so a roll-over task-add made first is no change (477 T328)
    let (Some(plan_was), Some(tasks_was)) =
        (super::rolled::at_head(tree, feature), at_head(&tasks)?)
    else {
        return Ok(false);
    };
    let read =
        |rel: &str| std::fs::read_to_string(tree.join(rel)).map_err(|e| format!("{rel}: {e}"));
    let had = ids(&tasks_was);
    let added: Vec<String> = ids(&read(&tasks)?)
        .into_iter()
        .filter(|id| !had.contains(id))
        .collect();
    if added.is_empty() {
        return Ok(false);
    }
    read(path)?;
    let now = l7r_shared::speckit::archive::plan_parts::full(&tree.join(dir));
    Ok(without(&now, &added).trim_end() == plan_was.trim_end())
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::{git, put};
    use l7r_shared::tempdir::TempDir;

    use super::{ids, task_add_s, without};

    #[test]
    fn a_box_s_id_and_a_section_to_the_next_heading_no_deeper() {
        let tasks = "# T1 not a box\n- [ ] T10 a\n  - [x] T2b nested\n- [ ] GM review\n- [X] T3 upper\n- [ ] Tx no\n";
        assert_eq!(ids(tasks), ["T10", "T2b", "T3"]);
        let plan = "# P\n\n### T10 (a)\n\nx\n\n#### sub\n\ny\n\n### T100 (b)\n\nz\n## T10a\n\nw\n";
        let ids = ["T10".to_owned()];
        assert_eq!(
            without(plan, &ids),
            "# P\n\n### T100 (b)\n\nz\n## T10a\n\nw\n"
        );
        assert_eq!(without("#T10 x\n##nope\n", &ids), "#T10 x\n##nope\n");
    }

    /// Each ground on which a changed plan.md is no task-add's: not a feature's own plan.md, a plan.md or tasks.md HEAD lacks, and a
    /// tasks.md HEAD has but the tree no longer does (said, not taken).
    #[test]
    fn a_plan_md_is_task_add_s_only_beside_its_feature_s_tasks_md() {
        let dir = TempDir::new("sections-grounds");
        let tree = dir.path();
        assert_eq!(task_add_s(tree, "docs/plan.md"), Ok(false));
        assert_eq!(task_add_s(tree, "specs/451-x/sub/plan.md"), Ok(false));
        assert_eq!(task_add_s(tree, "specs//plan.md"), Ok(false));
        git(tree, &["init", "-q", "-b", "main"]);
        put(tree, "specs/451-x/plan.md", "# P\n");
        git(tree, &["add", "-A"]);
        git(tree, &["commit", "-qm", "a plan, no tasks.md"]);
        assert_eq!(task_add_s(tree, "specs/451-x/plan.md"), Ok(false));
        put(tree, "specs/451-x/tasks.md", "- [ ] T1 a\n");
        git(tree, &["add", "-A"]);
        git(tree, &["commit", "-qm", "its tasks.md"]);
        std::fs::remove_file(tree.join("specs/451-x/tasks.md")).unwrap();
        let said = task_add_s(tree, "specs/451-x/plan.md").unwrap_err();
        assert!(said.starts_with("specs/451-x/tasks.md: "), "{said}");
    }
}
