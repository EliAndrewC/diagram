// The builders' queue (feature 451 T313, T395, T297): a line read or refused by its number, each state computed, the overlap by path
// prefix and crate, a bundle, `alone` both ways, `waits=session`, the next entry and the idle rule. The clone-read cases from the
// idle rule across queues on are in `tests/reads.rs`; a wait on a task handed in but not landed, in `tests/unlanded.rs`.

use std::path::{Path, PathBuf};

use super::*;
use l7r_base::names::POOL_LOG;
use l7r_base::tempdir::TempDir;

fn tree(path: &str, feature: &str, tasks: &[&str]) -> Tree {
    Tree {
        tree: PathBuf::from(path),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    }
}

fn set(tasks: &[&str]) -> BTreeSet<String> {
    tasks.iter().map(|t| (*t).to_owned()).collect()
}

fn facts_of(
    ticked: &[&str],
    held: Vec<Tree>,
    dones: &[(&str, usize)],
    uncarried: &[&str],
) -> Facts {
    Facts {
        key: "451".to_owned(),
        ticked: set(ticked),
        promoted: set(ticked), // off `staged` a wait reads the one record (486 T04)
        held,
        dones: dones.iter().map(|(t, n)| ((*t).to_owned(), *n)).collect(),
        uncarried: set(uncarried),
        ..Facts::default()
    }
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(ran.status.success(), "{args:?}");
}

const QUEUE: &str = "# the queue\n\nT1 fix crates=rust/guard files=- note=the first, with files=none\nT2,T3 build-half jobs=2 crates=rust/gate/crates/task/ files=Makefile,docs/guards.md waits=T1,GM,alone\nT4\tmeasurement measures=4 load=1 files=-\n";

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_line_is_read_field_by_field_and_written_back_as_it_was_read() {
    let q = parse(QUEUE).unwrap();
    assert_eq!(q.len(), 3);
    assert_eq!(
        (q[0].line, q[0].name(), q[0].kind.as_str()),
        (3, "T1".to_owned(), "fix")
    );
    assert_eq!(q[0].crates, vec!["rust/guard"]);
    assert!(q[0].files.is_empty() && q[0].waits.is_empty() && !q[0].gm && !q[0].alone);
    assert_eq!(q[0].note, "the first, with files=none");
    assert_eq!(q[1].tasks, vec!["T2", "T3"]);
    assert_eq!(q[1].crates, vec!["rust/gate/crates/task"]);
    assert_eq!(q[1].files, vec!["Makefile", "docs/guards.md"]);
    assert_eq!(
        (q[1].waits.clone(), q[1].gm, q[1].alone),
        (vec!["T1".to_owned()], true, true)
    );
    assert_eq!(
        (q[2].measures.as_str(), q[2].load, q[2].line),
        ("4", true, 5)
    );
    // each line written back reads as the same entry
    for e in &q {
        let again = parse(&e.text()).unwrap();
        assert_eq!(
            Entry {
                line: e.line,
                ..again[0].clone()
            },
            *e
        );
    }
    assert_eq!(
        q[0].text(),
        "T1 fix crates=rust/guard files=- note=the first, with files=none"
    );
    assert_eq!(
        q[1].text(),
        "T2,T3 build-half jobs=2 crates=rust/gate/crates/task files=Makefile,docs/guards.md waits=T1,GM,alone"
    );
    assert_eq!(
        q[2].text(),
        "T4 measurement measures=4 load=1 crates=- files=-"
    );
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn an_entry_s_procedure_is_read_and_written_back_and_a_bad_name_refused() {
    // 485 T02: the procedure its task's line names, copied by make queue-add
    let line =
        "T7 fix crates=- files=docs/a.md procedure=process-decision-conversion waits=T1 note=x";
    let q = parse(line).unwrap();
    assert_eq!(q[0].procedure, "process-decision-conversion");
    assert_eq!(q[0].text(), line);
    let refused = parse("T7 fix files=- procedure=Big").unwrap_err();
    assert!(refused.contains("`procedure=Big` is no field of an entry"));
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn an_entry_s_command_is_the_brief_it_asks_for() {
    let q = parse(QUEUE).unwrap();
    assert_eq!(
        q[0].command("451"),
        "make builder-brief T=T1 F=451 KIND=fix CRATE=\"rust/guard\" ENTRY=1"
    );
    assert_eq!(
        q[1].command("451"),
        "make builder-brief T=T2,T3 F=451 KIND=build-half JOBS=2 CRATE=\"rust/gate/crates/task\" ENTRY=1"
    );
    assert_eq!(
        q[2].command("9"),
        "make builder-brief T=T4 F=9 KIND=measurement MEASURES=4 LOAD=1 ENTRY=1"
    );
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_malformed_line_is_an_error_naming_the_line() {
    let bad = [
        ("T1 fix", "2 field(s) found, at least 3 expected"),
        ("T1", "1 field(s) found"),
        ("task1 fix files=-", "`task1` is no task or bundle"),
        ("T fix files=-", "`T` is no task or bundle"),
        (", fix files=-", "`,` is no task or bundle"),
        (
            "T1 repair files=-",
            "`repair` is no kind (fix, measurement, build-half, closing-half)",
        ),
        ("T1 fix files", "`files` is no key=value field"),
        ("T1 fix files=- files=a", "`files=` is given twice"),
        ("T1 fix files=- jobs=4", "`jobs=4` is no field of an entry"),
        (
            "T1 fix files=- measures=many",
            "`measures=many` is no field",
        ),
        ("T1 fix files=- load=yes", "`load=yes` is no field"),
        (
            "T1 fix files=- waits=T2,soon",
            "`waits=T2,soon` is no field",
        ),
        ("T1 fix files=- after=T2", "`after=T2` is no field"),
        ("T1 fix jobs=1", "names neither crates= nor files="),
        ("T1 measurement files=-", "a measurement names measures="),
    ];
    for (line, why) in bad {
        let said = parse(&format!("# head\n{line}\n")).unwrap_err();
        assert!(said.starts_with("queue.txt line 2: "), "{said}");
        assert!(said.contains(why), "{line}: {said}");
        assert!(said.ends_with(line), "{said}");
    }
    // every bad line is named, not the first alone
    let two = parse("T1 fix\nT2 fix files=-\nT3 mend files=-\n").unwrap_err();
    assert_eq!(two.lines().count(), 2);
    assert!(two.contains("line 1: ") && two.contains("line 3: "));
}

// A TASK THE COORDINATING SESSION RUNS ITSELF (470 T72; 463 T139's pause and drain and T140's cutover, plan D7: every pool tree
// free): `waits=session` holds it whatever lands - never READY to `make builder-next`, its wait named as the session's - and is
// written back as read.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_session_entry_waits_on_the_session_whatever_lands() {
    let q =
        parse("T1 fix files=a waits=session\nT2 fix files=b waits=T1,session\nT3 fix files=c\n")
            .unwrap();
    assert!(q[0].session && q[0].waits.is_empty() && !q[0].gm);
    assert_eq!(q[1].text(), "T2 fix crates=- files=b waits=T1,session");
    let s = states(&q, &facts_of(&[], Vec::new(), &[], &[]));
    let theirs = State::Waiting(SESSION.to_owned());
    assert_eq!((&s[0], &s[2]), (&theirs, &State::Ready));
    assert_eq!(s[1], State::Waiting(format!("T1, {SESSION}")));
    // T1 landed: T2 still the session's; the next is T3, never T1 or T2
    let s = states(&q, &facts_of(&["T1"], Vec::new(), &[], &[]));
    assert_eq!(s[1], theirs);
    let f = facts_of(&[], Vec::new(), &[], &[]);
    let n = next(&q[..2], &states(&q[..2], &f), &f);
    assert!(n.pick.is_none(), "{n:?}");
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn two_entries_overlap_by_crate_and_by_path_prefix() {
    let q = parse("T1 fix crates=rust/guard files=Makefile\nT2 fix files=rust/guard/src/lib.rs\nT3 fix crates=rust/guardian files=docs/\nT4 fix files=docs/guards.md,Makefile\nT5 measurement measures=1 files=-\n").unwrap();
    // a crate holds the files under it, either way round, and the shorter path is the one named
    assert_eq!(overlap(&q[0], &q[1]), Some("rust/guard".to_owned()));
    assert_eq!(overlap(&q[1], &q[0]), Some("rust/guard".to_owned()));
    // a name that only opens with another's is no prefix
    assert_eq!(overlap(&q[0], &q[2]), None);
    assert_eq!(overlap(&q[1], &q[2]), None);
    // the same file, and a directory's prefix
    assert_eq!(overlap(&q[0], &q[3]), Some("Makefile".to_owned()));
    assert_eq!(overlap(&q[3], &q[2]), Some("docs".to_owned()));
    // no files, no overlap
    assert_eq!(overlap(&q[4], &q[0]), None);
    assert_eq!(overlap(&q[0], &q[4]), None);
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn each_state_is_computed() {
    let q = parse("T1 fix files=a\nT2 fix files=b\nT3 fix files=c waits=T1,T2\nT4 fix files=d waits=GM\nT5 fix files=e waits=T4\nT6,T7 fix files=f\nT8 fix files=g waits=T9\nT10 fix files=h waits=T11\n").unwrap();
    let held = vec![tree("/p/t1", "451", &["T2"]), tree("/p/t2", "9", &["T3"])];
    let f = facts_of(&["T1", "T6"], held, &[("T9", 1), ("T11", 1)], &["T11"]);
    let s = states(&q, &f);
    assert_eq!(s[0], State::Landed);
    assert_eq!(s[1], State::InFlight(PathBuf::from("/p/t1")));
    // a wait ends at its task's tick; another feature's tree holding the same id is not this task's
    assert_eq!(s[2], State::Waiting("T2".to_owned()));
    assert_eq!(s[3], State::Waiting("the GM".to_owned()));
    assert_eq!(s[4], State::Waiting("T4".to_owned()));
    // a bundle is landed only when each of its tasks is
    assert_eq!(s[5], State::Ready);
    // a wait also ends when its task's done commit is carried, and not before
    assert_eq!(s[6], State::Ready);
    assert_eq!(s[7], State::Waiting("T11".to_owned()));
    let all = states(
        &q,
        &facts_of(&["T1", "T2", "T6", "T7"], Vec::new(), &[], &[]),
    );
    assert_eq!((&all[2], &all[5]), (&State::Ready, &State::Landed));
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_task_just_done_and_the_two_halves_of_one_task_are_never_ready_too_soon() {
    let q = parse("T1 build-half files=a\nT1 closing-half files=a\nT2 fix files=b\n").unwrap();
    let t1 = || vec![tree("/p/t1", "451", &["T1"])];
    // the build half in flight: the closing half waits on the entry before it, though the tree is held for its task
    let s = states(&q, &facts_of(&[], t1(), &[], &[]));
    assert_eq!(s[0], State::InFlight(PathBuf::from("/p/t1")));
    assert_eq!(
        s[1],
        State::Waiting("T1's earlier entry, line 1".to_owned())
    );
    // neither handed out: the same
    let s = states(&q, &facts_of(&[], Vec::new(), &[], &[]));
    assert_eq!(
        (&s[0], &s[1]),
        (
            &State::Ready,
            &State::Waiting("T1's earlier entry, line 1".to_owned())
        )
    );
    // the build half done, its commit not carried: built, and the closing half READY - its handout builds on that commit (461 T09,
    // T48), so its own task's carry no longer holds it
    let s = states(&q, &facts_of(&[], Vec::new(), &[("T1", 1)], &["T1"]));
    assert_eq!(
        (&s[0], &s[1]),
        (
            &State::Built("the carry of T1's done commit owed".to_owned()),
            &State::Ready
        )
    );
    // a later entry that waits= on T1 still waits for that carry: only its own task's handout builds on the commit
    let w =
        parse("T1 build-half files=a\nT1 closing-half files=a\nT2 fix files=b waits=T1\n").unwrap();
    let s = states(&w, &facts_of(&[], Vec::new(), &[("T1", 1)], &["T1"]));
    assert_eq!(
        (&s[1], &s[2]),
        (&State::Ready, &State::Waiting("T1".to_owned()))
    );
    // carried: the closing half is ready, then in flight, then built
    let s = states(&q, &facts_of(&[], Vec::new(), &[("T1", 1)], &[]));
    assert_eq!(
        (&s[0], &s[1]),
        (
            &State::Built("carried, its landing owed".to_owned()),
            &State::Ready
        )
    );
    let s = states(&q, &facts_of(&[], t1(), &[("T1", 1)], &[]));
    assert_eq!(s[1], State::InFlight(PathBuf::from("/p/t1")));
    let s = states(&q, &facts_of(&[], Vec::new(), &[("T1", 2)], &["T1"]));
    assert_eq!(
        s[1],
        State::Built("the carry of T1's done commit owed".to_owned())
    );
    // a task with one entry, just done: built, never ready again while its box is open
    let s = states(&q, &facts_of(&[], Vec::new(), &[("T2", 1)], &[]));
    assert_eq!(s[2], State::Built("carried, its landing owed".to_owned()));
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn the_next_entry_is_the_first_ready_one_overlapping_nothing_in_flight() {
    let q = parse("T1 fix crates=rust/guard\nT2 fix files=rust/guard/src/lib.rs\nT3 fix files=docs/a.md waits=alone\nT4 fix files=docs/b.md\n").unwrap();
    let f = facts_of(
        &[],
        vec![tree("/p/t1", "451", &["T1"]), tree("/p/t2", "9", &["T7"])],
        &[],
        &[],
    );
    let n = next(&q, &states(&q, &f), &f);
    assert_eq!(n.pick, Some(3));
    assert_eq!(
        n.skipped,
        vec![
            (1, "it overlaps T1 in flight at rust/guard".to_owned()),
            (2, "it runs alone, and 2 tree(s) are held".to_owned()),
        ]
    );
    // a held tree whose task the queue does not list is named: its files are unknown
    assert_eq!(n.unchecked, vec!["9 T7".to_owned()]);
    assert_eq!(n.none, "");
    // nothing held: the first entry
    let f = facts_of(&[], Vec::new(), &[], &[]);
    let n = next(&q, &states(&q, &f), &f);
    assert_eq!(
        (n.pick, n.skipped.len(), n.unchecked.len()),
        (Some(0), 0, 0)
    );
    // an alone entry is taken when nothing is held
    let f = facts_of(&["T1", "T2"], Vec::new(), &[], &[]);
    assert_eq!(next(&q, &states(&q, &f), &f).pick, Some(2));
}

// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_alone_task_in_flight_holds_every_other_back_and_no_ready_entry_says_why() {
    let q = parse("T1 fix files=a waits=alone\nT2 fix files=b\nT3 fix files=c waits=GM\n").unwrap();
    let f = facts_of(&[], vec![tree("/p/t1", "451", &["T1"])], &[], &[]);
    let n = next(&q, &states(&q, &f), &f);
    assert_eq!(n.pick, None);
    assert_eq!(n.skipped, vec![(1, "T1 runs alone".to_owned())]);
    assert_eq!(n.none, "every READY entry is held back by a task in flight");
    // every open entry waiting
    let f = facts_of(&["T1", "T2"], Vec::new(), &[], &[]);
    let n = next(&q, &states(&q, &f), &f);
    assert_eq!(
        (n.pick, n.none.as_str()),
        (None, "every open entry waits: T3 on the GM")
    );
    // nothing open
    let f = facts_of(&["T1", "T2", "T3"], Vec::new(), &[], &[]);
    let n = next(&q, &states(&q, &f), &f);
    assert_eq!(
        n.none,
        "the queue is empty: each entry is landed, built or in flight"
    );
    assert_eq!(
        next(&[], &[], &f).none,
        "the queue is empty: each entry is landed, built or in flight"
    );
}

// A checkout with a queue, a pool of two trees under its `.worktrees/` and a done commit kept under its ref.
fn world(tag: &str, queue: &str, pool: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("builder-queue-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [x] T1 landed\n  - [X] T2 landed, indented\n- [ ] T3 open\nT4 no box\n- [x]\n",
    );
    put(&clone.join("specs/451-x/queue.txt"), queue);
    put(
        &clone.join("specs/9-none/tasks.md"),
        "- [ ] T1 no queue here\n",
    );
    let done = clone.join("specs/451-x/tasks-done.md");
    put(&done, "- [x] T9 archived by its tick\n");
    std::fs::create_dir_all(clone.join(".worktrees/b1")).unwrap();
    let pool = pool.replace("<C>", &clone.to_string_lossy());
    put(&clone.join(".git/builder-pool.json"), &pool);
    (dir, clone)
}

const POOL: &str = r#"{"trees": [{"tree": "<C>/.worktrees/b0", "feature": "451", "tasks": ["T5"], "since": ""}, {"tree": "<C>/.worktrees/b1", "feature": "", "tasks": [], "since": ""}]}"#;

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn the_facts_are_read_from_the_clone() {
    let (_dir, clone) = world("facts", "T3 fix files=a\n", POOL);
    let common = clone.join(".git");
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&clone, &["update-ref", "refs/l7r/done/451-T6", "HEAD"]);
    git(&clone, &["update-ref", "refs/l7r/done/9-T8", "HEAD"]);
    put(
        &common.join(POOL_LOG),
        "{\"event\":\"take\",\"detail\":\"451 T6\"}\nnot json\n{\"event\":\"done\",\"detail\":\"451 T6,T7\"}\n{\"event\":\"done\",\"detail\":\"451 T6\"}\n{\"event\":\"done\",\"detail\":\"9 T8\"}\n{\"event\":\"done\"}\n",
    );
    let trees = l7r_base::builder_pool::read(&common);
    let f = facts(&clone, &common, &clone.join("specs/451-x"), &trees);
    assert_eq!(f.key, "451");
    // a box the tick archived is ticked too
    assert_eq!(f.ticked, set(&["T1", "T2", "T9"]));
    assert_eq!(f.held.len(), 1);
    assert_eq!(f.held[0].tasks, vec!["T5"]);
    assert_eq!(
        f.dones,
        [("T6".to_owned(), 2), ("T7".to_owned(), 1)]
            .into_iter()
            .collect()
    );
    assert_eq!(f.uncarried, set(&["T6"]));
    // 463 T149: a task branch's tasks are uncarried as a done ref's are, another feature's left out
    git(
        &clone,
        &["update-ref", "refs/heads/task/451-T10+T11+9-T12", "HEAD"],
    );
    let f = facts(&clone, &common, &clone.join("specs/451-x"), &trees);
    assert_eq!(f.uncarried, set(&["T6", "T10", "T11"]));
    assert_eq!(queues(&clone), vec![clone.join("specs/451-x")]);
    assert!(queues(&clone.join("none")).is_empty());
    let b = board(&clone, &common, &clone.join("specs/451-x"), &trees).unwrap();
    assert_eq!(
        (b.key.as_str(), b.entries.len(), b.next.pick),
        ("451", 1, Some(0))
    );
    assert_eq!(b.states, vec![State::Ready]);
    assert_eq!(b.facts, f);
    // a queue that cannot be read, and one with a bad line
    assert!(board(&clone, &common, &clone.join("specs/9-none"), &trees)
        .unwrap_err()
        .contains("queue.txt"));
    put(&clone.join("specs/451-x/queue.txt"), "T3 fix\n");
    let bad = board(&clone, &common, &clone.join("specs/451-x"), &trees).unwrap_err();
    let named = bad.contains("specs/451-x/queue.txt line 1: 2 field(s) found");
    assert!(named, "{bad}");
    // 451 T537: the archive split into parts, its box is still ticked
    l7r_records::features::archive::fold(&clone.join("specs/451-x"), true).unwrap();
    assert!(!clone.join("specs/451-x/tasks-done.md").exists());
    let split = facts(&clone, &common, &clone.join("specs/451-x"), &trees);
    assert_eq!(split.ticked, set(&["T1", "T2", "T9"]));
}

#[test]
fn the_builder_count_is_a_knob() {
    assert_eq!(builders(None), BUILDERS);
    l7r_base::env::set("L7R_BUILDERS", "2");
    assert_eq!(builders(None), 2);
    l7r_base::env::set("L7R_BUILDERS", "many");
    assert_eq!(builders(None), BUILDERS);
    l7r_base::env::unset("L7R_BUILDERS");
}

// 461 T161: the count recorded in the clone (`make builders-set`) is read by the queue's count and the pool's cap alike, from any
// tree of the clone, and the environment's knob is still over it.
#[test]
fn the_recorded_builder_count_is_read_by_the_queue_and_the_pool_and_the_environment_is_over_it() {
    let t = TempDir::new("queue-builders-recorded");
    std::fs::create_dir_all(t.path().join(".git")).unwrap();
    std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
    std::fs::write(
        t.path().join(l7r_lane::switches::FILE),
        r#"{"builders": {"state": "6"}}"#,
    )
    .unwrap();
    assert_eq!(builders(Some(t.path())), 6);
    assert_eq!(
        l7r_base::builder_pool::cap("", l7r_lane::tiers::builders_at(t.path()), None),
        6 + l7r_base::builder_pool::SPARE
    );
    assert_eq!(
        l7r_base::builder_pool::cap("", None, None),
        l7r_base::builder_pool::CAP + l7r_base::builder_pool::SPARE
    );
    assert_eq!(
        l7r_base::builder_pool::cap("7", l7r_lane::tiers::builders_at(t.path()), Some(1)),
        7
    );
    assert_eq!(l7r_base::env::count("3", Some(6), 9), 3);
    assert_eq!(l7r_base::env::count("x", None, 9), 9);
    assert_eq!(recorded(None, 9), 9);
    l7r_base::env::set("L7R_BUILDERS", "2");
    assert_eq!(builders(Some(t.path())), 2);
    l7r_base::env::unset("L7R_BUILDERS");
    // GUARD_EDIT_OK: feature 461 T231 - a count the clone's living sampler stepped to lowers the queue's count, never the pool's
    // cap, and never raises it
    let common = t.path().join(".git");
    let pid = std::process::id();
    let start = l7r_lane::builder_auto::began(std::path::Path::new("/proc"), pid).unwrap();
    std::fs::write(
        common.join(l7r_lane::builder_auto::SAMPLER_PID),
        format!("{pid} {start}"),
    )
    .unwrap();
    std::fs::write(common.join(l7r_lane::builder_auto::FILE), r#"{"count": 3}"#).unwrap();
    assert_eq!(builders(Some(t.path())), 3);
    assert_eq!(
        l7r_base::builder_pool::cap("", l7r_lane::tiers::builders_at(t.path()), None),
        6 + l7r_base::builder_pool::SPARE
    );
    std::fs::write(common.join(l7r_lane::builder_auto::FILE), r#"{"count": 9}"#).unwrap();
    assert_eq!(builders(Some(t.path())), 6);
    l7r_base::env::set("L7R_BUILDERS", "5");
    assert_eq!(builders(Some(t.path())), 5);
    l7r_base::env::unset("L7R_BUILDERS");
}

// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_free_tree_with_a_ready_entry_under_the_count_is_idle() {
    let (_dir, clone) = world(
        "idle",
        "T1 fix files=a\nT3 fix jobs=1 crates=rust/guard files=a\n",
        POOL,
    );
    let idles = Idle {
        tree: clone.join(".worktrees/b1"),
        tasks: "451 T3".to_owned(),
        command: "make builder-brief T=T3 F=451 KIND=fix JOBS=1 CRATE=\"rust/guard\" ENTRY=1"
            .to_owned(),
        flag: String::new(),
        why: "share".to_owned(),
        unlisted: Vec::new(),
        next: Vec::new(),
        passed: Vec::new(),
        owed: Vec::new(),
        pick: crate::handout::Pick {
            key: "451".to_owned(),
            tasks: vec!["T3".to_owned()],
            ..Default::default()
        },
    };
    assert_eq!(idle(&clone, 3), Verdict::Idle(idles.clone()));
    // another feature's file of the same name that is no builders' queue (a page session's, as features 269 and 280 hold) does
    // not hide this one: the readable queue's entry is still reached
    put(
        &clone.join("specs/269-pages/queue.txt"),
        "/c/briefs/h1-write.md then:/c/briefs/h1-checks.sh\n",
    );
    assert_eq!(idle(&clone, 3), Verdict::Idle(idles));
    // the count reached: one tree is held
    assert_eq!(idle(&clone, 1), Verdict::Quiet);
    // the free tree gone from disk
    std::fs::remove_dir(clone.join(".worktrees/b1")).unwrap();
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
}

// 461 T48: a closing half whose build half is done, its commit still under its done ref, is what a free tree is idle over - so
// `make builder-next`, `make builder-done`'s next dispatch and the pool-idle guard all offer it before the carry.
// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_closing_half_before_its_build_half_s_carry_is_what_a_free_tree_is_idle_over() {
    let (_dir, clone) = world(
        "idle-closing",
        "T3 build-half files=a\nT3 closing-half files=a\n",
        POOL,
    );
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&clone, &["update-ref", "refs/l7r/done/451-T3", "HEAD"]);
    put(
        &clone.join(".git").join(POOL_LOG),
        "{\"event\":\"done\",\"detail\":\"451 T3\"}\n",
    );
    let idles = Idle {
        tree: clone.join(".worktrees/b1"),
        tasks: "451 T3".to_owned(),
        command: "make builder-brief T=T3 F=451 KIND=closing-half ENTRY=2".to_owned(),
        flag: String::new(),
        why: "share".to_owned(),
        unlisted: Vec::new(),
        next: Vec::new(),
        passed: Vec::new(),
        owed: Vec::new(),
        pick: crate::handout::Pick {
            key: "451".to_owned(),
            tasks: vec!["T3".to_owned()],
            ..Default::default()
        },
    };
    assert_eq!(idle(&clone, 3), Verdict::Idle(idles));
}

// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn no_pool_no_free_tree_no_ready_entry_and_an_unread_queue_are_not_idle() {
    // no pool: not this feature's coordinator
    let (_d, clone) = world("idle-none", "T3 fix files=a\n", "{}");
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // every tree held
    let full = POOL.replace("\"tasks\": []", "\"tasks\": [\"T9\"]");
    let (_d, clone) = world("idle-full", "T3 fix files=a\n", &full);
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // every builder's tree held and a tools' role tree free on disk (476 T92: 463 step 7 named `review` free in the registry, and
    // the Stop said `.worktrees/review is free` each turn): no tree is free
    let roles = full.replace(
        "]}",
        r#", {"tree": "<C>/.worktrees/review", "feature": "", "tasks": [], "since": ""}]}"#,
    );
    let (_d, clone) = world("idle-role", "T3 fix files=a\n", &roles);
    std::fs::create_dir_all(clone.join(".worktrees/review")).unwrap();
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // the one open entry waits on the GM
    let (_d, clone) = world("idle-gm", "T3 fix files=a waits=GM\n", POOL);
    put(
        &clone.join("specs/451-x/gm-review.jsonl"),
        "{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"T3?\"}\n",
    );
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // the one ready entry runs alone, and a tree is held
    let (_d, clone) = world("idle-alone", "T3 fix files=a waits=alone\n", POOL);
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // a malformed line holds no session: said, never idle
    let (_d, clone) = world("idle-bad", "T3 mend files=a\n", POOL);
    let why = format!("{:?}", idle(&clone, 3));
    assert!(why.starts_with("Unread("), "{why}");
    assert!(why.contains("line 1: `mend` is no kind"), "{why}");
    // with no entry to hand out in any readable queue, the first unread one is what is said
    let (_d, clone) = world("idle-foreign", "T3 fix files=a waits=session\n", POOL);
    put(&clone.join("specs/269-pages/queue.txt"), "/c/w.md then:x\n");
    put(&clone.join("specs/280-pages/queue.txt"), "/c/v.md then:y\n");
    let why = format!("{:?}", idle(&clone, 3));
    assert!(why.starts_with("Unread(\"specs/269-pages/queue.txt line 1: "));
}

// FR-013 (the GM 2026-11-20) under SC-006: among the READY entries that overlap nothing in flight, an open performance task's
// entry (its `[perf]` tag, or the checklist `PERF=1` writes into plan.md) is offered first, the queue's order within each class.
#[test]
fn an_open_performance_task_s_entry_is_offered_before_an_earlier_one() {
    let queue = "T3 fix files=a\nT6 fix files=b\nT7 fix files=c\n";
    let (_dir, clone) = world("perf", queue, POOL);
    let common = clone.join(".git");
    let dir = clone.join("specs/451-x");
    put(
        &dir.join("tasks.md"),
        "- [ ] T3 open\n- [ ] T6 open\n- [ ] T7 [perf] the faster gate\n",
    );
    let trees = l7r_base::builder_pool::read(&common);
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!(b.next.pick, Some(2));
    let said: Vec<String> = b
        .next
        .skipped
        .iter()
        .map(|(i, w)| format!("{i} {w}"))
        .collect();
    let first = "is performance work, offered first (FR-013)";
    assert_eq!(
        said,
        vec![
            format!("0 T7 (line 3) {first}"),
            format!("1 T7 (line 3) {first}")
        ]
    );
    // PERF=1's mark, the plan's checklist heading, counts as the tag does; the queue's order decides between two
    put(&dir.join("plan.md"), "### T6 Performance checklist\n");
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!((b.next.pick, b.next.skipped.len()), (Some(1), 1));
    // a performance entry held back by a task in flight leaves the queue's order: T7 overlaps T5's files
    put(
        &dir.join("queue.txt"),
        "T5 fix files=c\nT3 fix files=a\nT7 fix files=c/d\n",
    );
    put(&dir.join("plan.md"), "");
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!(b.next.pick, Some(1));
    // a [perf] the title only quotes, a ticked perf box and a READY task with no box (T7) are not open performance work
    put(&dir.join("queue.txt"), queue);
    put(
        &dir.join("tasks.md"),
        "- [ ] T3 open\n- [ ] T6 names a [perf] tag\n- [x] T8 [perf] done\n",
    );
    let b = board(&clone, &common, &dir, &trees).unwrap();
    assert_eq!((b.next.pick, b.next.skipped.len()), (Some(0), 0));
}

mod elsewhere;
mod gm;
mod halves;
mod kept;
mod lane;
mod lapse;
mod lined;
mod reads;
mod scale;
mod unlanded; // 489 T04

// 461 T161: the settled count is the builder-count knob's default and the pool's cap (held here since 494 T40: the knob's crate and
// the pool's stand below the queue's).
#[test]
fn the_settled_count_is_the_knob_s_default_and_the_pool_s_cap() {
    let knob = l7r_lane::tiers::knob(l7r_lane::tiers::BUILDER_COUNT).unwrap();
    assert_eq!(knob.default.parse::<usize>(), Ok(BUILDERS));
    assert_eq!(l7r_base::builder_pool::CAP, BUILDERS);
}
