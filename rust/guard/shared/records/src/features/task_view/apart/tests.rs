use super::super::super::task_file::read;
use super::*;

fn file(id: &str, open: bool) -> Listed {
    let text = format!("---\nid: F9.{id}\ntitle: t\ntype: Lane\n---\n");
    Listed {
        path: format!("specs/open/features/9-x/tasks/F9.{id}.md"),
        open,
        task: read(&format!("F9.{id}.md"), &text),
    }
}

const PLAN: &str = "# P\n\n### T1 (open)\n\na\n\n#### T1 deeper\n\nb\n\n## Notes on T1\n\nc\n\n### T02 repair r3 (closed)\n\nd\n\n### T02, T03 Approach\n\ne\n\n### T4 (no file)\n\nf\n";

// Catches an open task's section read from the plan's own text; or lost with it a finished task's, one of a task with no file, or a
// heading that only mentions the task; and a place in what is left named at another line of the plan.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn an_open_task_s_section_is_left_out_of_the_plan_s_own_text() {
    let files = [file("T01", true), file("T02", false), file("T03", true)];
    let left =
        "# P\n\n## Notes on T1\n\nc\n\n### T02 repair r3 (closed)\n\nd\n\n### T4 (no file)\n\nf\n";
    assert_eq!(apart(PLAN, &files), left);
    assert_eq!(apart_from(PLAN, &["T1", "T3"]), left);
    let named = sections_of(PLAN, &files);
    let named: Vec<&str> = named.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(named, ["T1", "T03"]);
    for words in ["# P", "c\n", "## Notes", "d\n", "### T4", "f\n"] {
        let at = place_apart(PLAN, &files, left.find(words).unwrap());
        assert!(PLAN[at..].starts_with(words), "{words}");
    }
    assert_eq!(apart(PLAN, &files[1..2]), PLAN);
}
