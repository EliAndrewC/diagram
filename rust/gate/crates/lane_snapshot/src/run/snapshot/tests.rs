// The snapshot batch's hold and its quiet rule on a bare directory's log: no git answers there.

use l7r_os::tempdir::TempDir;

use super::*;
use crate::run::bare::{bare, hand_ins, lane, lane_at, of, sha, strings, ID};

const D: &str = "0123456789abcdef";

fn change(task: &str) -> HandIn {
    HandIn {
        feature: "461".to_owned(),
        tasks: strings(&[task]),
        commit: format!("c-{task}"),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

fn held() -> Held {
    Held {
        rows: strings(&["held by T09"]),
        commands: strings(&["make land F=461 T=T09"]),
        changes: vec![change("T01"), change("T02")],
        attempt: "at".to_owned(),
    }
}

// Batch `id` over [`D`], every change of it held, ended at `at` in the directory's lane.
fn ended(dir: &TempDir, id: &str, at: f64, h: &Held) {
    let now = move || at;
    let l = lane_at(dir.path(), &now);
    l.append("batch", &json!({"batch": id, "mode": MODE, "snapshot": D}))
        .unwrap();
    ended_by_hold(&l, id, D, dir.path(), h, 1).unwrap();
}

// A hold on the batch's every change: ONE owed line a hold, its row asked again once the recheck is due, filed ONCE past the bound.
#[test]
fn a_hold_is_owed_once_rechecked_after_its_wait_and_filed_once_past_the_bound() {
    let dir = TempDir::new("lane-hold");
    let common = dir.path();
    std::fs::create_dir_all(common.join("specs/open/features/461-x")).unwrap();
    ended(&dir, "lane-1", 1000.0, &held());
    let hold = &of(common, "landed")[0]["hold"];
    assert_eq!(hold["held"], json!(["c-T01", "c-T02"]));
    assert_eq!(
        (&hold["since"], &hold["snapshot"]),
        (&json!(1000.0), &json!(D))
    );
    let owed = of(common, "owed");
    let line = owed[0]["line"].as_str().unwrap();
    assert!(line.contains("its first change, 461 T01"), "{line}");
    assert!(line.contains("(held by T09)") && line.contains("(make land F=461 T=T09)"));
    // the quiet rule: not asked again under the recheck's wait while develop stands there
    let lines = log::read(common);
    let asked = |at: f64, d: &str| quiet(&lane_at(common, &|| at), &lines, d);
    assert!(asked(1000.0 + HOLD_RECHECK_S - 1.0, D)
        .unwrap()
        .contains("a hold ended"));
    assert_eq!(asked(1000.0 + HOLD_RECHECK_S, D), None);
    assert_eq!(asked(1000.0, "another"), None);
    // the same hold at the bound: its landed line alone
    ended(&dir, "lane-2", 1000.0 + HOLD_WAIT_S, &held());
    assert_eq!(of(common, "owed").len(), 1);
    assert!(repairs::read(common).is_empty());
    // past it: one integrate entry, once
    ended(&dir, "lane-3", 1001.0 + HOLD_WAIT_S, &held());
    ended(&dir, "lane-4", 1002.0 + HOLD_WAIT_S, &held());
    let entries = repairs::read(common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    let e = &entries[0];
    assert_eq!(
        (&e["why"], &e["batch"]),
        (&json!(WHY_HOLD), &json!("hold-lane-1"))
    );
    assert_eq!(
        (&e["tasks"], &e["ejected"]),
        (&json!(["T01"]), &json!(["c-T01"]))
    );
    assert_eq!(e["units"], json!(["held by T09", "make land F=461 T=T09"]));
    assert_eq!(of(common, "owed").len(), 2);
    // another row is another hold
    let other = Held {
        rows: strings(&["held by T10"]),
        commands: Vec::new(),
        ..held()
    };
    ended(&dir, "lane-5", 1003.0 + HOLD_WAIT_S, &other);
    assert_eq!(of(common, "owed").len(), 3);
}

// A hold made before the gate keeps its rows in an attempt file of its own; one that cannot be written stops the step, naming it.
#[test]
fn a_pending_hold_writes_its_rows_to_a_file_of_its_own_or_names_the_one_it_cannot() {
    let waits = [(0, "461 T01: tick held".to_owned())];
    let dir = TempDir::new("lane-pending-hold");
    let l = lane(dir.path());
    for k in 1..=2 {
        let h = pre_gate_hold(&l, "lane-1", &waits, "pending", Vec::new()).unwrap();
        assert!(h.attempt.ends_with(&format!("lane-1.pending-{k}.log")));
        let text = std::fs::read_to_string(&h.attempt).unwrap();
        assert_eq!(text, "461 T01: tick held\n");
        assert_eq!((h.rows.len(), h.commands.len()), (1, 0));
    }
    let bare = TempDir::new("lane-pending-unwritable");
    let at = bare.path().join(log::DIR).join(crate::ask::ATTEMPTS);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, "").unwrap();
    let err = pre_gate_hold(&lane(bare.path()), "lane-1", &waits, "pending", Vec::new())
        .err()
        .unwrap();
    assert!(err.contains("lane-1.pending-1.log"), "{err}");
    // a claims hold's file is its own kind's, its commands the claims round's
    let cmds = vec!["make claims-triage".to_owned()];
    let h = pre_gate_hold(&l, "lane-1", &waits, "claims", cmds.clone()).unwrap();
    assert!(h.attempt.ends_with("lane-1.claims-1.log"), "{}", h.attempt);
    assert_eq!(h.commands, cmds);
}

// Before the gate a tick a fix pending elsewhere holds is held first, with no command; a candidate with neither a pending fix nor
// an engine owing a claim holds nothing.
#[test]
fn before_the_gate_a_pending_fix_holds_first_and_nothing_holds_where_neither_does() {
    let dir = TempDir::new("lane-before-gate");
    let l = lane(dir.path());
    let tree = TempDir::new("lane-before-gate-tree");
    let h = change("T01");
    assert!(before_gate(&l, "lane-1", tree.path(), &[&h])
        .unwrap()
        .is_none());
    let put = |p: &str, text: &str| {
        let at = tree.path().join(p);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    let ruling = serde_json::json!({"trigger": "ask:x", "fix": "open", "tooling_fix": "the fix"});
    let row = serde_json::json!({"fix_of": "ask:x", "status": "pending", "note": "n", "test": "t", "task": "462 T02"});
    put(
        "specs/open/features/461-x/arbiter.jsonl",
        &format!("{ruling}\n{row}\n"),
    );
    l7r_gate_core::ci::fixtures::tasks(tree.path(), "specs/open/features/461-x", &["T01 one"]);
    let (at, held) = before_gate(&l, "lane-1", tree.path(), &[&h])
        .unwrap()
        .unwrap();
    assert_eq!(at, vec![0]);
    assert!(
        held.attempt.ends_with("lane-1.pending-1.log"),
        "{}",
        held.attempt
    );
    assert!(held.commands.is_empty());
}

fn commits(of: &[HandIn]) -> Vec<&str> {
    of.iter().map(|h| h.commit.as_str()).collect()
}

// The held changes leave the batch first and those built on them after, whatever their order, beside an earlier hold's; the last
// hold's rows stand.
#[test]
fn the_held_changes_are_folded_first_and_those_built_on_them_after() {
    let mut todo: Vec<HandIn> = ["T03", "T04", "T05", "T06"].map(change).to_vec();
    let mut hold = None;
    let new = |row: &str| Held {
        rows: strings(&[row]),
        changes: Vec::new(),
        ..held()
    };
    let (stopped, built) = (strings(&["c-T05"]), strings(&["c-T03"]));
    left_out(&mut todo, &mut hold, &stopped, &built, new("one"));
    assert_eq!(commits(&todo), ["c-T04", "c-T06"]);
    assert_eq!(commits(&hold.as_ref().unwrap().changes), ["c-T05", "c-T03"]);
    left_out(&mut todo, &mut hold, &strings(&["c-T06"]), &[], new("two"));
    let hold = hold.unwrap();
    assert_eq!(commits(&hold.changes), ["c-T05", "c-T03", "c-T06"]);
    assert_eq!(
        (hold.rows, commits(&todo)),
        (strings(&["two"]), vec!["c-T04"])
    );
}

// No batch forms where develop neither holds main nor merges clean with it and `staging` holds it or a taking is open; nothing past
// the reading that settles it is asked.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.one_conflict_one_repair.
#[test]
fn a_taking_is_in_flight_only_where_develop_conflicts_with_a_main_taken_or_being_taken() {
    let asks = std::cell::Cell::new(0);
    let unread = || {
        asks.set(asks.get() + 1);
        false
    };
    assert!(!in_flight(true, unread, unread, unread));
    assert!(!in_flight(false, || true, unread, unread));
    assert!(in_flight(false, || false, || true, unread));
    assert_eq!(asks.get(), 0);
    assert!(in_flight(false, || false, || false, || true));
    assert!(!in_flight(false, || false, || false, unread));
    assert_eq!(asks.get(), 1);
}

// An `integrate` repair keyed by main's tip `main`, as a taking's conflict files it and as a red base does: its id.
fn over_main(common: &Path, main: &str, batch: &str) -> String {
    let entry = repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: batch.to_owned(),
        why: "main".to_owned(),
        units: strings(&["a.txt"]),
        attempt: String::new(),
    };
    let r = repairs::file(common, "2026-12-09T14:35:33Z", &entry).unwrap();
    if !main.is_empty() {
        let took = json!({"main": main, "conflict": ["a.txt"], "repair": r});
        log::append(common, "2026-12-09T14:35:33Z", "take-main", &took).unwrap();
    }
    r
}

// A red base's repair open holds the step while main stands there, one it answered no more. A taking's of the same key does not
// hold it as a red base, but is a taking in flight whichever tip of main it took.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.one_conflict_one_repair.
#[test]
fn a_red_base_s_open_repair_holds_the_step_and_a_taking_s_is_a_taking() {
    let dir = TempDir::new("lane-main-waits");
    let common = dir.path();
    let r = over_main(common, "", "main-feed");
    let why = main_waits(common, D, "feed").unwrap();
    let named = why.contains(&format!("repair {r} on origin/main feed is open"));
    assert!(named, "{why}");
    assert_eq!(main_waits(common, D, "beef"), None);
    assert!(!taking(common));
    let dir = TempDir::new("lane-main-taking");
    let common = dir.path();
    let r = over_main(common, "feed", "main-feed");
    assert_eq!(main_waits(common, D, "feed"), None);
    assert!(taking(common));
    let moot = json!({"utc": "2026-12-09T15:00:00Z", "event": "moot", "repair_of": r});
    std::fs::write(common.join(l7r_text::names::POOL_LOG), format!("{moot}\n")).unwrap();
    assert!(!taking(common));
}

// A develop found not to merge clean with main waits while both tips stand, its repair answered or not.
#[test]
fn an_unmerged_snapshot_waits_until_either_tip_moves() {
    let dir = TempDir::new("lane-main-unmerged");
    let common = dir.path();
    over_main(common, "", &red::unmerged_key(D, "feed"));
    let why = main_waits(common, D, "feed").unwrap();
    let named = why.contains("does not merge clean with origin/main feed");
    assert!(named, "{why}");
    assert_eq!(main_waits(common, D, "beef"), None);
    assert_eq!(main_waits(common, "another", "feed"), None);
}

// A red `staging`'s tip no longer has holds the step at the tip it froze, and says so.
#[test]
fn a_green_re_check_holds_the_step_until_develop_moves() {
    let dir = TempDir::new("lane-quiet-recheck");
    let lines = [json!({"event": recheck::EVENT, "code": 0, "frozen": D})];
    let l = lane(dir.path());
    let why = quiet(&l, &lines, D).unwrap();
    assert!(why.starts_with("a re-check ended the batch"), "{why}");
    assert_eq!(quiet(&l, &lines, "another"), None);
}

// The fix-up a rebuilt candidate could not take is dropped on the log once, and one it took is left.
#[test]
fn a_fix_up_the_rebuilt_candidate_could_not_take_is_dropped_on_the_log() {
    let t = TempDir::new("lane-drop-fixup");
    let l = lane(t.path());
    let mut fix = fixup::Fix {
        spent: true,
        waiting: false,
        commit: Some("c0ffee".to_owned()),
    };
    drop_fixup(&l, "lane-1", &mut fix, false).unwrap();
    assert!(fix.commit.is_some() && of(t.path(), "fixed").is_empty());
    drop_fixup(&l, "lane-1", &mut fix, true).unwrap();
    assert_eq!(fix.commit, None);
    let lines = of(t.path(), "fixed");
    assert_eq!((lines.len(), &lines[0]["commit"]), (1, &json!("c0ffee")));
}

// The switch's lane side: under the staged setting a hand-in made at `origin` (or before its base was written) lands as an `origin`
// batch and one made onto `staging` or at `develop` waits for develop's snapshot; switched back to `origin`, every waiting hand-in
// is the lane's, those made onto `staging` too. The switch's record and grounds are `lane_tier`'s (`tiers/switch/tests.rs`), the
// hand-in's base the hand-in's own.
#[test]
fn under_the_staged_setting_only_origin_s_hand_ins_are_the_lane_s_and_at_origin_every_one_is() {
    let all = vec![change("T01"), change("T02"), change("T03"), change("T04")];
    let bases: BTreeMap<String, String> =
        [("c-T01", "origin"), ("c-T02", "staged"), ("c-T03", "start")]
            .into_iter()
            .map(|(c, b)| (c.to_owned(), b.to_owned()))
            .collect();
    let commits = |hs: Vec<HandIn>| hs.into_iter().map(|h| h.commit).collect::<Vec<_>>();
    assert_eq!(commits(at_origin(true, &all, &bases)), ["c-T01", "c-T04"]);
    assert_eq!(
        commits(at_origin(false, &all, &bases)),
        ["c-T01", "c-T02", "c-T03", "c-T04"]
    );
}

// Each hand-in's base as its `done` line names it, none where it names none.
#[test]
fn a_hand_in_s_base_is_its_done_line_s() {
    let t = TempDir::new("lane-snapshot-bases");
    let pool = t.path().join(l7r_text::names::POOL_LOG);
    let lines = [
        r#"{"event": "done", "handed_in": true, "commit": "c-T01", "base": "staged"}"#,
        r#"{"event": "done", "handed_in": true, "commit": "c-T02"}"#,
        r#"{"event": "done", "handed_in": false, "commit": "c-T03", "base": "staged"}"#,
        r#"{"event": "brief", "handed_in": true, "commit": "c-T04", "base": "staged"}"#,
    ];
    std::fs::write(&pool, lines.join("\n") + "\n").unwrap();
    let read = bases(t.path());
    assert_eq!(read.get("c-T01").map(String::as_str), Some("staged"));
    assert_eq!(read.get("c-T02").map(String::as_str), Some(""));
    assert!(!read.contains_key("c-T03") && !read.contains_key("c-T04"));
}

// The snapshot's changes are the hand-ins its chain holds, in the chain's order and not the log's. Left out are one that main holds,
// one ejected, one a later hand-in of its task superseded, and one that is not in the chain.
#[test]
fn a_snapshot_s_changes_are_the_chain_s_hand_ins_less_those_landed_ejected_or_superseded() {
    // `b` is T02's first hand-in and `f` its second
    let mut all = hand_ins("abcde");
    let mut again = hand_ins("ab").remove(1);
    again.commit = sha("f");
    again.at = "2026-11-28T00:00:09Z".to_owned();
    all.push(again);
    // `x` is a filing, no hand-in's; `e` is not in the chain
    let chain = ["d", "x", "f", "c", "b", "a"].map(sha);
    let on_main = [sha("c")].into();
    let of = |lane: &[Value]| -> Vec<String> {
        let changes = in_chain(&chain, &all, &all, &on_main, lane);
        changes.into_iter().map(|h| h.commit).collect()
    };
    assert_eq!(of(&[]), [sha("d"), sha("f"), sha("a")]);
    let eject = json!({"event": "eject", "change": sha("d"), "repair": "r1"});
    assert_eq!(of(&[eject]), [sha("f"), sha("a")]);
}

// The first thing that bars a batch declines it, and nothing past it is asked: a runner behind its tree's tool forms none, the last
// row's check unasked. With no bar the batch forms.
#[test]
fn a_batch_is_barred_by_the_first_thing_that_bars_it_and_no_later_one_is_asked() {
    let asks = std::cell::RefCell::new(Vec::new());
    let walk = |at: &str| {
        let bars = |name: &'static str| {
            asks.borrow_mut().push(name);
            name == at
        };
        let why = |name: &'static str| bars(name).then(|| name.to_owned());
        let got = barred(Bars {
            quiet: || why("quiet"),
            taking: || Ok(why("taking")),
            outrun: || Ok(bars("outrun")),
            answered: || Ok(why("answered")),
        });
        (got.unwrap(), asks.take())
    };
    let every = ["quiet", "taking", "outrun", "answered"];
    let moved = crate::run::MOVED;
    for (n, says) in ["quiet", "taking", moved, "answered"].iter().enumerate() {
        let want = (Some((*says).to_owned()), every[..=n].to_vec());
        assert_eq!(walk(every[n]), want);
    }
    assert_eq!(walk("nothing"), (None, every.to_vec()));
}

// A batch taken up again runs the tip it froze, whatever `develop` holds by now: a new snapshot would void the review it waited for.
// A change that tip lacks, or that no hand-in names, is passed over.
#[test]
fn a_resumed_batch_runs_the_snapshot_it_froze_and_the_changes_that_tip_holds() {
    let b = bare("lane-snapshot-taken-up");
    b.append(
        "batch",
        &json!({"batch": ID, "mode": MODE, "snapshot": "d1", "changes": [sha("a"), sha("b")]}),
    );
    let taken = || {
        let batch = log::batches(&b.lines()).pop().unwrap();
        let left = [sha("b"), sha("a"), sha("c"), sha("f")];
        // the frozen tips hold all but `c`, a later hand-in
        taken_up(&batch, &left, &hand_ins("abc"), |d, c| {
            d != "d3" && c != sha("c")
        })
    };
    let (d, changes) = taken();
    let commits: Vec<String> = changes.into_iter().map(|h| h.commit).collect();
    assert_eq!((d.as_str(), commits), ("d1", vec![sha("b"), sha("a")]));
    // an older log's later `snapshot` line of its own names the tip it last froze
    b.append("snapshot", &json!({"batch": ID, "snapshot": "d2"}));
    b.append("run", &json!({"batch": ID, "snapshot": "d3"}));
    assert_eq!(taken().0, "d2");
}

// An integrate repair's staged commit in the span is the review's to read, in the chain's order. One handed in is a change of the
// batch, one kept elsewhere or answering no repair is neither, and with no repair on the log the chain is never walked.
#[test]
fn an_integrate_repair_s_commit_in_the_span_is_review_only_and_no_other_is() {
    let done = |c: &str, more: Value| {
        let mut line = json!({"event": "done", "base": "staged", "repair_of": "r9", "commit": c});
        for (k, v) in more.as_object().unwrap() {
            line[k] = v.clone();
        }
        line
    };
    let pool = [
        done("second", json!({})),
        done("first", json!({})),
        done("off-the-span", json!({})),
        done("handed-in", json!({"handed_in": true})),
        done("at-origin", json!({"base": "origin"})),
        done("no-repair", json!({"repair_of": null})),
        done("moot", json!({"event": "moot"})),
    ];
    let span = [
        "first",
        "handed-in",
        "at-origin",
        "no-repair",
        "moot",
        "second",
    ];
    assert_eq!(repairs_in(&pool, || strings(&span)), ["first", "second"]);
    let walked = || unreachable!("no repair's commit to look for");
    assert!(repairs_in(&pool[3..], walked).is_empty());
}

// A dropped fix-up is voided: its check had answered the finding, which reads red again with the fix gone, the fix-up still spent.
#[test]
fn a_fix_up_a_hold_out_drops_is_voided_and_its_finding_is_red_again() {
    use l7r_gate_reviews::reviews::tier_review::{self, State};
    let b = bare("lane-snapshot-voided");
    let l = b.lane();
    let (change, fixed) = (sha("a"), sha("f"));
    let lines = [
        json!({"event": "finding", "batch": ID, "id": "f1", "commit": change, "class": "scope"}),
        json!({"event": "reviewed", "batch": ID}),
        json!({"event": "fixed", "batch": ID, "commit": fixed, "ids": ["f1"], "checked": true}),
    ];
    let text: String = lines.iter().map(|x| format!("{x}\n")).collect();
    let at = tier_review::path(&b.common);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
    let state = || tier_review::state(&tier_review::read(&b.common), ID);
    assert_eq!(state(), State::Green);
    let mut fix = fixup::Fix {
        spent: true,
        waiting: false,
        commit: Some(fixed.clone()),
    };
    drop_fixup(&l, ID, &mut fix, true).unwrap();
    assert!(matches!(state(), State::Red(open) if open[0].0 == "f1"));
    assert!(fix.spent && fix.commit.is_none());
}

// The call for a push that failed again files its one repair, over the batch's changes.
#[test]
fn a_push_that_failed_again_is_filed_as_one_repair_of_the_batch_s_changes() {
    let b = bare("lane-rounds-push");
    let l = b.lane();
    let mut r = Rounds::new(&hand_ins("ab"), 2, 1);
    let mut on = On {
        l: &l,
        id: ID,
        d: D,
        tree: b.tree.clone(),
        fix: fixup::Fix::read(&l, ID),
    };
    let call = Do::PushFailed("rejected".to_owned(), "at".to_owned());
    let Got::PushFiled(line) = act(&mut on, &mut r, call).unwrap() else {
        panic!("the repair's line")
    };
    assert!(line.contains("its push failed twice (rejected)"), "{line}");
    let entries = b.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["tasks"], json!(["T01", "T02"]));
}

// A batch the same files refused again ends on its `landed` line alone, the session told nothing more.
#[test]
fn a_batch_the_same_files_refuse_again_ends_saying_nothing() {
    let b = bare("lane-quiet-end");
    b.append("batch", &json!({"batch": ID, "mode": MODE, "snapshot": D}));
    let of = hand_ins("a");
    let r = Rounds::new(&of, 1, 0);
    super::ended(&b.lane(), (ID, D, &b.tree), &of, r, Fin::Unowned(None)).unwrap();
    assert_eq!(b.events(), ["batch", "landed"]);
    assert_eq!(b.lines()[1]["landed"], json!([]));
}

// A resume of a batch of develop's own code takes the road of one: it stops where that road does, no change of its own looked for.
#[test]
fn a_batch_formed_alone_is_taken_up_as_one() {
    let b = bare("lane-again-alone");
    b.append(
        "batch",
        &json!({"batch": ID, "mode": MODE, "snapshot": D, "changes": [], ALONE: true}),
    );
    let batch = log::batches(&b.lines()).pop().unwrap();
    let l = b.lane();
    assert_eq!(again(&l, &batch, &[]), alone::run(&l, ID, D));
}
