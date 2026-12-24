// A `[blocking]` hand-in run as a cure on a prefix that lacks a change it was built on (`red/cures.rs`): red there for that absence
// alone, it is not charged with it, and the search goes on to the change the red is of.

use super::direct::BLOCKING;
use super::waits::{ejected, hand, lists_apart, step_once, world};
use super::*;

// The blocking hand-in: `uses.txt`, red without the `mod.txt` of the change it was built on, and `files`.
fn cure(w: &World, files: &[(&str, &str)], built_on: &[&String]) -> String {
    let tasks = format!("{BLOCKING}\n");
    let mut all = vec![("specs/77-x/tasks.md", tasks.as_str()), ("uses.txt", "u\n")];
    all.extend(files);
    let on: Vec<String> = built_on.iter().map(|c| (*c).clone()).collect();
    hand(w, "T01", &all, &on)
}

// Each run of the first snapshot's prefix ending at `p`: whether alone, and its exit.
fn runs_at(w: &World, p: &str) -> Vec<(bool, i64)> {
    prefix_runs(w, "check-1")
        .iter()
        .filter(|r| r["prefix"] == p)
        .map(|r| (r["alone"] == true, r["code"].as_i64().unwrap()))
        .collect()
}

// The cure's list stands in its `done` line, or in the lists' own file.
#[test]
fn a_cure_red_for_a_change_the_prefix_lacks_is_not_charged_and_the_red_change_is() {
    for apart in [false, true] {
        absent(apart);
    }
}

fn absent(apart: bool) {
    let w = world(&format!("cures-absent-{apart}"));
    let start = w.tip(DEVELOP);
    let a = hand(&w, "T02", &[("one.txt", "1\n")], &[]);
    // the search's first prefix ends here, before what the cure was built on
    let y = hand(&w, "T05", &[("two.txt", "2\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    let x = hand(&w, "T04", &[("bad.txt", "b\n")], &[]);
    let b = cure(&w, &[], &[&a, &y, &d]);
    if apart {
        lists_apart(&w, &[&b]);
    }
    step_once(&w);
    assert_eq!(ejected(&w).first(), Some(&x), "never the cure {b}");
    assert!(!ejected(&w).contains(&b));
    // red with the cure, green alone; and no prefix that lacks the cure moves develop
    assert_eq!(runs_at(&w, &y), [(false, 2), (true, 0)]);
    let first = of(&w, "moved")
        .into_iter()
        .find(|l| l["id"] == "check-1" && l["from"] == start.as_str());
    assert!(first.is_none(), "{first:?}");
}

#[test]
fn a_cure_red_itself_is_charged_at_its_own_place_though_the_prefixes_lack_its_base() {
    let w = world("cures-red");
    let a = hand(&w, "T02", &[("one.txt", "1\n")], &[]);
    let y = hand(&w, "T05", &[("two.txt", "2\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    let b = cure(&w, &[("bad.txt", "b\n")], &[&a, &y, &d]);
    step_once(&w);
    assert_eq!(ejected(&w), [b]);
}

#[test]
fn a_change_red_with_and_without_a_cure_whose_base_it_lacks_is_charged() {
    let w = world("cures-both");
    let x = hand(&w, "T02", &[("bad.txt", "b\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    cure(&w, &[], &[&d]);
    step_once(&w);
    assert_eq!(ejected(&w).first(), Some(&x));
    // the one run without the cure is not asked again at the charge
    assert_eq!(runs_at(&w, &x), [(false, 2), (true, 2)]);
}

// A suite's red is asked of the prefix before its placed change with the cures too (`red/named.rs`): red there for the cure's
// absent base alone, the change is not spared.
#[test]
fn a_placed_change_is_not_spared_for_a_cure_whose_base_the_prefix_before_it_lacks() {
    let w = world("cures-spared");
    let hook = ("scripts/sync-with-main.sh", "#!/bin/sh\n");
    let a = hand(&w, "T02", &[("one.txt", "1\n")], &[]);
    let x = hand(&w, "T04", &[hook, ("bad.txt", "b\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    cure(&w, &[], &[&a, &d]);
    let run = |tree: &Path, _: &str, attempt: &Path| {
        let has = |f: &str| tree.join(f).exists();
        let red = has("bad.txt") || (has("uses.txt") && !has("mod.txt"));
        let said = "HOOK TESTS FAILED: sync-with-main.sh (whole log kept: /x)\n  FAIL  the list is current\n";
        std::fs::write(attempt, if red { said } else { "" }).unwrap();
        i32::from(red) * 2
    };
    let checks = vec!["hooks-changed".to_owned()];
    let clock = || 100.0;
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &|c| brought(&w.common, c),
        make: &run,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &no_env,
    };
    step(&tier, &mut None).unwrap();
    assert!(of(&w, "spared").is_empty(), "{:?}", of(&w, "spared"));
    assert_eq!(ejected(&w).first(), Some(&x));
    let before: Vec<Value> = lines(&w.common)
        .into_iter()
        .filter(|l| l["event"] == "run" && l["k"] == 1 && l["prefix"] == a.as_str())
        .collect();
    assert_eq!(before[0]["before"], true, "{before:?}");
    assert_eq!(before[0]["code"], 2);
    assert_eq!(before[1]["alone"], true);
    assert_eq!(before[1]["code"], 0);
}
