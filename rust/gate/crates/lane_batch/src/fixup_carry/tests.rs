// The carry of an ended batch's fix-up onto `staging` (464 T69 (4)), its decisions on values already read (491 T17, plan D1): the
// road, the words, what `origin/main` holds but for the ejected files, the repair a stopped carry files. The carry's own steps are
// `put`'s ([`put`]) and the conflicts' ([`conflicts`]); what stays end to end is [`e2e`].

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use super::Ended;

// A fix-up `r34` of commit `c0ffee`, not dropped.
fn fix() -> Ended {
    Ended {
        commit: "c0ffee".to_owned(),
        repair: "r34".to_owned(),
        dropped: false,
    }
}

// The lines of batch `lane-13` asking fix-up `r34`, its commit arriving with exit `code`.
fn asked(code: i32) -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({"event": "fixup", "batch": "lane-13", "repair": "r34", "n": 1}),
        serde_json::json!({"event": "fixed", "batch": "lane-13", "commit": "c0ffee", "code": code}),
    ]
}

// 463 T049: the ended batch's fix-up is carried in the coordinator's tree - in the develop branch layout the registry's entry,
// never the main checkout that holds the git common directory (the old shape's clone answer removed by 476 T34).
#[test]
fn the_fix_up_is_carried_in_the_coordinator_s_tree() {
    let dir = l7r_gate_core::ci::fixtures::scratch("end-carry-layout");
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_of(dir.path());
    let common = dir.path().join(".git");
    assert_eq!(super::tree_of(&common), coordinator);
    assert_ne!(super::tree_of(&common), dir.path());
}

// 468 T111: the fix-up's delta held on a rev but for the named files is read so, those files named; one the rev lacks elsewhere, or
// holds whole, is not - on merge-tree's and diff-tree's answers as git 2.53.0 gave them (2026-12-20).
#[test]
fn a_fix_up_held_but_for_the_ejected_files_names_only_those() {
    let files = |f: &[&str]| {
        f.iter()
            .map(|x| (*x).to_owned())
            .collect::<BTreeSet<String>>()
    };
    let tree = "9ff50c54b358627ae3cc2253580ff4a691afdd7c";
    let conflicted = format!(
        "{tree}\n100644 1191247b6d9a206f6ba3d8ac79e26d041dd86941 1\tm.txt\n\nAuto-merging m.txt\n"
    );
    assert_eq!(
        super::merged_tree((Some(1), conflicted)),
        Some(tree.to_owned())
    );
    assert_eq!(
        super::merged_tree((Some(0), format!("{tree}\n"))),
        Some(tree.to_owned())
    );
    // git's own failure, or nothing written
    assert_eq!(super::merged_tree((Some(128), format!("{tree}\n"))), None);
    assert_eq!(super::merged_tree((None, String::new())), None);
    // the rev lacks rust/fix.rs: held but for it, not held but for another file
    let diff = |d: &str| (Some(0), d.to_owned());
    let got = super::only_in(diff("rust/fix.rs\n"), &files(&["rust/fix.rs"]));
    assert_eq!(got, Some(vec!["rust/fix.rs".to_owned()]));
    assert_eq!(
        super::only_in(diff("rust/fix.rs\n"), &files(&["rust/a.rs"])),
        None
    );
    // the rev holds it whole: nothing differs, so nothing is named; diff-tree's failure names nothing
    assert_eq!(super::only_in(diff(""), &files(&["rust/fix.rs"])), None);
    let failed = (Some(128), "rust/fix.rs\n".to_owned());
    assert_eq!(super::only_in(failed, &files(&["rust/fix.rs"])), None);
}

// 468 T123: a file the fix-up's parent holds is put back as its mode and blob; one it lacks is removed (None), as `ls-tree` names it.
#[test]
fn an_ejected_file_is_put_back_as_the_parent_holds_it() {
    let entry = "100644 blob 1191247b6d9a206f6ba3d8ac79e26d041dd86941\tx.txt\n";
    let info = super::scratch::restored(entry, "x.txt");
    assert_eq!(
        info.as_deref(),
        Some("100644,1191247b6d9a206f6ba3d8ac79e26d041dd86941,x.txt")
    );
    assert_eq!(super::scratch::restored("", "y.txt"), None);
    assert_eq!(
        super::scratch::restored("100644 blob\tz.txt\n", "z.txt"),
        None
    );
}

// `f` run where the fix-up is taken in a directory with no repository, each ref it keeps recorded, no git asked: what `f` returned, and
// each ref kept as `<name> <commit>`.
fn recorded<T>(f: impl FnOnce(&super::At) -> T) -> (T, Vec<String>) {
    let mut f = Some(f);
    let mut got = None;
    let refs = kept_by(&mut |at| got = f.take().map(|f| f(at)));
    (got.expect("`f` runs once"), refs)
}

// [`recorded`]'s one place to stand, its record of the refs kept out of the generic function, so the recording closure is one
// function every test calls: `run` given the place, each ref kept as `<name> <commit>`.
fn kept_by(run: &mut dyn FnMut(&super::At)) -> Vec<String> {
    let dir = l7r_base::tempdir::TempDir::new("lane-end-recorded");
    let refs = RefCell::new(Vec::new());
    let keep = |name: &str, commit: &str| refs.borrow_mut().push(format!("{name} {commit}"));
    run(&super::At {
        clone: dir.path(),
        keep: &keep,
    });
    refs.into_inner()
}

// No delta outside the ejected files made: one function for each call of the outside carry that makes none.
fn none_made(_: &[String]) -> Option<String> {
    None
}

// 468 T123: an outside carry is made of the fix-up's files among the ejected ones; one that cannot be made (here no `staged` setting)
// keeps the fix-up whole and says why, as any carry does; one whose delta is nothing but those files is kept, owing no carry; one
// mending none of them is carried whole.
#[test]
fn an_outside_carry_that_cannot_be_made_keeps_the_fix_up_and_says_why() {
    let fix = fix();
    let mend = ["rust/a.rs".to_owned()];
    let asked = Cell::new(Vec::new());
    let made = |m: &[String]| {
        asked.set(m.to_vec());
        Some("de17a".to_owned())
    };
    let tail = "is kept at refs/l7r/fixup-ended/lane-9, not carried: hand-in-base is not staged - carry it onto staging by hand, then make file-staged";
    let kept = vec!["refs/l7r/fixup-ended/lane-9 c0ffee".to_owned()];
    let (said, refs) =
        recorded(|at| super::outside_carry_on(at.clone, at, &fix, "lane-9", &mend, made));
    assert_eq!(asked.take(), mend);
    assert!(said.ends_with(tail), "{said}");
    assert_eq!(refs, kept);
    let (said, refs) =
        recorded(|at| super::outside_carry_on(at.clone, at, &fix, "lane-9", &mend, none_made));
    let only = "mends only the ejected change's files - the commit kept at refs/l7r/fixup-ended/lane-9 holds the ejected change's mend (rust/a.rs)";
    assert!(said.contains(only), "{said}");
    assert_eq!(refs, kept);
    let (said, refs) =
        recorded(|at| super::outside_carry_on(at.clone, at, &fix, "lane-9", &[], none_made));
    assert!(said.ends_with(tail), "{said}");
    assert_eq!(refs, kept);
}

// 477 T29: a stopped carry whose repair entry cannot be written (here the lane's directory a file) is kept with the hand words and
// says why, its delta still kept at its ref; one never tried files nothing and keeps no delta. The entry filed: an integrate repair
// `why` `ended` whose attempt is the ref keeping the delta.
#[test]
fn a_stopped_carry_that_cannot_be_filed_keeps_the_hand_words() {
    let fix = fix();
    let common = l7r_gate_core::ci::fixtures::scratch("lane-end-carry-unfiled-common");
    std::fs::write(common.path().join("l7r-lane"), "not a directory").unwrap();
    let file = |id, why, tried| {
        recorded(|at| super::kept_or_filed(common.path(), at, &fix, "de17a", id, why, tried))
    };
    let (said, refs) = file("lane-9", "it stops", true);
    let hand = said.contains("carry it onto staging by hand")
        && said.contains("its repair could not be filed");
    assert!(hand, "{said}");
    assert_eq!(
        refs,
        [
            "refs/l7r/fixup-ended/lane-9 c0ffee",
            "refs/l7r/fixup-carry/lane-9 de17a"
        ]
    );
    let (said, refs) = file("lane-8", "dropped", false);
    let tail = "not carried: dropped - carry it onto staging by hand, then make file-staged";
    assert!(said.ends_with(tail), "{said}");
    assert_eq!(refs, ["refs/l7r/fixup-ended/lane-8 c0ffee"]);
    let entry = super::filing("de17a", "lane-9", "it stops");
    assert_eq!(entry.attempt, "refs/l7r/fixup-carry/lane-9");
    assert_eq!(entry.ejected, ["de17a"]);
    assert_eq!(entry.batch, "ended-lane-9");
    assert_eq!(entry.units, ["it stops"]);
    assert_eq!(
        entry.why,
        l7r_queue::builder_queue::repairs::staged::WHY_ENDED
    );
    assert_eq!(entry.kind, l7r_queue::builder_queue::repairs::INTEGRATE);
}

// `make lane-end`'s words of an ended batch's fix-up: none where none was asked, and where no `staged` setting lets it be carried,
// the commit kept and said.
#[test]
fn an_ended_batch_s_fix_up_is_said_and_one_never_asked_is_not() {
    let dir = l7r_base::tempdir::TempDir::new("lane-end-carried");
    assert_eq!(
        super::carried(dir.path(), &[], "lane-13", "ask:lane-13"),
        ""
    );
    let fix = fix();
    let (said, refs) = recorded(|at| super::carry(at.clone, at, &fix, "lane-13", "on a ruling"));
    let kept = "is kept at refs/l7r/fixup-ended/lane-13, not carried: hand-in-base is not staged";
    assert!(said.contains(kept), "{said}");
    assert_eq!(refs, ["refs/l7r/fixup-ended/lane-13 c0ffee"]);
}

// 465 T19 (lane-54's r94): a fix-up a run of the batch dropped, the batch having landed nothing, is kept at the batch's end and said,
// never carried. The batch's end read against a repository is `e2e`'s.
#[test]
fn a_dropped_fix_up_is_kept_at_its_batch_s_end_and_said() {
    let fix = Ended {
        dropped: true,
        ..fix()
    };
    // the road itself, a dropped fix-up's `Dropped`, is the road test's below
    let road = super::Road::Dropped;
    let (said, refs) =
        recorded(|at| super::taken(at.clone, at, &fix, ("lane-13", &asked(2)), road, || false));
    let words =
        "is kept at refs/l7r/fixup-ended/lane-13, not carried: a run of the batch dropped it";
    assert!(said.contains(words), "{said}");
    assert_eq!(refs, ["refs/l7r/fixup-ended/lane-13 c0ffee"]);
}

// THE ROAD OF AN ENDED BATCH'S FIX-UP (491 T11): a batch that landed nothing keeps a dropped one (465 T19), carries it but for the ejected
// files where it ejected (468 T123) and whole where it did not (468 T122), never reading the mend; one that landed keeps it where main
// lacks only the ejected files' mend (468 T111), else carries it (464 T175).
#[test]
fn an_ended_batch_s_fix_up_goes_by_what_landed_and_what_was_ejected() {
    use super::Road;
    let reads = Cell::new(0);
    let unread = || {
        reads.set(reads.get() + 1);
        None::<Vec<String>>
    };
    assert_eq!(super::road(false, true, true, unread), Road::Dropped);
    assert_eq!(super::road(false, true, false, unread), Road::Dropped);
    assert_eq!(super::road(false, false, true, unread), Road::Outside);
    let whole = super::road(false, false, false, unread);
    let how = "landed nothing and ejected nothing";
    assert!(matches!(whole, Road::Carry(h) if h.contains(how)));
    assert_eq!(reads.get(), 0);
    let mend = vec!["x.txt".to_owned()];
    let kept = super::road(true, false, true, || Some(mend.clone()));
    assert_eq!(kept, Road::Mend(mend));
    let landed = super::road(true, false, true, unread);
    let how = "its fix-up not on origin/main";
    assert!(matches!(landed, Road::Carry(h) if h.contains(how)));
    assert_eq!(reads.get(), 1);
}

// Each road's words, where no `staged` setting lets the fix-up be carried: kept, never said carried - a mend main lacks kept whole.
#[test]
fn each_road_s_words_name_the_fix_up_and_where_it_is_kept() {
    let fix = fix();
    let lines = asked(0);
    let take =
        |road| recorded(|at| super::taken(at.clone, at, &fix, ("lane-13", &lines), road, || false));
    let (said, refs) = take(super::Road::Carry("ended"));
    let head =
        said.starts_with("; its fix-up r34 (c0ffee) is kept at refs/l7r/fixup-ended/lane-13");
    assert!(head, "{said}");
    assert!(said.contains("hand-in-base is not staged"), "{said}");
    assert_eq!(refs, ["refs/l7r/fixup-ended/lane-13 c0ffee"]);
    let (said, refs) = take(super::Road::Mend(vec!["x.txt".to_owned()]));
    let named = said.contains("kept at refs/l7r/fixup-ended/lane-13");
    assert!(named, "{said}");
    let named = said.contains("the ejected change's mend (x.txt), no carry owed");
    assert!(named, "{said}");
    assert_eq!(refs, ["refs/l7r/fixup-ended/lane-13 c0ffee"]);
}

// 497 T48: a fix-up its own hand-in merged into `staging` is not carried there again, whichever road its batch ended by: no carry, the
// words say it stands there, and a fix-up another repair reads is still kept; one `staging` lacks is said nothing of here.
#[test]
fn a_fix_up_staging_holds_already_is_not_carried_again() {
    use super::Road;
    let fix = fix();
    let words = "its fix-up r34 (c0ffee) is on staging already, merged there by its hand-in (497 T48): no carry owed";
    let (said, refs) = recorded(|at| super::standing(at, &fix, None, true));
    assert_eq!(said, Some(format!("; {words}")));
    assert!(refs.is_empty());
    let (said, refs) = recorded(|at| super::standing(at, &fix, Some("lane-13"), false));
    assert_eq!((said, refs), (None, Vec::new()));
    for (road, keeps) in [
        (Road::Carry("ended"), false),
        (Road::Dropped, true),
        (Road::Outside, true),
    ] {
        let (said, refs) =
            recorded(|at| super::taken(at.clone, at, &fix, ("lane-13", &asked(0)), road, || true));
        assert!(said.contains(words), "{said}");
        let named = said.contains("refs/l7r/fixup-ended/lane-13");
        assert_eq!(named, keeps, "{said}");
        assert_eq!(refs.len(), usize::from(keeps));
    }
}

mod e2e;
mod put;
mod stands;
mod tasks;
