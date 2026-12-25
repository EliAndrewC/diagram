// A red the record places on the change that edited its file or crate, and that an earlier change of the chain brought
// (`red/bisect/ahead.rs`): a check whose rule the earlier one altered, or a crate that what it changed turns red. The prefix before the
// placed change is red too, so that change is spared, and the search puts out the one that brought the red.

use super::cures::{cure, said_step};
use super::waits::{ejected, hand, world};
use super::*;

const TOOL: &str = "scripts/tool.sh";
const RULE: &str = "docs/rule.txt";
const CHECKS: [&str; 1] = ["hooks-changed"];

fn finding(red: bool) -> Option<String> {
    red.then(|| format!("pipe-race: {TOOL}:6: x\nhooks-test FAILED: pipe-race\n"))
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_finding_an_earlier_change_brought_is_charged_to_it_and_not_to_the_file_s_last_editor() {
    let w = world("ahead-finding");
    let rule = hand(&w, "T02", &[(RULE, "1\n")], &[]);
    let edit = hand(&w, "T03", &[(TOOL, "1\n")], &[]);
    said_step(&w, &CHECKS, &|has| finding(has(RULE)));
    assert_eq!(of(&w, "attribute")[0]["how"], "record");
    assert_eq!(ejected(&w), [rule]);
    let spared = of(&w, "spared");
    assert_eq!(spared.len(), 1, "{spared:?}");
    assert_eq!(spared[0]["change"], edit.as_str());
    assert_eq!(spared[0]["k"], 1);
}

const CRATE: &str = "rust/crate_b";
const TEST: &str = "rust/crate_b/src/t.rs";

// One step over a `rust-test` and each probe of `crate_b`, red where `red` holds of the tree. The snapshot's run writes the crate's red Phase
// line.
fn crate_step(w: &World, red: &dyn Fn(&dyn Fn(&str) -> bool) -> bool) {
    crate_step_while(w, red, &|c| brought(&w.common, c)).unwrap();
}

// [`crate_step`], the tree of each commit brought by `t`.
fn crate_step_while(
    w: &World,
    red: &dyn Fn(&dyn Fn(&str) -> bool) -> bool,
    t: &dyn Fn(&str) -> Result<PathBuf, String>,
) -> Result<bool, String> {
    let run = |tree: &Path, target: &str, attempt: &Path| {
        let red = red(&|f| tree.join(f).exists());
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        if red {
            text.push_str("thread 't::one' panicked at crate_b/src/t.rs:9:5:\n");
            let at =
                l7r_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
            let dir = w.common.join("l7r-events");
            std::fs::create_dir_all(&dir).unwrap();
            let phase = serde_json::json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
                "clone": tree.to_string_lossy(), "crates": [CRATE]});
            if target == "rust-test" {
                std::fs::write(dir.join("_unassigned.jsonl"), format!("{phase}\n")).unwrap();
            }
        }
        std::fs::write(attempt, format!("{text}ran {target}\n")).unwrap();
        i32::from(red) * 2
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &["rust-test".to_owned()],
        tree: t,
        make: &run,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &no_env,
    };
    step(&tier, &mut None)
}

// `develop` holding `files` over [`world`]'s.
fn based(tag: &str, files: &[&str]) -> World {
    let w = world(tag);
    let all: Vec<(&str, &str)> = files.iter().map(|f| (*f, "x\n")).collect();
    hand(&w, "T06", &all, &[]);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    w
}

// By the crate's own unit, and by the failing test's file.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_crate_s_red_an_earlier_change_brought_is_charged_to_it() {
    for (tag, edits) in [("crate", "rust/crate_b/other.rs"), ("test", TEST)] {
        let w = based(&format!("ahead-{tag}"), &["rust/crate_b/lib.rs"]);
        let core = hand(&w, "T02", &[("rust/core/lib.rs", "1\n")], &[]);
        let edit = hand(&w, "T03", &[(edits, "1\n")], &[]);
        crate_step(&w, &|has| has("rust/core/lib.rs"));
        assert_eq!(of(&w, "attribute")[0]["how"], "record", "{tag}");
        assert_eq!(ejected(&w), [core], "{tag}");
        assert_eq!(of(&w, "spared")[0]["change"], edit.as_str(), "{tag}");
    }
}

// The runs made before a placed change: each one's prefix length, exit, and whether without cures.
fn asked(w: &World) -> Vec<(i64, i64, bool)> {
    prefix_runs(w, "check-1")
        .iter()
        .filter(|r| r["before"] == true)
        .map(|r| {
            let n = |f: &str| r[f].as_i64().unwrap();
            (n("k"), n("code"), r["alone"] == true)
        })
        .collect()
}

// Green just before the change: the red is its own, by either way of asking.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_red_the_prefix_before_does_not_show_is_the_change_s_own() {
    let w = world("ahead-own");
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    let edit = hand(&w, "T03", &[(TOOL, "1\n")], &[]);
    said_step(&w, &CHECKS, &|has| finding(has(TOOL)));
    assert_eq!(ejected(&w), [edit]);
    assert_eq!(asked(&w), [(1, 0, false)]);
    let w = based("ahead-own-crate", &["rust/crate_b/lib.rs"]);
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    let edit = hand(&w, "T03", &[(TEST, "1\n")], &[]);
    crate_step(&w, &|has| has(TEST));
    assert_eq!(ejected(&w), [edit]);
    assert_eq!(asked(&w), [(1, 0, false)]);
}

// The change makes the crate, so there is nothing to run before it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_crate_the_change_makes_is_not_asked_before_it() {
    let w = world("ahead-made");
    hand(&w, "T02", &[("a.txt", "1\n")], &[]);
    let made = hand(&w, "T03", &[("rust/crate_b/lib.rs", "1\n")], &[]);
    crate_step(&w, &|has| has("rust/crate_b/lib.rs"));
    assert_eq!(ejected(&w), [made]);
    assert!(asked(&w).is_empty(), "{:?}", asked(&w));
}

// Two findings on one change, one of them brought before it: the change is put out for the other alone, and the next snapshot, red in the
// first still, puts out the change that brought it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_change_is_put_out_for_the_finding_that_is_its_own_alone() {
    let other = "scripts/other.sh";
    let w = world("ahead-both");
    let rule = hand(&w, "T02", &[(RULE, "1\n")], &[]);
    let edit = hand(&w, "T03", &[(TOOL, "1\n"), (other, "1\n")], &[]);
    said_step(&w, &CHECKS, &|has| {
        let own = if has(other) {
            format!("pipe-race: {other}:6: x\n")
        } else {
            String::new()
        };
        finding(has(RULE)).map(|f| own + &f)
    });
    assert_eq!(ejected(&w), [edit, rule]);
    let unit = |file: &str| format!("{file} named by pipe-race");
    let spared = &of(&w, "spared")[0]["units"];
    assert_eq!(spared, &serde_json::json!([unit(TOOL)]));
    // the later ejection joins the first one's repair, its unit after this
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs[0]["units"][0], unit(other).as_str());
}

// The prefix lacks a cure: it is run with it and without it, and one red both times spares the change.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_prefix_that_lacks_a_cure_is_judged_with_it_and_without_it() {
    let w = world("ahead-cured");
    let rule = hand(&w, "T02", &[(RULE, "1\n")], &[]);
    hand(&w, "T03", &[(TOOL, "1\n")], &[]);
    cure(&w, &[], &[]);
    said_step(&w, &CHECKS, &|has| finding(has(RULE)));
    assert_eq!(asked(&w), [(1, 2, false), (1, 2, true)]);
    assert!(of(&w, "spared")[0]["attempt"]
        .as_str()
        .is_some_and(|a| a.ends_with("check-1-p1-ask0-alone.log")));
    assert_eq!(ejected(&w), [rule]);
}

// A fix that names the red is handed in as the prefix is brought: nothing is put out. A prefix that cannot be brought is the step's error.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_fix_handed_in_meanwhile_ends_the_red_and_a_prefix_with_no_tree_is_an_error() {
    for fixed in [true, false] {
        let w = based(&format!("ahead-while-{fixed}"), &["rust/crate_b/lib.rs"]);
        let core = hand(&w, "T02", &[("rust/core/lib.rs", "1\n")], &[]);
        hand(&w, "T03", &[(TEST, "1\n")], &[]);
        let bring = |c: &str| {
            if c == core {
                if !fixed {
                    return Err("no tree for the prefix".to_owned());
                }
                super::placed::names_the_red(&w);
            }
            brought(&w.common, c)
        };
        let came = crate_step_while(&w, &|has| has("rust/core/lib.rs"), &bring);
        assert_eq!(came.is_err(), !fixed, "{came:?}");
        assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
        assert!(crate::repairs::read(&w.common).is_empty());
    }
}
