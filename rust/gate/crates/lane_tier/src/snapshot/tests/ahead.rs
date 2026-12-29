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
                karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
            let dir = w.common.join("karo-events");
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
        second: None,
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

// The runs of the first snapshot's search: each one's prefix length and exit.
fn searched(w: &World) -> Vec<(i64, i64)> {
    prefix_runs(w, "check-1")
        .iter()
        .filter(|r| r["before"] == false)
        .map(|r| (r["k"].as_i64().unwrap(), r["code"].as_i64().unwrap()))
        .collect()
}

// `crate_b` and the crate it is built on, on `develop`, with the manifests that say so.
fn built_on_core(tag: &str) -> World {
    let w = world(tag);
    let on = "[package]\nname = \"b\"\n\n[dependencies]\ncore = { path = \"../core\" }\n";
    let files = [
        ("rust/crate_b/Cargo.toml", on),
        ("rust/crate_b/lib.rs", "x\n"),
        ("rust/core/Cargo.toml", "[package]\nname = \"core\"\n"),
    ];
    hand(&w, "T06", &files, &[]);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    w
}

// check-4258, 2026-12-27: the chain's first change alone touches the red crate, and a later one breaks it through a crate it is built on.
// The crate is green at the first, and the change to the crate it is built on is asked before the six others.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_crate_s_red_a_later_change_brought_is_charged_to_it_and_what_the_crate_is_built_on_is_asked_first(
) {
    let w = built_on_core("ahead-later");
    let edit = hand(&w, "T02", &[("rust/crate_b/other.rs", "1\n")], &[]);
    for n in 0..3 {
        hand(&w, "T03", &[(&format!("a{n}.txt"), "1\n")], &[]);
    }
    let core = hand(&w, "T04", &[("rust/core/lib.rs", "1\n")], &[]);
    for n in 0..3 {
        hand(&w, "T05", &[(&format!("b{n}.txt"), "1\n")], &[]);
    }
    crate_step(&w, &|has| has("rust/core/lib.rs"));
    assert_eq!(of(&w, "attribute")[0]["how"], "record");
    assert_eq!(ejected(&w), [core]);
    let spared = of(&w, "spared");
    assert_eq!(spared.len(), 1, "{spared:?}");
    assert_eq!(spared[0]["change"], edit.as_str());
    assert_eq!(
        (&spared[0]["k"], &spared[0]["later"]),
        (&1.into(), &true.into())
    );
    assert_eq!(asked(&w), [(1, 0, false)]);
    assert_eq!(searched(&w), [(5, 2), (4, 0)]);
}

// Green at the change, and the next change touches nothing the crate is known to rest on: found all the same.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_red_brought_by_a_change_to_nothing_the_crate_is_built_on_is_found_too() {
    let w = built_on_core("ahead-later-other");
    hand(&w, "T02", &[(TEST, "1\n")], &[]);
    hand(&w, "T03", &[("a.txt", "1\n")], &[]);
    let read = hand(&w, "T04", &[("read.txt", "1\n")], &[]);
    crate_step(&w, &|has| has("read.txt"));
    assert_eq!(ejected(&w), [read]);
    assert_eq!(searched(&w), [(2, 0)]);
}

// Red at the change and green before it, with a later change after: its own.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_red_at_the_change_is_its_own_though_others_follow() {
    let w = built_on_core("ahead-own-first");
    let edit = hand(&w, "T02", &[(TEST, "1\n")], &[]);
    hand(&w, "T03", &[("rust/core/lib.rs", "1\n")], &[]);
    crate_step(&w, &|has| has(TEST));
    assert_eq!(ejected(&w), [edit]);
    assert_eq!(asked(&w), [(1, 2, false)]);
    assert!(of(&w, "spared").is_empty());
}

// A check's finding in a file the first change edited, by a rule a later one altered: no short run answers it, so the search asks the
// whole checks.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_finding_a_later_change_s_rule_brought_is_charged_to_it() {
    let w = world("ahead-later-finding");
    hand(&w, "T02", &[(TOOL, "1\n")], &[]);
    let rule = hand(&w, "T03", &[(RULE, "1\n")], &[]);
    hand(&w, "T04", &[("a.txt", "1\n")], &[]);
    said_step(&w, &CHECKS, &|has| finding(has(RULE)));
    assert_eq!(ejected(&w), [rule]);
    assert_eq!(of(&w, "spared")[0]["later"], true);
}

// A later cure the prefix lacks: green at the change with it and without it, and the search starts at `develop`, as it does with any cure.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_change_spared_at_a_prefix_that_lacks_a_cure_is_searched_past_from_develop() {
    let w = built_on_core("ahead-later-cured");
    hand(&w, "T02", &[(TEST, "1\n")], &[]);
    let core = hand(&w, "T03", &[("rust/core/lib.rs", "1\n")], &[]);
    cure(&w, &[], &[]);
    crate_step(&w, &|has| has("rust/core/lib.rs"));
    assert_eq!(ejected(&w), [core]);
    assert!(searched(&w).contains(&(1, 0)), "{:?}", searched(&w));
}

// A fix that names the red is handed in as the prefix ending with the change is brought: nothing is put out or spared.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_fix_handed_in_as_the_change_s_own_prefix_is_asked_ends_the_red() {
    let w = built_on_core("ahead-later-fixed");
    let edit = hand(&w, "T02", &[(TEST, "1\n")], &[]);
    hand(&w, "T03", &[("rust/core/lib.rs", "1\n")], &[]);
    let bring = |c: &str| {
        if c == edit {
            super::placed::names_the_red(&w);
        }
        brought(&w.common, c)
    };
    crate_step_while(&w, &|has| has("rust/core/lib.rs"), &bring).unwrap();
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    assert!(of(&w, "spared").is_empty());
}

// The step stopped where the change's own prefix is brought, or once the change is spared, where the search's first is: nothing is put out,
// and the next step reads the red whole again and puts out the later change once.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_step_cut_short_as_a_change_is_spared_is_made_again_whole() {
    for (at, spared) in [(0, 0), (1, 1)] {
        let w = built_on_core(&format!("ahead-later-cut-{at}"));
        let chain = [
            hand(&w, "T02", &[(TEST, "1\n")], &[]),
            hand(&w, "T03", &[("a.txt", "1\n")], &[]),
            hand(&w, "T04", &[("rust/core/lib.rs", "1\n")], &[]),
        ];
        let red = |has: &dyn Fn(&str) -> bool| has("rust/core/lib.rs");
        let cut = |c: &str| {
            if c == chain[at] {
                return Err("cut short".to_owned());
            }
            brought(&w.common, c)
        };
        assert!(crate_step_while(&w, &red, &cut).is_err());
        assert!(ejected(&w).is_empty());
        assert_eq!(of(&w, "spared").len(), spared);
        // a snapshot that ran red is run again once `staging` moves
        hand(&w, "T05", &[("b.txt", "1\n")], &[]);
        crate_step(&w, &red);
        assert_eq!(ejected(&w), [chain[2].clone()], "cut at {at}");
        assert_eq!(crate::repairs::read(&w.common).len(), 1);
    }
}
