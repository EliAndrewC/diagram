// `make task-add FIGURE=`: the figure a speed-up is to lower, held to the settings and written into its file.

use l7r_gate_core::ci::fixtures::put;

use super::super::figure::asked;
use super::super::speed_up::CLOSE_OUT;
use super::own_file::{changed, file, put_lists, refused, world, KIND};
use crate::tests::env_of;

const LIMITS: &str = "docs/settings/pace.json";
const ROWS: &str = "[{\"name\": \"turns\"}, {\"name\": \"wait-s\"}]";
const FORM: &str = "FIGURE= is one of turns, wait-s, or none:\"<why no figure counts it>\" (docs/settings/pace.json)";

// Would catch a speed-up filed that names no figure or one the settings lack, and one whose figure is not written into its file.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_speed_up_names_its_figure_and_it_stands_in_its_header() {
    let (_dir, root) = world("task-figure");
    put_lists(&root);
    put(&root, LIMITS, ROWS);
    let before = changed(&root);
    let types = ("TASK_TYPE", "Hook, Speed-up");
    let of = |figure| {
        [
            KIND,
            types,
            ("TASK_SORT", "changed"),
            ("TASK_FIGURE", figure),
        ]
    };
    refused(
        &root,
        &[],
        "t",
        &of(""),
        "a speed-up names the figure it is to lower",
    );
    refused(
        &root,
        &[],
        "t",
        &of(""),
        "FIGURE='<a name in docs/settings/pace.json",
    );
    let odd = format!("`speed` is no figure of the look: {FORM}");
    refused(&root, &[], "t", &of("speed"), &odd);
    // a filer asked whether it is a speed-up at all is told of the figure with it
    let unsaid = [KIND, ("TASK_TYPE", "Hook")];
    refused(
        &root,
        &[],
        "it takes 40 seconds",
        &unsaid,
        "FIGURE='<a name in",
    );
    assert_eq!(changed(&root), before);
    for figure in ["turns", "none: a page's own load"] {
        let (said, wrote) = file(&root, &[], "t", &of(figure));
        assert_eq!(said.code, 0, "{}", said.stderr);
        let text = wrote.moved[0].after.clone().unwrap();
        assert!(text.contains(&format!("\nfigure: {figure}\n")), "{text}");
    }
}

// Would catch the header of a SECTION= file held to less than `FIGURE=` is, its field written twice or called misspelled.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_draft_s_own_figure_is_held_to_the_same() {
    let (_dir, root) = world("task-figure-draft");
    put_lists(&root);
    put(&root, LIMITS, ROWS);
    put(&root, "bad.md", "---\nfigure: speed\n---\ntext\n");
    put(&root, "good.md", "---\nfigure: turns\n---\ntext\n");
    let types = ("TASK_TYPE", "Hook, Speed-up");
    refused(
        &root,
        &["--section", "bad.md"],
        "t",
        &[KIND, types, ("TASK_SORT", "changed")],
        "`speed` is no figure",
    );
    let good = ["--section", "good.md"];
    let both = [
        KIND,
        types,
        ("TASK_SORT", "changed"),
        ("TASK_FIGURE", "turns"),
    ];
    refused(&root, &good, "t", &both, "has its own `figure`: give one");
    let (said, wrote) = file(&root, &good, "t", &[KIND, types, ("TASK_SORT", "changed")]);
    assert!(
        said.code == 0 && !said.stderr.contains("misspelled"),
        "{}",
        said.stderr
    );
    let text = wrote.moved[0].after.clone().unwrap();
    assert_eq!(text.matches("figure: turns").count(), 1, "{text}");
}

// Would catch work that is no speed-up asked for a figure, a program's filing refused for one, and a tree without the settings asked for a name of none.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn only_a_filer_s_speed_up_is_asked() {
    let dir = l7r_os::tempdir::TempDir::new("task-figure-who");
    let speed = "Lane, speed-up";
    let said = |types: &str, env: &[(&str, &str)], need: bool| {
        asked(&dir, types, None, (&env_of(env), need))
    };
    assert_eq!(said(speed, &[], true), Ok(String::new()));
    put(&dir, LIMITS, ROWS);
    assert!(said(speed, &[], true).is_err());
    assert_eq!(said("Lane", &[], true), Ok(String::new()));
    assert_eq!(said(speed, &[], false), Ok(String::new()));
    let own = [("TASK_SPEEDUP", CLOSE_OUT)];
    assert_eq!(said(speed, &own, true), Ok(String::new()));
    // any task may name one
    let turns = [("TASK_FIGURE", "turns")];
    assert_eq!(said("Lane", &turns, true), Ok("turns".to_owned()));
    for odd in ["none", "none: no", "none: [a tag] of a line"] {
        assert!(said(speed, &[("TASK_FIGURE", odd)], true).is_err(), "{odd}");
    }
    // the watchdog's own filing of a slow hook is a speed-up, and answers
    let hook = l7r_lane_facts::watch_filing::Filing {
        hook: "a-hooks/part".to_owned(),
        ..Default::default()
    };
    let answers = hook.answers();
    let env: Vec<(&str, &str)> = answers.iter().map(|(k, v)| (*k, v.as_str())).collect();
    assert!(said("Hook, Speed-up", &env, true)
        .unwrap()
        .starts_with("none: "));
    put(&dir, LIMITS, "[");
    assert!(said(speed, &[], true).unwrap_err().starts_with(LIMITS));
}
