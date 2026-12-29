// A red that the record places on a change since the change edited the file it names, and that `develop` holds itself
// (`red/bisect/placed.rs`): a shell check's finding, say. `develop` is asked before the charge, the change is not ejected for it, and
// `develop`'s one repair is filed. A red `develop` does not name is the change's, as before.

use super::beyond::on_develop;
use super::cures::{broken, cure, said_step};
use super::waits::{ejected, hand, world};
use super::*;

const TOOL: &str = "scripts/tool.sh";
const OTHER: &str = "scripts/other.sh";
const CHECKS: [&str; 1] = ["hooks-changed"];

// `make hooks-changed`'s output where the check `pipe-race` finds something in each of `files`, one that names nothing where there is none.
fn found(files: &[&str]) -> String {
    let lines: Vec<String> = files
        .iter()
        .map(|f| format!("pipe-race: {f}:6: x\n"))
        .collect();
    format!("{}hooks-test FAILED: pipe-race\n", lines.concat())
}

// The finding of [`TOOL`] where `red` holds of the tree.
fn tool_where(red: bool) -> Option<String> {
    red.then(|| found(&[TOOL]))
}

fn unit(file: &str) -> String {
    format!("{file} named by pipe-race")
}

// The units of each repair filed for `why`.
fn filed(w: &World, why: &str) -> Vec<Value> {
    let all = crate::repairs::read(&w.common);
    let own = all.iter().filter(|r| r["why"] == why);
    own.map(|r| r["units"].clone()).collect()
}

// The units of each `develop` repair filed.
fn repairs(w: &World) -> Vec<Value> {
    filed(w, "develop")
}

// The change edits the file `develop` holds the finding in: `develop` is run once, nothing is ejected or bisected, and one repair is filed.
// The next snapshot asks once more and joins it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_finding_develop_holds_ejects_no_change_and_owes_one_repair() {
    let w = broken("placed-own");
    let start = w.tip(DEVELOP);
    hand(&w, "T02", &[(TOOL, "1\n")], &[]);
    hand(&w, "T03", &[("a.txt", "1\n")], &[]);
    said_step(&w, &CHECKS, &|has| tool_where(has("broken.txt")));
    assert_eq!(of(&w, "attribute")[0]["how"], "record");
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(on_develop(&w, "check-1"), [2]);
    assert_eq!(prefix_runs(&w, "check-1").len(), 1, "no bisection");
    assert_eq!(repairs(&w), [serde_json::json!([unit(TOOL)])]);
    assert!(of(&w, "owed")[0]["line"]
        .as_str()
        .unwrap()
        .contains("check-1-p0.log"));
    assert_eq!(w.tip(DEVELOP), start);
    hand(&w, "T04", &[("b.txt", "1\n")], &[]);
    said_step(&w, &CHECKS, &|has| tool_where(has("broken.txt")));
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(on_develop(&w, "check-2"), [2]);
    assert_eq!(repairs(&w).len(), 1, "joined");
}

// `develop` green, red with nothing named, or red in another file's finding alone: the record's evidence stands and the change is ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_finding_develop_does_not_name_is_the_change_s_own() {
    for (tag, own) in [
        ("green", None),
        ("silent", Some("")),
        ("other", Some(OTHER)),
    ] {
        let w = broken(&format!("placed-not-{tag}"));
        let x = hand(&w, "T02", &[(TOOL, "1\n")], &[]);
        said_step(&w, &CHECKS, &|has| {
            if has(TOOL) {
                return Some(found(&[TOOL]));
            }
            own.map(|f| found(&if f.is_empty() { vec![] } else { vec![f] }))
        });
        assert_eq!(ejected(&w).first(), Some(&x), "{tag}");
        assert_eq!(
            on_develop(&w, "check-1")[0],
            if own.is_some() { 2 } else { 0 }
        );
        assert_eq!(filed(&w, "red"), [serde_json::json!([unit(TOOL)])], "{tag}");
    }
}

// Two findings placed on one change, one of them `develop`'s: the change is ejected for the other alone.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_change_is_ejected_for_its_own_finding_alone() {
    let w = broken("placed-both");
    let x = hand(&w, "T02", &[(TOOL, "1\n"), (OTHER, "1\n")], &[]);
    said_step(&w, &CHECKS, &|has| {
        let mut files = vec![TOOL];
        files.extend(has(OTHER).then_some(OTHER));
        Some(found(&files))
    });
    assert_eq!(ejected(&w), [x]);
    assert_eq!(filed(&w, "red"), [serde_json::json!([unit(OTHER)])]);
    assert_eq!(repairs(&w), [serde_json::json!([unit(TOOL)])]);
}

// One step over a snapshot of a change that edits [`TOOL`] and a `[blocking]` cure, the finding there where `red` holds of the tree: the
// world, and the change.
fn cured(tag: &str, red: &dyn Fn(&dyn Fn(&str) -> bool) -> bool) -> (World, String) {
    let w = broken(tag);
    let x = hand(&w, "T02", &[(TOOL, "1\n")], &[]);
    cure(&w, &[], &[]);
    said_step(&w, &CHECKS, &|has| tool_where(red(has)));
    (w, x)
}

// Red with the cure and without it: `develop`'s own.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_finding_the_snapshot_s_cure_does_not_mend_is_develop_s_own() {
    let (w, _) = cured("placed-cured", &|has| has("broken.txt"));
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(on_develop(&w, "check-1"), [2, 2]);
    assert_eq!(repairs(&w).len(), 1);
}

// The cure mends `develop`'s finding, and the change makes it again.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_finding_the_cure_mends_and_the_change_makes_again_is_the_change_s() {
    let (w, x) = cured("placed-mended", &|has| {
        has("broken.txt") && !has("uses.txt") || has(TOOL)
    });
    assert_eq!(on_develop(&w, "check-1"), [0]);
    assert_eq!(ejected(&w).first(), Some(&x));
}

// Red with the cure alone: the red is not `develop`'s, nor the change's before the cure, and the cure is put out for it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_finding_only_the_cure_shows_is_not_develop_s() {
    let (w, x) = cured("placed-cure-red", &|has| has("uses.txt"));
    assert_eq!(on_develop(&w, "check-1"), [2, 0]);
    let out = ejected(&w);
    assert!(!out.is_empty() && !out.contains(&x), "{out:?}");
    assert!(holds(&w, &out[0], "uses.txt"), "{out:?}");
    assert!(repairs(&w).is_empty());
}

// The cure was built on a change `develop` lacks: `develop` is run without it alone.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_cure_with_an_absent_base_is_left_out_of_the_run_of_develop() {
    let w = broken("placed-absent");
    hand(&w, "T02", &[(TOOL, "1\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    cure(&w, &[], &[&d]);
    said_step(&w, &CHECKS, &|has| tool_where(has("broken.txt")));
    let runs = prefix_runs(&w, "check-1");
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(
        (&runs[0]["k"], &runs[0]["alone"]),
        (&0.into(), &true.into())
    );
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(repairs(&w).len(), 1);
}

// The cure edits a file a change made, so it does not apply on `develop`: the run that tried it is not judged by.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_cure_that_does_not_apply_on_develop_is_not_judged_by() {
    let w = broken("placed-unapplied");
    hand(&w, "T02", &[(TOOL, "1\n"), ("made.txt", "1\n")], &[]);
    cure(&w, &[("made.txt", "2\n")], &[]);
    said_step(&w, &CHECKS, &|has| tool_where(has("broken.txt")));
    let runs = prefix_runs(&w, "check-1");
    assert_eq!(runs[0]["cured"], serde_json::json!([]));
    assert_eq!(on_develop(&w, "check-1"), [2, 2]);
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert_eq!(repairs(&w).len(), 1);
}

// One step over [`TOOL`]'s finding, each run of a tree without [`TOOL`] (`develop`'s) doing `at_develop` first, its tree brought by `t`.
fn step_while(
    w: &World,
    t: &dyn Fn(&str) -> Result<PathBuf, String>,
    at_develop: &dyn Fn(),
) -> Result<bool, String> {
    let run = |tree: &Path, _: &str, attempt: &Path| {
        if !tree.join(TOOL).exists() {
            at_develop();
        }
        std::fs::write(attempt, found(&[TOOL])).unwrap();
        2
    };
    let checks = ["hooks-changed", "other"].map(str::to_owned);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: t,
        make: &run,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None)
}

// A fix handed in on `staging` under a subject that names the snapshot's red.
pub(super) fn names_the_red(w: &World) {
    let sha = hand(w, "T05", &[("fix.txt", "1\n")], &[]);
    let side = w.root.with_file_name("hand");
    let subject = "77 T05: check-1's red mended";
    git(&side, &["commit", "-q", "--amend", "-m", subject]);
    let fix = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &fix]);
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(log, text.replace(&sha, &fix)).unwrap();
}

// A fix that names the red is handed in while `develop` is run: nothing is ejected or filed, and the line says so.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_fix_handed_in_as_develop_is_run_ends_the_red_with_nothing_ejected() {
    let w = world("placed-fixed");
    hand(&w, "T02", &[(TOOL, "1\n")], &[]);
    let done = std::cell::Cell::new(false);
    step_while(&w, &|c| brought(&w.common, c), &|| {
        if !done.replace(true) {
            names_the_red(&w);
        }
    })
    .unwrap();
    assert!(done.get());
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert!(crate::repairs::read(&w.common).is_empty());
}

// `develop`'s tree cannot be brought: the step's error, nothing ejected.
#[test]
fn a_develop_that_cannot_be_brought_is_an_error() {
    let w = world("placed-no-tree");
    hand(&w, "T02", &[(TOOL, "1\n")], &[]);
    let d = w.tip(DEVELOP);
    let t = |c: &str| {
        if c == d {
            return Err("no tree for develop".to_owned());
        }
        brought(&w.common, c)
    };
    let e = step_while(&w, &t, &|| {}).unwrap_err();
    assert!(e.contains("no tree for develop"), "{e}");
    assert!(ejected(&w).is_empty());
}
