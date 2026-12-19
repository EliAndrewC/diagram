// What each kind of red answers of itself (494 T35: asked by the lane crates above this one, so pinned here).

use super::*;

// What each kind of red answers of its step, its lint's crates and its md-size file.
#[test]
fn a_red_line_answers_its_step_its_lint_s_crates_and_its_md_size_file() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let events = [
        phase("test", 101, a, b, "/lane", &["rust/guard"]),
        phase("lint", 1, a, b, "/lane", &["rust/gate"]),
    ];
    let found = reds(&events, SPAN, &at("/lane"), "");
    let of = |step: &str| found.iter().find(|r| r.of_step(step)).unwrap();
    assert_eq!(of("lint").lint_crates(), ["rust/gate"]);
    assert!(of("test").lint_crates().is_empty());
    assert_eq!(of("test").md_size_file(), None);
    let mut big = vec![Red {
        unit: "a.md md-size".into(),
        kind: Kind::MdSize {
            file: "a.md".into(),
            line: "a.md is 9".into(),
        },
    }];
    assert_eq!(big[0].md_size_file(), Some("a.md"));
    assert!(!big[0].of_step("md-size"));
    // no first-pass row: never the batch's own review row
    assert!(!drop_own_review_row(&mut big, "lane-36"));
    assert_eq!(big.len(), 1);
}
