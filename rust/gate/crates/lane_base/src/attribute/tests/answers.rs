// What each kind of red answers of itself. The lane crates above this one ask it, so it is pinned here.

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

// What each kind of red is run again over: a crate's test or build, a failing test's crate, a suite; no other red.
#[test]
fn a_red_answers_the_crates_or_the_suite_it_is_run_again_over() {
    let dir = l7r_base::tempdir::TempDir::new("attribute-rerun");
    let c = dir.join("rust/a/Cargo.toml");
    std::fs::create_dir_all(c.parent().unwrap()).unwrap();
    std::fs::write(c, "[package]\n").unwrap();
    let of = |unit: &str, kind: Kind| {
        Red {
            unit: unit.into(),
            kind,
        }
        .rerun(dir.path())
    };
    let crates = || Kind::Crates(vec!["rust/a".into()]);
    let a = Some(Rerun::Crates(vec!["rust/a".into()]));
    assert_eq!(of("rust/a test", crates()), a);
    assert_eq!(of("rust/a build", crates()), a);
    assert_eq!(of("rust/a lint", crates()), None);
    assert_eq!(of("t", Kind::Test("rust/a/src/t.rs".into())), a);
    let named = |test: &str| Kind::Named {
        file: "docs/x.md".into(),
        test: test.into(),
    };
    assert_eq!(of("n", named("rust/a/src/t.rs")), a);
    assert_eq!(of("n", named("pipe-race")), None);
    assert_eq!(
        of("hooks g.sh", Kind::Suite("g.sh".into())),
        Some(Rerun::Suite("g.sh".into()))
    );
    assert_eq!(of("s", Kind::Stamp), None);
}
