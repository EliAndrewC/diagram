// What the project's program says of the boxes under a task, and what stands where it has none.

use std::path::Path;

use serde_json::json;

use super::{boxes, Boxes};
use crate::tests::{held_repo, listed, root_of};

const TASKS: &str = "- [ ] T01 one\n      research: physical\n      - [ ] a  - [ ] b\r\n      - [ ] c\n- [ ] T02 two\n      - [x] d\n";

// The project of `root` lists a program that holds a task back while its one box, a research pass, is open.
pub(crate) fn holding(root: &Path, task: &str) {
    let answer = json!({
        "open": format!("{task} is a `research: physical` task with a research box unticked"),
        "held": "",
        "lines": ["      - [x] research pass"],
        "answered": false,
    });
    listed(root, "boxes", &format!("echo '{answer}'"));
}

// Asserts RESEARCH_WAITS_ON_SWITCH.boxes_answered.
// Catches an answer of the project's not followed, one that is not of the lines it was told, or a program started for a task with no box
// open.
#[test]
fn a_task_s_boxes_are_as_its_project_answers_them() {
    let dir = held_repo("project-boxes");
    let root = root_of(&dir);
    let of = |task: &str| boxes(&root, TASKS, task);
    // no program: each is ticked, and none refused
    let own = of("T01").unwrap();
    assert_eq!((own.refusal(false), own.refusal(true)), ("", ""));
    let ticked = own.ticked("      - [ ] a  - [ ] b\r\n");
    assert_eq!(ticked, "      - [x] a  - [x] b\r\n");
    assert_eq!(own.ticked("      verify: x\n"), "      verify: x\n");
    let answer =
        "{\"open\": \"why\", \"held\": \"even so\", \"lines\": [\"A\", \"C\"], \"answered\": true}";
    listed(
        &root,
        "boxes",
        &format!("cat > asked/told; echo '{answer}'"),
    );
    let own = of("T01").unwrap();
    assert_eq!((own.refusal(false), own.refusal(true)), ("why", "even so"));
    assert_eq!(own.ticked("      - [ ] c\n"), "C\n");
    assert!(own.answered);
    let told = std::fs::read_to_string(root.join("asked/told")).unwrap();
    let held_2 = told.starts_with("{\"task\":\"T01\",\"text\":\"- [ ] T01 one\\n");
    assert!(held_2, "{told}");
    for (script, why) in [
        (answer.replace(", \"C\"", ""), "answered {"),
        ("none".to_owned(), "gave no answer that reads"),
    ] {
        listed(&root, "boxes", &format!("echo '{script}'"));
        let no = of("T01").unwrap_err();
        assert!(no.contains(why), "{no}");
    }
    assert_eq!(of("T02"), Ok(Boxes::default()));
}
