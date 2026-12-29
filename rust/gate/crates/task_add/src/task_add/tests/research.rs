// `make task-add RESEARCH=`: the field and the boxes that the project's program gives a filing, and what a project with none gets.

use std::path::Path;

use super::super::research::{asked, Filed};
use super::env_of;
use crate::tests::{held_repo, listed, root_of};

// The project of `root` lists a program that knows the word `physical`, whose task is filed with a box, and `rendering`, given to one that
// says nothing and is not asked; it refuses the word `web`, and a filing asked for words that gives none.
pub(super) fn judged(root: &Path) {
    let script = r#"told=$(cat)
printf '%s' "$told" > asked/told
case "$told" in
  *'"words":"","asked":true'*) echo 'say what research: RESEARCH=sources' >&2; exit 2 ;;
  *web*) echo 'RESEARCH=web is no word of it' >&2; exit 2 ;;
  *physical*) printf '%s\n' '{"field": "physical", "boxes": "      - [ ] research pass  - [ ] source-reader confirmed\n"}' ;;
  *) echo '{"field": "rendering", "boxes": ""}' ;;
esac"#;
    listed(root, "filed", script);
}

// Asserts RESEARCH_WAITS_ON_SWITCH.asked_at_filing.
// Catches a filing by hand not asked, one that is asked nothing refused, or the project's refusal lost.
#[test]
fn a_filing_gets_what_its_project_says_of_its_research() {
    let dir = held_repo("research-asked");
    let root = root_of(&dir);
    let of = |env: &[(&str, &str)], need: bool, how: (bool, bool)| {
        asked(&root, (&env_of(env), need), how).map_err(|no| (no.code, no.stderr))
    };
    let filed = |field: &str, boxes: &str| {
        Ok(Filed {
            field: field.to_owned(),
            boxes: boxes.to_owned(),
        })
    };
    let hand = (false, false);
    // a project with no such program: the words as they are given, and none where there are none
    assert_eq!(of(&[], true, hand), filed("", ""));
    let words = [("TASK_RESEARCH", " sources, x ")];
    assert_eq!(of(&words, true, hand), filed("sources, x", ""));
    judged(&root);
    let no = "task-add: refused, nothing written - say what research: RESEARCH=sources\n";
    assert_eq!(of(&[], true, hand), Err((2, no.to_owned())));
    let boxed = filed(
        "physical",
        "      - [ ] research pass  - [ ] source-reader confirmed\n",
    );
    // the flag an older make line gives, alone and beside its word
    assert_eq!(of(&[], true, (false, true)), boxed);
    let words = [("TASK_RESEARCH", "physical")];
    assert_eq!(of(&words, true, (false, true)), boxed);
    let told = std::fs::read_to_string(root.join("asked/told")).unwrap();
    assert_eq!(told, "{\"words\":\"physical\",\"asked\":true}");
    // a tool's filing, one whose own text says it, a close-out's round and a note are asked nothing
    let plain = filed("rendering", "");
    assert_eq!(of(&[], false, hand), plain);
    assert_eq!(of(&[], true, (true, false)), plain);
    for var in ["TASK_CLOSE_OUT", "TASK_FOLD_INTO"] {
        assert_eq!(of(&[(var, "T01")], true, hand), plain);
    }
    for (script, why) in [
        ("echo '{\"field\": 1}'", "`filed` answered {"),
        ("echo broke >&2; exit 1", "failed, exit 1: broke"),
    ] {
        listed(&root, "filed", script);
        let (_, said) = of(&[], true, hand).unwrap_err();
        assert!(said.contains(why), "{said}");
    }
}
