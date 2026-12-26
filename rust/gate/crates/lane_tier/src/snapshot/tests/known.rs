// A prefix that adds nothing the search has not judged (`red/known.rs`): one with a tree already run, or one that adds only filings
// to a green tree, takes that answer with no check run, and `develop` still moves to it. A merge that brings a change is run.

use super::*;

const FILING: &str = "specs/open/features/77-x/note.md";

// `staging`'s tip merged with a side commit: `file` brought by the merge, or its tree left as it stood (`develop` taken back).
fn merge(w: &World, file: Option<&str>) -> String {
    let tip = w.tip(STAGING);
    let of = file.map_or_else(|| tip.clone(), |f| w.hand_in(f));
    let tree = git(&w.root, &["rev-parse", &format!("{of}^{{tree}}")]);
    let side = git(&w.root, &["commit-tree", &tree, "-p", &tip, "-m", "side"]);
    let m = git(
        &w.root,
        &["commit-tree", &tree, "-p", &tip, "-p", &side, "-m", "taken"],
    );
    git(&w.root, &["update-ref", STAGING, &m]);
    m
}

// The first snapshot's prefixes in the order asked: each one's length and the commit whose answer it took (none where it was run).
fn asked(w: &World) -> Vec<(u64, Option<String>)> {
    prefix_runs(w, "check-1")
        .iter()
        .map(|r| {
            assert_eq!(r["same"].is_string(), r["checks"] == serde_json::json!([]));
            let same = r["same"].as_str().map(str::to_owned);
            (r["k"].as_u64().unwrap(), same)
        })
        .collect()
}

// One step with `bad.txt` red: the commits `rust-test` ran at, and the first change ejected.
fn stepped(w: &World) -> (Vec<String>, String) {
    let m = ByFile::new(&["bad.txt"]);
    assert!(step_by(w, &m, &mut None));
    let ran = m.runs.borrow().iter().map(|(at, _)| at.clone()).collect();
    let out = of(w, "eject")[0]["change"].as_str().unwrap().to_owned();
    (ran, out)
}

// check-3781: the bad change between two merges that brought nothing. The prefix before it is green, so it is charged at once.
#[test]
fn a_merge_that_brought_nothing_takes_the_answer_of_the_tree_before_it() {
    let w = World::new("check-known-merge");
    w.hand_in("a.txt");
    let b = w.hand_in("b.txt");
    let m = merge(&w, None);
    let bad = w.hand_in("bad.txt");
    let s = merge(&w, None);
    let (ran, out) = stepped(&w);
    assert_eq!(out, bad);
    // the prefix of four has the snapshot's own tree: red as the snapshot is
    assert_eq!(
        asked(&w),
        [(2, None), (3, Some(b.clone())), (4, Some(s.clone()))]
    );
    assert_eq!(ran[..2], [s, b.clone()]);
    assert!(!ran.contains(&m) && !ran.contains(&bad), "{ran:?}");
    assert_eq!(develop_tips(&w)[..2], [b, m.clone()]);
    // the merge's own tree was run, so its `moved` line says so
    assert_eq!(of(&w, "moved")[1]["ran"], m.as_str());
}

// A red answer is taken too, its output with it: the change is charged, never the merge after it.
#[test]
fn a_tree_already_red_is_red_again_with_the_same_output() {
    let w = World::new("check-known-red");
    let bad = w.hand_in("bad.txt");
    let m = merge(&w, None);
    w.hand_in("c.txt");
    w.hand_in("d.txt");
    let (_, out) = stepped(&w);
    assert_eq!(out, bad);
    // the first change is charged once `develop` is run
    assert_eq!(asked(&w), [(2, None), (1, Some(m)), (0, None)]);
    let runs = prefix_runs(&w, "check-1");
    let read = |i: usize| std::fs::read_to_string(runs[i]["attempt"].as_str().unwrap()).unwrap();
    assert_eq!(read(0), read(1));
    assert_eq!(runs[1]["red"], serde_json::json!(["rust-test"]));
}

// A chain that holds filings: `hand_in` writes under `specs/open/features/77-x/`, which stands first.
fn filings(tag: &str) -> World {
    let w = World::new(tag);
    let side = w.root.with_file_name("hand");
    w.hand_in("a.txt");
    std::fs::create_dir_all(side.join("specs/open/features/77-x")).unwrap();
    w
}

#[test]
fn a_filing_after_a_green_prefix_is_not_run_and_develop_moves_to_it() {
    let w = filings("check-known-filing");
    let b = w.hand_in("b.txt");
    let filed = w.hand_in(FILING);
    let bad = w.hand_in("bad.txt");
    let (ran, out) = stepped(&w);
    assert_eq!(out, bad);
    assert_eq!(asked(&w), [(2, None), (3, Some(b.clone()))]);
    assert!(!ran.contains(&filed));
    assert_eq!(develop_tips(&w)[..2], [b.clone(), filed]);
    // no check ran the filing: the line names the commit that was run
    assert_eq!(of(&w, "moved")[1]["ran"], b.as_str());
}

// With nothing but filings since the last green tree the red is one of theirs, and only a run says which.
#[test]
fn a_filing_is_run_where_no_other_change_is_left() {
    let w = filings("check-known-filings-alone");
    let m = ByFile::new(&[FILING]);
    let red = w.hand_in(FILING);
    w.hand_in("specs/open/features/77-x/more.md");
    // the filing's own run is red, and it is the change charged; no revert takes a filing out
    let e = tried(&w, &m, &mut None).unwrap_err();
    assert!(e.starts_with(&red[..10]), "{e}");
    let runs = prefix_runs(&w, "check-1");
    let at = runs.iter().find(|r| r["prefix"] == red.as_str()).unwrap();
    assert_eq!((&at["code"], &at["same"]), (&2.into(), &Value::Null));
}

#[test]
fn a_merge_that_brought_a_change_is_run_and_found() {
    let w = World::new("check-known-brought");
    let a = w.hand_in("a.txt");
    // its first parent is `a`: the `bad.txt` it brings is in no other commit of the chain
    let m = merge(&w, Some("bad.txt"));
    w.hand_in("c.txt");
    let bad = ByFile::new(&["bad.txt"]);
    step_by(&w, &bad, &mut None);
    assert_eq!(asked(&w), [(1, None), (2, None)]);
    assert!(bad.runs.borrow().iter().any(|(at, _)| *at == m));
    assert_eq!(w.tip(DEVELOP), a);
    let said = "the merge that took main";
    let owed = of(&w, "owed");
    assert!(owed
        .iter()
        .any(|l| l["line"].as_str().unwrap().contains(said)));
}
