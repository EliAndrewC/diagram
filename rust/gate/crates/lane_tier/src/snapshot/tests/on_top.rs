// A red change whose revert cannot be made stays on `staging` with its repair fixed on top. The tier holds its snapshot short of
// such a change until its repair is in, carries a cut through that repair, bisects with it applied, and charges the change's
// failing case to no other change. Without that, a snapshot holding the change and not its repair is red in the same case again,
// and a sound change behind it is ejected for it.

use std::fmt::Write as _;

use serde_json::json;

use super::pin::ASK;
use super::*;

// Two scripts `pipe-race` finds: one a change brings, its repair fixed on top, and another change's.
const RACE: &str = "scripts/hooks/lib/race.sh";
const OTHER_RACE: &str = "scripts/hooks/lib/other.sh";

// A world whose base holds the ask's Makefile and the feature's spec directory.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    commit(&w.root, "Makefile", ASK);
    commit(&w.root, "specs/open/features/494-x/spec.md", "spec\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

fn pool_line(w: &World, line: &Value) {
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{line}\n")).unwrap();
}

// `files` committed onto `staging`.
fn put(w: &World, subject: &str, files: &[&str]) -> String {
    let side = w.root.with_file_name("hand");
    if !side.is_dir() {
        let at = side.to_string_lossy().into_owned();
        git(&w.root, &["worktree", "add", "-q", "--detach", &at]);
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    for f in files {
        let path = side.join(f);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let was = std::fs::read_to_string(&path).unwrap_or_default();
        std::fs::write(&path, format!("{was}{subject}\n")).unwrap();
    }
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", subject]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    sha
}

// `files` handed in as feature 494's `task`, built on `on`, answering the repair `of` where one is named.
fn hand(w: &World, task: &str, files: &[&str], on: &[&str], of: &str) -> String {
    let sha = put(w, &format!("494 {task}: {}", files.join(" ")), files);
    let mut line = json!({"utc": karo_gate_core::record::repo::utc_now(), "event": "done", "handed_in": true,
        "detail": format!("494 {task}"), "commit": sha, "built_on": on});
    if !of.is_empty() {
        line["repair_of"] = json!(of);
    }
    pool_line(w, &line);
    sha
}

// The checks: `x.sh`'s suite red in T22's case while `t22.txt` stands without its mend (`fix.txt`, or `half.txt` with `rest.txt`), or
// `broke.txt` stands; the crate test of `rust/z/src/lib.rs` red while `z.txt` stands; red with nothing said while `quiet.txt` stands,
// or `uses.txt` without the `mod.txt` it was built on.
fn run(tree: &Path, target: &str, attempt: &Path) -> i32 {
    let has = |f: &str| tree.join(f).exists();
    let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
    let _ = writeln!(text, "ran {target}");
    let mut code = 0;
    let fixed = has("fix.txt") || has("half.txt") && has("rest.txt");
    if named(target) == "hooks-test" && (has("t22.txt") && !fixed || has("broke.txt")) {
        text.push_str("\u{1b}[1mHOOK TESTS FAILED: x.sh.4 (whole log kept: /x)\u{1b}[0m\n  ok    one\n  FAIL  it waits\n        wanted [1]\n");
        code = 2;
    }
    // `pipe-race` red on each script it finds, `RACE` while `race-fix.txt` is missing
    let races: Vec<&str> = [RACE, OTHER_RACE]
        .into_iter()
        .filter(|f| has(f) && !(*f == RACE && has("race-fix.txt")))
        .collect();
    if named(target) == "hooks-test" && !races.is_empty() {
        for f in &races {
            let _ = writeln!(
                text,
                "pipe-race: {f}:600: sha=$(git rev-list HEAD | grep -m1 -xF x)"
            );
        }
        text.push_str("pipe-race: 1 line(s) pipe into grep -q/-l/-m - grep a here-string instead (source tests/hooks/seen.sh)\n");
        text.push_str("\u{1b}[1mhooks-test FAILED: pipe-race\u{1b}[0m\n");
        code = 2;
    }
    if named(target) == "rust-test" && has("z.txt") {
        text.push_str("thread 'z::holds' panicked at z/src/lib.rs:3:5:\n\n");
        code = 2;
    }
    if named(target) == "rust-test" && (has("quiet.txt") || has("uses.txt") && !has("mod.txt")) {
        code = 2;
    }
    std::fs::write(attempt, text).unwrap();
    code
}

fn step_once(w: &World) -> bool {
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &run,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap()
}

fn ejected(w: &World) -> Vec<String> {
    of(w, "eject")
        .iter()
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect()
}

fn snapshots(w: &World) -> Vec<String> {
    of(w, "snapshot")
        .iter()
        .filter_map(|l| l["snapshot"].as_str().map(str::to_owned))
        .collect()
}

// The tier carried past `change` by hand, as `make tier-carry` writes it: the next snapshot is `staging`'s whole tip.
fn carried(w: &World, change: &str) {
    let utc = karo_gate_core::record::repo::utc_now();
    let line = json!({"tier": TIER, "change": change});
    crate::log::append(&w.common, &utc, crate::tier::EVENT, &line).unwrap();
}

// T22 handed in red behind `before`, a later commit changing its file and another, so its revert reaches past its own files: the
// first step files r1 for it on top, nothing reverted. Returns the world and T22's commit.
fn filed(tag: &str, before: &[&str]) -> (World, String) {
    let w = world(tag);
    for f in before {
        hand(&w, "T01", &[f], &[], "");
    }
    let x = hand(&w, "T22", &["t22.txt"], &[], "");
    put(&w, "a sweep", &["t22.txt", "swept.txt"]);
    assert!(step_once(&w));
    let entries = crate::repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "on-top");
    assert_eq!(entries[0]["repair"], "r1");
    assert_eq!(ejected(&w), [x.clone()]);
    (w, x)
}

// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
#[test]
fn no_snapshot_holds_an_unreverted_red_change_before_its_repair_is_in() {
    let (w, x) = filed("on-top-held", &["good.txt"]);
    let held = w.tip(DEVELOP);
    let ran = snapshots(&w).len();
    // a change of the suite whose case is red, handed in behind T22
    hand(&w, "T09", &["tests/hooks/test-x.sh"], &[], "");
    assert!(!step_once(&w));
    assert_eq!(snapshots(&w).len(), ran, "nothing is run before r1 is in");
    assert_eq!(ejected(&w), [x.clone()]);
    let waits = of(&w, "waits");
    assert_eq!(waits.len(), 1, "{waits:?}");
    assert_eq!(waits[0]["change"], x.as_str());
    assert_eq!(waits[0]["on"], x.as_str());
    assert_eq!(waits[0]["repair"], "r1");
    assert_eq!(waits[0]["cut"], held.as_str());
    // said once
    assert!(!step_once(&w));
    assert_eq!(of(&w, "waits").len(), 1);
    let fix = hand(&w, "T22", &["fix.txt"], &[], "r1");
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), fix);
    assert_eq!(ejected(&w), [x]);
}

// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
#[test]
fn a_repair_answered_moot_holds_nothing() {
    let (w, _) = filed("on-top-moot", &[]);
    pool_line(
        &w,
        &json!({"event": "moot", "repair_of": "r1", "moot": "withdrawn by hand"}),
    );
    let ran = snapshots(&w).len();
    hand(&w, "T10", &["b.txt"], &[], "");
    assert!(step_once(&w));
    assert_eq!(snapshots(&w).len(), ran + 1);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_charged_once.
#[test]
fn a_case_an_open_repair_names_ejects_no_other_change_and_a_red_of_its_own_still_does() {
    let (w, x) = filed("on-top-case", &[]);
    let held = w.tip(DEVELOP);
    hand(&w, "T09", &["tests/hooks/test-x.sh"], &[], "");
    carried(&w, &x);
    step_once(&w);
    // by the record alone T22's case would be placed on T09, the one change of that suite
    assert_eq!(ejected(&w), [x.clone()]);
    assert_eq!(w.tip(DEVELOP), held);
    assert!(prefix_runs(&w, "check-2").is_empty(), "nothing bisected");
    let last = of(&w, "owed").pop().unwrap();
    assert_eq!(last["info"], true, "{last}");
    assert_eq!(last["repair"], "r1", "{last}");
    // a change red on its own in the same snapshot is placed and ejected, T09 not
    let z = hand(&w, "T94", &["rust/z/src/lib.rs", "z.txt"], &[], "");
    step_once(&w);
    assert_eq!(ejected(&w), [x, z]);
}

// A snapshot red for two changes, each placed by the record: the entry filed for T22 names its own unit, so the other's case, in the
// same output, is never read as T22's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_charged_once.
#[test]
fn another_change_s_case_in_the_same_red_output_is_not_the_unreverted_change_s() {
    let w = world("on-top-two");
    let x = hand(&w, "T22", &["t22.txt", "tests/hooks/test-x.sh"], &[], "");
    put(&w, "a sweep", &["t22.txt", "swept.txt"]);
    let z = hand(&w, "T94", &["rust/z/src/lib.rs", "z.txt"], &[], "");
    step_once(&w);
    assert_eq!(ejected(&w), [x.clone(), z.clone()]);
    let again = hand(&w, "T95", &["rust/z/src/lib.rs", "z.txt"], &[], "");
    carried(&w, &x);
    step_once(&w);
    assert_eq!(ejected(&w), [x, z, again]);
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_red_no_change_is_named_for_is_not_bisected_over_an_unreverted_red_change() {
    let (w, x) = filed("on-top-unplaced", &[]);
    // its repair was never asked on the tip, as where a builder worked on it already, so its mend below leaves it open
    let log = crate::log::path(&w.common);
    let mut text = std::fs::read_to_string(&log).unwrap();
    text = text
        .split_inclusive('\n')
        .filter(|l| !l.contains("\"recheck\""))
        .collect();
    std::fs::write(&log, text).unwrap();
    hand(&w, "T10", &["quiet.txt"], &[], "");
    hand(&w, "T22", &["fix.txt"], &[], "r9");
    carried(&w, &x);
    step_once(&w);
    assert_eq!(ejected(&w), [x]);
    assert!(prefix_runs(&w, "check-2").is_empty());
    let last = of(&w, "owed").pop().unwrap();
    assert!(
        last["line"].as_str().unwrap().contains("not bisected"),
        "{last}"
    );
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_bisection_runs_the_prefixes_before_the_repair_with_it_and_finds_the_red_change() {
    let (w, x) = filed("on-top-bisect", &[]);
    let y = hand(&w, "T10", &["quiet.txt"], &[], "");
    let fix = hand(&w, "T22", &["fix.txt"], &[], "r1");
    step_once(&w);
    assert_eq!(ejected(&w), [x.clone(), y]);
    let runs = prefix_runs(&w, "check-2");
    let at = runs.iter().find(|l| l["prefix"] == x.as_str()).unwrap();
    assert_eq!(at["repaired"], json!([fix]), "{at}");
    assert_eq!(at["code"], 0, "{at}");
    // the change out, the rest is promoted with T22 and its repair
    assert!(holds(&w, DEVELOP, "fix.txt") && !holds(&w, DEVELOP, "quiet.txt"));
}

// T22 with its repair ejected on top of it in its turn, no revert made of either, and a mend that needs that repair's half.
// Hand-ins stand between T22 and the half, so that the search's first prefix ends there. Returns the world, T22, the half and the mend.
fn halved(tag: &str) -> (World, [String; 3]) {
    let (w, x) = filed(tag, &[]);
    for f in ["b1.txt", "b2.txt", "b3.txt", "b4.txt"] {
        hand(&w, "T01", &[f], &[], "");
    }
    let first = hand(&w, "T22", &["half.txt"], &[], "r1");
    put(&w, "a sweep", &["half.txt", "swept.txt"]);
    step_once(&w);
    assert_eq!(ejected(&w), [x.clone(), first.clone()]);
    let entry = crate::repairs::read(&w.common).pop().unwrap();
    assert_eq!(entry["why"], "on-top", "{entry}");
    let second = entry["repair"].as_str().unwrap().to_owned();
    let mend = hand(&w, "T22", &["rest.txt"], &[], &second);
    (w, [x, first, mend])
}

// A mend fixed on top of an ejected repair that was never reverted: a prefix that lacks both runs with both, the repair first. With the
// mend alone it is red, and the mend is charged for it in place of the red change behind it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_prefix_before_an_ejected_repair_runs_with_it_and_the_mend_on_top_of_it() {
    let (w, [x, half, mend]) = halved("on-top-both");
    let y = hand(&w, "T10", &["quiet.txt"], &[], "");
    while step_once(&w) {}
    assert_eq!(ejected(&w), [x.clone(), half.clone(), y]);
    let runs = prefix_runs(&w, "check-3");
    let first = &runs[0];
    assert_eq!(first["repaired"], json!([half, mend]), "{first}");
    assert_eq!(first["code"], 0, "{first}");
    assert!(holds(&w, DEVELOP, "rest.txt") && !holds(&w, DEVELOP, "quiet.txt"));
}

// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_charged_once.
#[test]
fn a_repair_that_leaves_the_case_red_is_the_one_ejected_and_the_hold_stands_until_the_next() {
    let (w, x) = filed("on-top-no-cure", &[]);
    hand(&w, "T09", &["tests/hooks/test-x.sh"], &[], "");
    let vain = hand(&w, "T22", &["vain.txt"], &[], "r1");
    step_once(&w);
    assert_eq!(ejected(&w), [x.clone(), vain.clone()]);
    let ran = snapshots(&w).len();
    hand(&w, "T10", &["b.txt"], &[], "");
    assert!(!step_once(&w));
    assert_eq!(snapshots(&w).len(), ran);
    // the repair of the repair answers r1's hold
    let second = crate::repairs::read(&w.common).pop().unwrap()["repair"].clone();
    let fix = hand(&w, "T22", &["fix.txt"], &[], second.as_str().unwrap());
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), fix);
    assert_eq!(ejected(&w), [x, vain]);
}

// The repair of an ejected repair answered moot, by its id or by the ejected repair's own change, with the mend put on `staging` by
// hand: nothing more comes to answer T22, so it holds no snapshot. Without this `develop` stands still behind it.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.unreverted_waits_too.
#[test]
fn an_ejected_repair_answered_moot_holds_nothing() {
    for by_change in [false, true] {
        let (w, x) = filed(&format!("on-top-moot-next-{by_change}"), &[]);
        let vain = hand(&w, "T22", &["vain.txt"], &[], "r1");
        step_once(&w);
        assert_eq!(ejected(&w), [x.clone(), vain.clone()]);
        let tip = put(&w, "the mend by hand", &["fix.txt"]);
        assert!(!step_once(&w), "held until the moot");
        let second = crate::repairs::read(&w.common).pop().unwrap()["repair"].clone();
        let mut moot = json!({"event": "moot", "moot": "mended on staging"});
        if by_change {
            moot["change_of"] = json!(vain);
        } else {
            moot["repair_of"] = second;
        }
        pool_line(&w, &moot);
        assert!(step_once(&w));
        assert_eq!(w.tip(DEVELOP), tip);
        assert_eq!(ejected(&w), [x, vain]);
    }
}

// The repair mended the case and a later change broke it again: that change is ejected, the good repair stands.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_charged_once.
#[test]
fn a_later_change_that_breaks_the_mended_case_again_is_ejected_and_the_repair_stands() {
    let (w, x) = filed("on-top-broke", &[]);
    let fix = hand(&w, "T22", &["fix.txt"], &[], "r1");
    hand(&w, "T09", &["tests/hooks/test-x.sh"], &[], "");
    let broke = hand(&w, "T30", &["broke.txt"], &[], "");
    step_once(&w);
    assert_eq!(ejected(&w), [x, broke]);
    git(&w.root, &["merge-base", "--is-ancestor", &fix, DEVELOP]);
    assert!(holds(&w, DEVELOP, "tests/hooks/test-x.sh") && !holds(&w, DEVELOP, "broke.txt"));
}

// A wait cuts the snapshot at T22, whose repair stands after the cut.
fn cut_at_the_change(tag: &str) -> (World, String, String, String) {
    let (w, x) = filed(tag, &[]);
    let module = hand(
        &w,
        "T09",
        &["mod.txt", "z.txt", "rust/z/src/lib.rs"],
        &[],
        "",
    );
    let uses = hand(&w, "T45", &["uses.txt"], &[&module], "");
    let fix = hand(&w, "T22", &["fix.txt"], &[], "r1");
    // T09 is red on its own and ejected; T45, built on it, waits
    step_once(&w);
    assert_eq!(ejected(&w), [x, module.clone()]);
    (w, module, uses, fix)
}

// Asserts LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair.
#[test]
fn a_cut_before_the_repair_of_an_unreverted_change_is_carried_through_it_and_the_reverts_it_meets()
{
    let (w, module, uses, fix) = cut_at_the_change("on-top-carry");
    let revert = of(&w, "revert")[0]["to"].as_str().unwrap().to_owned();
    assert_eq!(of(&w, "waits")[0]["change"], uses.as_str());
    // never T22 alone, nor the repair's prefix, which still holds T09's red: through T09's revert
    assert_eq!(snapshots(&w)[1..], [fix, revert]);
    // red for T09 missing, which T45 waits for: T45 is never charged, nothing bisected
    let id = of(&w, "snapshot").pop().unwrap()["id"].clone();
    assert!(prefix_runs(&w, id.as_str().unwrap()).is_empty());
    let last = of(&w, "owed").pop().unwrap();
    assert!(
        last["line"].as_str().unwrap().contains("not bisected"),
        "{last}"
    );
    // T09's repair in: the whole tip is promoted
    let back = hand(&w, "T09", &["mod.txt"], &[], "r2");
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), back);
    assert_eq!(ejected(&w).len(), 2, "{module}");
}

// A `pipe-race` finding whose repair is fixed on top: T30 is handed in red, and a later commit changes its other file together with
// one T30 never touched, so T30's revert would reach past its own files and r1 is filed on top. Later snapshots hold the same
// finding, which must not be bisected. Returns the world and T30's commit.
fn raced(tag: &str) -> (World, String) {
    let w = world(tag);
    let x = hand(&w, "T30", &[RACE, "t30.txt"], &[], "");
    put(&w, "a sweep", &["t30.txt", "swept.txt"]);
    assert!(step_once(&w));
    let entries = crate::repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "on-top");
    assert_eq!(
        entries[0]["units"],
        json!([format!("{RACE} named by pipe-race")])
    );
    assert_eq!(ejected(&w), [x.clone()]);
    (w, x)
}

// Its second snapshot, holding the change: the same check's finding on the same file and line is the repair's - named so, nothing
// ejected or bisected - and once the repair is in the whole tip is promoted.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_charged_once.
#[test]
fn a_check_s_finding_on_an_unreverted_change_s_file_and_line_is_its_repair_s_and_not_bisected() {
    let (w, x) = raced("on-top-race");
    let held = w.tip(DEVELOP);
    hand(&w, "T31", &["b.txt"], &[], "");
    carried(&w, &x);
    step_once(&w);
    let id = of(&w, "snapshot").pop().unwrap()["id"].clone();
    assert_eq!(ejected(&w), [x.clone()]);
    assert_eq!(w.tip(DEVELOP), held);
    assert!(
        prefix_runs(&w, id.as_str().unwrap()).is_empty(),
        "nothing bisected"
    );
    let last = of(&w, "owed").pop().unwrap();
    assert_eq!(last["info"], true, "{last}");
    assert_eq!(last["repair"], "r1", "{last}");
    let fix = hand(&w, "T30", &["race-fix.txt"], &[], "r1");
    assert!(step_once(&w));
    assert_eq!(w.tip(DEVELOP), fix);
    assert_eq!(ejected(&w), [x]);
}

// The same check finding another file in the same snapshot is that file's change's own red: placed and ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_charged_once.
#[test]
fn the_same_check_s_finding_on_another_file_is_still_its_own_change_s() {
    let (w, x) = raced("on-top-race-other");
    let y = hand(&w, "T32", &[OTHER_RACE], &[], "");
    carried(&w, &x);
    step_once(&w);
    assert_eq!(ejected(&w), [x, y]);
}

// A finding placed on a change that waits for the open repair: the change is not ejected, so `develop` is not run for it.
#[test]
fn a_finding_of_a_waiting_change_is_not_asked_of_develop() {
    let w = world("on-top-waiting");
    // ejected and reverted, its repair open
    let x = hand(&w, "T30", &["z.txt"], &[], "");
    step_once(&w);
    assert_eq!(ejected(&w), [x.clone()]);
    let waiting = hand(&w, "T31", &[OTHER_RACE], &[&x], "");
    carried(&w, &waiting);
    step_once(&w);
    let placed = of(&w, "attribute").pop().unwrap();
    assert_eq!(placed["candidates"], json!([waiting]));
    let id = placed["id"].as_str().unwrap();
    assert!(prefix_runs(&w, id).is_empty());
    assert_eq!(ejected(&w), [x]);
}
