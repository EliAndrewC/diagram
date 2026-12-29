// `make layout-restore STEP=cutover` on the cutover tests' world. After a hand-in has landed in the new layout, the restore
// carries its refs and rows back, puts the state back by its rules, restores the registry and the marker and restarts the
// runners, and the cutover can run again. Every condition that does not hold refuses it, nothing written; a restore stopped part
// way is finished by a second run from the clone.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_lane::lane_hold;
use karo_text::builder_pool;
use karo_text::layout::{Layout, Shape, PARKED_PENDING};

use super::super::super::tests::{files, has};
use super::super::tests::{layout, read, read_only, state, today};
use super::super::PAGES_REF;
use super::{file_back, joined, logged, remove, split, Count};
use crate::builder_tree::run;
use crate::builder_tree::Env;
use crate::told::{world, Told};
use crate::world::{env, words};

// The environment whose gate binary's `lane start` says `runner started` and exits `code`.
fn gate(dir: &Told, code: i32) -> Env {
    dir.starting(code);
    let mut e = env(dir);
    e.land = words(&["git", "land"]);
    e
}

fn restore(at: &Path, e: &Env) -> karo_gate_core::Reply {
    run(&words(&["layout", "restore", "cutover"]), at, e)
}

// The cutover tests' world after its cutover, with a pages clone. Returns the clone.
fn cut(root: &Path, dir: &Path) -> PathBuf {
    let clone = today(root, dir);
    state(root, &clone);
    let pages = root.join(".clones").join("sess-pages");
    git(
        root,
        &[
            "clone",
            "-q",
            &root.to_string_lossy(),
            &pages.to_string_lossy(),
        ],
    );
    let r = layout(&clone, dir, "move", "cutover");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    clone
}

#[test]
fn a_restore_after_a_hand_in_landed_post_cutover_carries_its_refs_and_rows_back() {
    karo_project::testkit::shop();
    let (dir, root) = world("restore-round");
    let clone = cut(&root, &dir);
    let (c, m) = (clone.join(".git"), root.join(".git"));
    let lane_before = std::fs::read(c.join("karo-lane.moved-463/lane.jsonl")).unwrap();
    // a hand-in landed in the new layout: its commit, its done ref, the branches moved, its batch's rows and attempt
    let coordinator = root.join(".worktrees/coordinator");
    commit(&coordinator, "landed.txt", "post-cutover\n");
    let tip = git(&coordinator, &["rev-parse", "HEAD"]);
    for r in [
        "refs/karo/done/9001-T03",
        "refs/heads/staging",
        "refs/heads/develop",
    ] {
        git(&root, &["update-ref", r, tip.trim()]);
    }
    let rows = "{\"event\":\"batch\",\"batch\":\"lane-2\",\"changes\":[\"def\"]}\n{\"event\":\"landed\",\"batch\":\"lane-2\"}\n";
    let log = m.join("karo-lane/lane.jsonl");
    std::fs::write(&log, format!("{}{rows}", read(&log))).unwrap();
    put(&m, "karo-lane/attempts/lane-2-1.log", "green\n");
    std::fs::write(
        m.join("karo-events/e.jsonl"),
        format!("{}{{\"n\":1}}\n", read(&m.join("karo-events/e.jsonl"))),
    )
    .unwrap();
    put(&m, "arbiter-owed.json", "{\"new\":true}\n");
    std::fs::remove_file(m.join("glyph-clock.json")).unwrap();
    // and the clone's own hooks wrote a row there since
    put(&c, "tool-usage.jsonl", "{\"own\":1}\n");
    let e = gate(&dir, 0);

    let r = restore(&clone, &e);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(!r.stdout.contains("kept the coordinator's"), "{}", r.stdout);
    has(
        &r.stdout,
        &[
            "carried back into the clone 3 refs the checkout moved since, fast-forward only",
            "rows appended since",
            "freed the coordinator's",
            "removed the parked-pending marker",
            "deleted refs/parked/pages-clone",
            "restarted the runners in the old trees",
            "runner started",
            "a `layout` line written on the lane's log",
        ],
    );
    // the hand-in's refs carried back
    for r in [
        "refs/karo/done/9001-T03",
        "refs/heads/staging",
        "refs/heads/develop",
    ] {
        assert_eq!(git(&clone, &["rev-parse", r]), tip, "{r}");
    }
    // its rows: the clone's log is the moved one with every row since, the restore's line last
    let back = std::fs::read(c.join("karo-lane/lane.jsonl")).unwrap();
    assert!(back.starts_with(&lane_before));
    let text = String::from_utf8(back).unwrap();
    let carried = text.contains(rows) && text.contains("\"verb\":\"move\"");
    assert!(carried, "{text}");
    let last: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    assert_eq!(
        (last["verb"].as_str(), last["step"].as_str()),
        (Some("restore"), Some("cutover"))
    );
    assert_eq!(read(&c.join("karo-lane/attempts/lane-2-1.log")), "green\n");
    assert!(lane_hold::read(&c).is_some());
    assert!(!c.join("karo-lane.moved-463").exists() && !m.join("karo-lane").exists());
    // the state by its rules: merged rows split back, a moved-in entry back with the checkout's namesake, a dropped one dropped
    state_back(&c, &m);
    // the registry, the marker, the pages ref; the runners
    assert!(builder_pool::read_all(&m)
        .iter()
        .all(builder_pool::Tree::free));
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Clone);
    assert!(!c.join(PARKED_PENDING).exists());
    assert!(git_fails(
        &root,
        &["rev-parse", "--verify", "-q", PAGES_REF]
    ));
    let started = format!("{}: lane start", clone.canonicalize().unwrap().display());
    assert_eq!(dir.doored(), [started]);
    // and the cutover can run again
    let again = layout(&clone, &dir, "check", "cutover");
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
}

// A commit the coordinator's tree made after the cutover that no carried ref reaches is fetched into the clone under a named ref
// and said, so that freeing the tree loses nothing. One that a carried ref reaches is not: the round trip above asserts it.
#[test]
fn a_coordinator_commit_no_carried_ref_reaches_is_kept_in_the_clone() {
    karo_project::testkit::shop();
    let (dir, root) = world("restore-kept");
    let clone = cut(&root, &dir);
    let coordinator = root.join(".worktrees/coordinator");
    commit(&coordinator, "unfiled.txt", "post-cutover, never filed\n");
    let tip = git(&coordinator, &["rev-parse", "HEAD"]);
    let tip = tip.trim();
    let r = restore(&clone, &env(&dir));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let kept = format!("{}/{}", super::KEPT, &tip[..10]);
    has(
        &r.stdout,
        &[
            &format!(
                "kept the coordinator's HEAD {} in the clone as {kept}",
                &tip[..10]
            ),
            "no carried ref reaches it",
            &format!("merge {kept}"),
        ],
    );
    assert_eq!(git(&clone, &["rev-parse", &kept]).trim(), tip);
}

// The state carried back by its rules: the clone's `c` and the checkout's `m` common dirs.
fn state_back(c: &Path, m: &Path) {
    assert_eq!(read(&m.join("karo-events/e.jsonl")), "{\"m\":1}\n");
    assert_eq!(
        read(&c.join("karo-events/e.jsonl")),
        "{\"c\":1}\n{\"c\":2}\n{\"n\":1}\n"
    );
    assert_eq!(read(&c.join("karo-events/samples/s.jsonl")), "{\"s\":1}\n");
    assert!(!m.join("karo-events/samples/s.jsonl").exists());
    assert_eq!(read(&m.join("tool-usage.jsonl")), "{\"m\":1}\n");
    assert_eq!(
        read(&c.join("tool-usage.jsonl")),
        "{\"c\":1}\n{\"own\":1}\n"
    );
    assert_eq!(read(&c.join("arbiter-owed.json")), "{\"new\":true}\n");
    assert_eq!(read(&m.join("arbiter-owed.json")), "{\"mirror\":true}\n");
    assert!(
        !m.join("arbiter-owed.json.pre-463").exists() && !read_only(&c.join("arbiter-owed.json"))
    );
    assert!(!c.join("glyph-clock.json").exists() && !m.join("glyph-clock.json").exists());
    assert_eq!(
        std::fs::read_link(c.join("tooling-state.git/LINK")).unwrap(),
        Path::new("HEAD")
    );
    assert_eq!(read(&c.join("shop-searched.json")), "{\"k\":1}\n");
    assert!(!m.join("worktrees/coordinator/shop-searched.json").exists());
    assert_eq!(read(&c.join("layout-pause")), "2026-11-26T10:00:00Z\n");
}

fn git_fails(dir: &Path, args: &[&str]) -> bool {
    let mut asked = std::process::Command::new("git");
    asked.arg("-C").arg(dir).args(args);
    !karo_os::spawn::output(&mut asked).unwrap().status.success()
}

#[test]
fn every_ground_mirrored_from_d7_not_standing_is_named_and_nothing_is_written() {
    karo_project::testkit::shop();
    let (dir, root) = world("restore-grounds");
    dir.real_locks();
    let clone = today(&root, &dir);
    let before = files(&dir);
    let none = restore(&clone, &env(&dir));
    assert_eq!(none.code, 2, "{}{}", none.stdout, none.stderr);
    has(
        &none.stderr,
        &[
            "waits on 1 ground",
            "the cutover has not run",
            "nothing to restore",
        ],
    );
    assert_eq!(files(&dir), before);
    state(&root, &clone);
    let r = layout(&clone, &dir, "move", "cutover");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let m = root.join(".git");
    // the hold lifted, a batch open, the tier's runner alive, a new tree held, a ref the checkout moved that is no fast-forward
    lane_hold::remove(&m).unwrap();
    let log = m.join("karo-lane/lane.jsonl");
    std::fs::write(
        &log,
        format!(
            "{}{{\"event\":\"batch\",\"batch\":\"lane-2\",\"changes\":[\"def\"]}}\n",
            read(&log)
        ),
    )
    .unwrap();
    let tier = karo_os::tool::flock_within(&m.join("karo-lane/check.lock"), 1.0)
        .unwrap()
        .unwrap();
    let mut pool = builder_pool::read_all(&m);
    let b1 = pool.iter_mut().find(|t| t.tree.ends_with("b1")).unwrap();
    b1.feature = "9001".to_owned();
    b1.tasks = vec!["T05".to_owned()];
    builder_pool::write(&m, &pool).unwrap();
    git(&root, &["update-ref", "refs/heads/develop", "main"]);
    let before = files(&dir);
    let r = restore(&clone, &env(&dir));
    assert_eq!(r.code, 2, "{}{}", r.stdout, r.stderr);
    has(&r.stderr, &["layout-restore: refused - nothing written: step cutover's restore (463 step 8's rollback) waits on 5 grounds", "  - the lane is not held - make lane-hold", "the lane's batch lane-2 (carrying) is open", "the correctness tier's runner holds its lock", "b1 is held (9001 T05) - make layout-pause", "refs/heads/develop is ", "no fast-forward of it"]);
    assert!(r.stdout.is_empty(), "{}", r.stdout);
    assert_eq!(files(&dir), before);
    drop(tier);
}

#[test]
fn a_restore_stopped_part_way_is_finished_by_a_second_run_from_the_clone() {
    karo_project::testkit::shop();
    let (dir, root) = world("restore-stop");
    let clone = cut(&root, &dir);
    let c = clone.join(".git");
    // a file where the merged entry's directory goes back: the restore stops there, the lane's log carried back already
    put(&c, "karo-events", "in the way\n");
    let coordinator = root.join(".worktrees/coordinator");
    let first = restore(&coordinator, &env(&dir));
    assert_eq!(first.code, 1, "{}{}", first.stdout, first.stderr);
    has(
        &first.stderr,
        &[
            "layout-restore: STOPPED - ",
            "karo-events",
            "run make layout-restore STEP=cutover again",
        ],
    );
    has(
        &first.stdout,
        &[
            "no ref the checkout moved since the cutover",
            "karo-lane carried back from",
        ],
    );
    assert!(c.join("karo-lane/lane.jsonl").exists());
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Layout);
    let stop: serde_json::Value = serde_json::from_str(
        read(&c.join("karo-lane/lane.jsonl"))
            .lines()
            .last()
            .unwrap(),
    )
    .unwrap();
    let named = stop["failed"].as_str().unwrap().contains("karo-events");
    assert!(named, "{stop}");
    // from the coordinator's tree the clone is no longer named on the checkout's log: refused, naming the clone
    let there = restore(&coordinator, &env(&dir));
    assert_eq!(there.code, 2);
    has(
        &there.stderr,
        &["names no cutover's clone - run it from the session clone"],
    );
    std::fs::remove_file(c.join("karo-events")).unwrap();
    let e = gate(&dir, 3);
    let again = restore(&clone, &e);
    assert_eq!(again.code, 1, "{}{}", again.stdout, again.stderr);
    has(
        &again.stderr,
        &[
            "lane start in ",
            "failed: runner started - make lane-start there",
        ],
    );
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Clone);
    assert_eq!(
        read(&c.join("karo-events/e.jsonl")),
        "{\"c\":1}\n{\"c\":2}\n"
    );
    // with no gate binary known, the runners are said not restarted
    let (dir2, root2) = world("restore-nobin");
    let clone2 = cut(&root2, &dir2);
    let r = restore(&clone2, &env(&dir2));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    has(
        &r.stdout,
        &["the runners NOT restarted: the gate binary is not known - make lane-start in"],
    );
}

#[test]
fn a_merged_file_split_where_the_clone_s_rows_stand_and_left_whole_where_they_cannot_be_told() {
    karo_project::testkit::shop();
    assert_eq!(split(b"a\nb\nc\n", b"b\n"), Some(2));
    assert_eq!(split(b"ab\nb\n", b"b\n"), Some(3));
    assert_eq!(split(b"a\n", b""), None);
    assert_eq!(split(b"a\n", b"abc\n"), None);
    assert_eq!(split(b"a\n", b"z\n"), None);
    assert_eq!(joined(b"a".to_vec(), b"b\n"), b"a\nb\n");
    assert_eq!(joined(Vec::new(), b"b\n"), b"b\n");
    assert_eq!(joined(b"a".to_vec(), b""), b"a");
    let t = karo_os::tempdir::TempDir::new("restore-split");
    let (o, d, live) = (t.path().join("o"), t.path().join("d"), t.path().join("t"));
    std::fs::write(&o, "c\n").unwrap();
    std::fs::write(&d, "m\nx\n").unwrap();
    let mut n = Count::default();
    file_back(&o, &d, &live, super::Rule::Merge, &mut n).unwrap();
    assert_eq!(
        (read(&live), read(&d)),
        ("c\n".to_owned(), "m\nx\n".to_owned())
    );
    assert_eq!(n.left, vec![d.clone()]);
    // a merged file the checkout lost: the clone's rows alone
    std::fs::write(&o, "c\n").unwrap();
    std::fs::remove_file(&d).unwrap();
    std::fs::remove_file(&live).unwrap();
    file_back(&o, &d, &live, super::Rule::Merge, &mut n).unwrap();
    assert_eq!(read(&live), "c\n");
    // a moved-in file rewritten since: the checkout's newer copy, counted replaced
    std::fs::write(&o, "old\n").unwrap();
    std::fs::write(&d, "new\n").unwrap();
    std::fs::remove_file(&live).unwrap();
    file_back(&o, &d, &live, super::Rule::MoveIn, &mut n).unwrap();
    assert_eq!(
        (read(&live), n.replaced, d.exists(), o.exists()),
        ("new\n".to_owned(), 1, false, false)
    );
}

#[test]
fn a_restore_with_nothing_to_free_says_only_what_it_did_and_names_what_it_left() {
    karo_project::testkit::shop();
    let (dir, root) = world("restore-bare");
    let clone = cut(&root, &dir);
    let (c, m) = (clone.join(".git"), root.join(".git"));
    // the checkout's merged file rewritten so the clone's rows cannot be told in it; a ref the checkout never had
    std::fs::write(m.join("karo-events/e.jsonl"), "{\"z\":1}\n").unwrap();
    let tip = git(&clone, &["rev-parse", "HEAD"]);
    git(
        &clone,
        &["update-ref", "refs/karo/done/9002-T01", tip.trim()],
    );
    // no pages clone, no tool's tree reserved, no parked-pending marker
    std::fs::remove_dir_all(root.join(".clones/sess-pages")).unwrap();
    let mut trees = builder_pool::read_all(&m);
    for t in &mut trees {
        t.tasks.clear();
    }
    builder_pool::write(&m, &trees).unwrap();
    std::fs::remove_file(c.join(PARKED_PENDING)).unwrap();
    let r = restore(&clone, &env(&dir));
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    has(
        &r.stdout,
        &[
            "left whole in the checkout: the clone's rows cannot be told apart in it",
            "left in the clone, dropped from the checkout since: refs/karo/done/9002-T01",
        ],
    );
    let said = [
        "freed the",
        "removed the parked-pending marker",
        "deleted refs/parked",
    ];
    assert!(said.iter().all(|s| !r.stdout.contains(s)), "{}", r.stdout);
}

#[test]
fn a_path_remove_cannot_take_and_a_log_line_not_written_are_said() {
    karo_project::testkit::shop();
    let t = karo_os::tempdir::TempDir::new("restore-remove");
    let err = remove(t.path()).unwrap_err();
    assert!(err.starts_with(&t.path().display().to_string()), "{err}");
    assert_eq!(remove(&t.path().join("none")), Ok(()));
    let mut out = String::new();
    logged(&mut out, t.path(), Err("disk full".to_owned()));
    assert_eq!(
        out,
        "layout-restore: the `layout` line could NOT be written: disk full\n"
    );
}
