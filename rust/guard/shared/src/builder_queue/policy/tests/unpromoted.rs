//! 468 T186, red first: on 2026-12-05 12:40Z `make builder-next` offered 468 T184 and 463 T163, filed onto `staging` by `make
//! file-staged` and not yet on `develop`, and their trees were handed out at `develop`'s tip lacking their lines; at 13:2xZ it
//! offered 463 T164, written by 463 T033's hand-in 0adcdaa3ff on `staging`, the same way. At `start-base` `develop` a task whose line
//! `develop` lacks is passed over, its wait named (on `staging`, filed or by a hand-in), unless its tree starts at `staging`'s tip
//! (468 T49: `[blocking]`, or naming what only `staging` holds), which holds its line.

use super::*;

fn git(clone: &Path, args: &[&str]) -> String {
    let o = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(clone)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

const TASKS: &str = "specs/461-landing-lane/tasks.md";

/// The clone's specs committed and `develop` there, then `lines` appended to 461's tasks.md in a commit of `subject`, `staging`
/// moved onto it; the tiers at `hand-in-base` `staged` and `start-base` `start`.
fn tiers(clone: &Path, start: &str, filings: &[(&str, &str)]) {
    git(clone, &["add", "-A"]);
    git(clone, &["commit", "-q", "-m", "the record"]);
    git(clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    for (subject, line) in filings {
        let had = std::fs::read_to_string(clone.join(TASKS)).unwrap();
        put(&clone.join(TASKS), &format!("{had}{line}\n"));
        git(clone, &["commit", "-q", "-am", subject]);
    }
    git(clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(
        &clone.join("dev/switches.json"),
        &format!("{{\"hand-in-base\": {{\"state\": \"staged\"}}, \"start-base\": {{\"state\": \"{start}\"}}}}\n"),
    );
}

fn why_of(r: &Ranking, name: &str) -> Option<String> {
    r.passed
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.why.clone())
}

#[test]
fn the_2026_12_05_case_a_task_whose_line_develop_lacks_is_passed_over_with_its_wait_named() {
    let (_dir, clone) = world("unpromoted", &format!("461 all{WORDS}\n"));
    answered(&clone);
    tiers(
        &clone,
        "develop",
        &[
            (
                "file-staged: the clone's 1234 filed",
                "- [ ] T90 [bugfix] filed onto staging",
            ),
            (
                "463 T033: step 10's tasks written",
                "- [ ] T91 written by a hand-in",
            ),
            (
                "file-staged: a blocking filing",
                "- [ ] T92 [blocking] staging is red",
            ),
        ],
    );
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    // develop holds T81 and T82: offered as before; T92 starts at staging's tip, which holds its line
    for on in ["461 T81", "461 T82", "461 T92"] {
        assert!(offered.contains(&on.to_owned()), "{on}: {offered:?}");
    }
    for gone in ["461 T90", "461 T91"] {
        assert!(!offered.contains(&gone.to_owned()), "{gone}: {offered:?}");
    }
    let filed = git(&clone, &["rev-parse", "--short=10", "HEAD~2"]);
    let handed = git(&clone, &["rev-parse", "--short=10", "HEAD~1"]);
    assert_eq!(
        why_of(&r, "461 T90").as_deref(),
        Some(format!("its line is on staging, not yet on develop, where its tree would start - filed by {filed} (file-staged: the clone's 1234 filed); it waits for the correctness tier to promote staging (468 T186)").as_str())
    );
    assert_eq!(
        why_of(&r, "461 T91").as_deref(),
        Some(format!("its line is on staging, not yet on develop, where its tree would start - written by 463 T033's hand-in {handed}; it waits for the correctness tier to promote staging (468 T186)").as_str())
    );
    // promoted: offered
    git(
        &clone,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    let offered = names(&ranked(&clone, "").work);
    assert!(offered.contains(&"461 T90".to_owned()), "{offered:?}");
}

#[test]
fn at_start_base_origin_or_with_no_develop_nothing_is_passed_over_for_its_line() {
    let (_dir, clone) = world("unpromoted-origin", &format!("461 all{WORDS}\n"));
    answered(&clone);
    tiers(
        &clone,
        "origin",
        &[(
            "file-staged: a filing",
            "- [ ] T90 [bugfix] filed onto staging",
        )],
    );
    assert!(names(&ranked(&clone, "").work).contains(&"461 T90".to_owned()));
    // start-base develop with no develop branch: the handout refuses on its own, the ranking holds nothing back for it
    put(
        &clone.join("dev/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}}\n",
    );
    git(&clone, &["update-ref", "-d", "refs/heads/develop"]);
    assert!(names(&ranked(&clone, "").work).contains(&"461 T90".to_owned()));
}

/// A lane repair is never held for its line: at `start-base` `develop` with a task line `develop` lacks beside it, the world's repair
/// r1 is still offered, its entry the lane's own.
#[test]
fn at_start_base_develop_a_lane_repair_is_never_passed_over_for_its_line() {
    let (_dir, clone) = world("unpromoted-repair", &format!("461 all{WORDS}\n"));
    tiers(
        &clone,
        "develop",
        &[(
            "file-staged: a filing",
            "- [ ] T90 [bugfix] filed onto staging",
        )],
    );
    let r = ranked(&clone, "");
    assert!(r
        .work
        .iter()
        .any(|w| w.work.source == Source::Repair("r1".to_owned())));
    assert!(why_of(&r, "461 T90").is_some());
}

/// A task on neither branch waits first for its filing or hand-in to reach `staging`.
#[test]
fn the_wait_of_a_line_on_neither_branch_names_its_filing_first() {
    let (_dir, clone) = world("unpromoted-neither", "");
    answered(&clone);
    tiers(&clone, "develop", &[]);
    assert_eq!(
        crate::builder_queue::policy::unpromoted::wait(&clone, "461", "T99"),
        "its line is not yet on develop, where its tree would start, nor on staging - it waits for its filing or hand-in to reach staging, then for the correctness tier to promote staging (468 T186)"
    );
}
