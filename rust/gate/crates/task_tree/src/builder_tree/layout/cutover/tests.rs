// `make layout-move STEP=cutover` and `make layout-check STEP=cutover` on a world in the old layout: a mirror (the main checkout)
// with its `origin`, a session clone under its `.clones/` with pool trees, a lane log with rows, done refs and the two branches,
// a pages clone, the new trees made, and a state file for each rule the state is carried by, with a namesake in the mirror where
// the rule has one.
//
// Every condition that does not hold refuses the move, nothing written. After a move, the four places that hold work in flight
// are checked: the lane's log, the registry with its trees, their build caches, and the hand-ins' refs. A move stopped part way
// is resumed.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_review_ledger::reviews::ledger_passes::{settled, unanswered, Pass, SETTLED};
use karo_lane::lane_hold::{self, Hold};
use karo_records::ledger::MEASURED_HEADING;
use karo_text::builder_pool::{self, Tree, LANE};
use karo_text::layout::{Layout, Shape, PARKED_PENDING};

use super::super::tests::{files, has, ready};
use super::PAGES_REF;
use crate::builder_tree::run;
use crate::told::world;
use crate::world::{env, words};

pub(super) fn layout(at: &Path, dir: &Path, verb: &str, step: &str) -> karo_gate_core::Reply {
    run(&words(&["layout", verb, step]), at, &env(dir))
}

// The world before the cutover: the mirror `root` ready for the new trees, the clone `<root>/.clones/sess` a commit ahead of it,
// its pool tree `sess-b1` free and its lane's tree reserved, the new trees made from the clone; the lane held, its one batch
// landed. Returns the clone.
pub(super) fn today(root: &Path, dir: &Path) -> PathBuf {
    ready(root);
    let clone = root.join(".clones").join("sess");
    git(
        root,
        &[
            "clone",
            "-q",
            &root.to_string_lossy(),
            &clone.to_string_lossy(),
        ],
    );
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    commit(&clone, "work.txt", "the clone's own commit\n");
    let tip = git(&clone, &["rev-parse", "HEAD"]);
    for r in [
        "refs/karo/done/9001-T01",
        "refs/heads/staging",
        "refs/heads/develop",
    ] {
        git(&clone, &["update-ref", r, tip.trim()]);
    }
    let b1 = root.join(".clones").join("sess-b1");
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &b1.to_string_lossy(),
            "HEAD",
        ],
    );
    let common = clone.join(".git");
    let entry = |tree: PathBuf, tasks: Vec<String>| Tree {
        tree,
        feature: String::new(),
        tasks,
        since: String::new(),
    };
    let pool = [
        entry(b1, Vec::new()),
        entry(root.join(".clones/sess-land"), vec![LANE.to_owned()]),
    ];
    builder_pool::write(&common, &pool).unwrap();
    let lane = common.join("karo-lane");
    put(&lane, "lane.jsonl", "{\"event\":\"batch\",\"batch\":\"lane-1\",\"changes\":[\"abc\"]}\n{\"event\":\"landed\",\"batch\":\"lane-1\"}\n");
    put(&lane.join("attempts"), "lane-1-1.log", "green\n");
    let hold = Hold {
        utc: "2026-11-26T11:00:00Z".to_owned(),
        reason: "the cutover".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    lane_hold::write(&common, &hold).unwrap();
    let made = layout(&clone, dir, "move", "trees");
    assert_eq!(made.code, 0, "{}{}", made.stdout, made.stderr);
    clone
}

// A state file for each rule the state is carried by, in the clone's git directory, with the mirror's namesakes.
pub(super) fn state(root: &Path, clone: &Path) {
    let (c, m) = (clone.join(".git"), root.join(".git"));
    // append-only, both written: merged (the mirror's file with no last newline, so the merge puts one between)
    put(&m, "karo-events/e.jsonl", "{\"m\":1}");
    put(&c, "karo-events/e.jsonl", "{\"c\":1}\n{\"c\":2}\n");
    put(&c, "karo-events/samples/s.jsonl", "{\"s\":1}\n");
    put(&m, "tool-usage.jsonl", "{\"m\":1}\n");
    put(&c, "tool-usage.jsonl", "{\"c\":1}\n");
    // append-only, the clone's only; state with a namesake; state the clone's only; a tree's own record; the handout pause's
    // marker
    put(&c, "builder-pool.log", "{\"event\":\"take\"}\n");
    put(&m, "arbiter-owed.json", "{\"mirror\":true}\n");
    put(&c, "arbiter-owed.json", "{\"clone\":true}\n");
    put(&c, "glyph-clock.json", "{}\n");
    put(&c, "tooling-state.git/HEAD", "ref: refs/heads/sess\n");
    std::os::unix::fs::symlink("HEAD", c.join("tooling-state.git/LINK")).unwrap();
    put(&c, "shop-searched.json", "{\"k\":1}\n");
    put(&c, "layout-pause", "2026-11-26T10:00:00Z\n");
    // a cache and a dead log: not moved
    put(&c, "karo-cache/x", "cached\n");
    put(&c, "verify-gate-1.log", "old\n");
    before_the_inventory(&c.join("verify-gate-1.log"));
}

// `path`'s mtime set before migration.md's inventory, so that the check for unclassed entries reads it as already dead then.
pub(super) fn before_the_inventory(path: &Path) {
    let old = std::time::UNIX_EPOCH
        + std::time::Duration::from_secs(super::unclassed::INVENTORY - 86_400);
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(old)
        .unwrap();
}

// The pass that the settled ledger costs answer though its transcript is gone, and the key both copies hold.
const GONE: &str = "agone#0#perf-audit#9 s";
const BOTH: &str = "aboth#0#perf-audit#5 s";

// `karo-cache/ledger-settled.json` in the clone, a pass costed there whose transcript is gone, and the mirror's own, a key of both.
fn settled_costs(c: &Path, m: &Path) {
    let kept = |wall: &str| {
        format!("{{\"path\": \"/gone/agent.jsonl\", \"stat\": [1, 2.0], \"cells\": {{\"wall\": \"{wall}\", \"tokens\": \"3k in / 1k out\", \"logged\": \"9 s | 2k in / 1k out\"}}}}")
    };
    put(
        c,
        SETTLED,
        &format!(
            "{{\"{GONE}\": {}, \"{BOTH}\": {}}}",
            kept("12 s"),
            kept("the clone's")
        ),
    );
    put(
        m,
        SETTLED,
        &format!("{{\"{BOTH}\": {}}}", kept("the mirror's")),
    );
}

// After the move the cache stays with the clone, but the mirror's settled costs also hold the clone's pass, the mirror's own key
// kept and the clone's copy left. A pass costed in the clone whose transcript is gone still reads as answered by a ledger row of
// those cells.
fn a_settled_pass_whose_transcript_is_gone_still_reads_as_answered(dir: &Path, c: &Path, m: &Path) {
    assert!(c.join("karo-cache/x").exists() && !m.join("karo-cache/x").exists());
    let merged: serde_json::Value = serde_json::from_str(&read(&m.join(SETTLED))).unwrap();
    assert_eq!(merged[BOTH]["cells"]["wall"], "the mirror's", "{merged}");
    assert!(read(&c.join(SETTLED)).contains(GONE));
    let pass: Pass = serde_json::from_str(r#"{"agent": "agone", "segment": "0", "check": "perf-audit", "wall": "9 s", "tokens": "2k in / 1k out"}"#).unwrap();
    let got = settled(&[pass], dir, Some(&m.join(SETTLED))).unwrap();
    assert_eq!(got[0]["wall"], "12 s", "{got:?}");
    let ledger = format!("{MEASURED_HEADING}\n| 2026-10-11 | perf-audit | s | v | f | judgment | - | accepted | 12 s | 3k in / 1k out |\n");
    assert!(unanswered(&got, &ledger).unwrap().is_empty());
}

pub(super) fn read(p: &Path) -> String {
    let text = std::fs::read_to_string(p);
    assert!(text.is_ok(), "{}: {text:?}", p.display());
    text.unwrap_or_default()
}

pub(super) fn read_only(p: &Path) -> bool {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o222 == 0
}

#[test]
fn every_ground_of_d7_not_standing_is_named_and_the_move_writes_nothing() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-grounds");
    dir.real_locks();
    let clone = today(&root, &dir);
    let common = clone.join(".git");
    // the lane not held, a batch open, the tier's runner alive, a tree held, the clone dirty, one of the new trees gone, a ref
    // that clashes
    lane_hold::remove(&common).unwrap();
    put(
        &common,
        "karo-lane/lane.jsonl",
        "{\"event\":\"batch\",\"batch\":\"lane-2\",\"changes\":[\"def\"]}\n",
    );
    let tier = karo_os::tool::flock_within(&common.join("karo-lane/check.lock"), 1.0)
        .unwrap()
        .unwrap();
    let mut pool = builder_pool::read_all(&common);
    pool[0].feature = "9001".to_owned();
    pool[0].tasks = vec!["T02".to_owned()];
    builder_pool::write(&common, &pool).unwrap();
    put(&clone, "stray.txt", "uncommitted\n");
    git(
        &root,
        &[
            "worktree",
            "remove",
            &root.join(".worktrees/b6").to_string_lossy(),
        ],
    );
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    let before = files(&dir);
    let check = layout(&clone, &dir, "check", "cutover");
    assert_eq!(check.code, 1, "{}{}", check.stdout, check.stderr);
    has(
        &check.stdout,
        &[
            "layout-check: step cutover (463 step 8) - 3 of 10 preconditions stand",
            "ok   the checkout's registry",
            "ok   run from the session clone",
            "NOT  the lane is not held - make lane-hold",
            "NOT  the lane's batch lane-2 (carrying) is open",
            "NOT  the correctness tier's runner holds its lock",
            "NOT  1 tree of the clone's registry held",
            "(9001 T02) - make layout-pause",
            "uncommitted path (git status --porcelain)",
            "NOT  step 7's trees do not all stand: missing b6 - make layout-move STEP=trees",
            "NOT  1 ref of the same name points elsewhere",
            "refs/heads/develop (",
            "actions make layout-move STEP=cutover would take:",
            "FR-007's four places as they stand:",
        ],
    );
    has(
        &check.stderr,
        &["7 preconditions of step cutover do not stand"],
    );
    let moved = layout(&clone, &dir, "move", "cutover");
    assert_eq!(moved.code, 2, "{}{}", moved.stdout, moved.stderr);
    has(&moved.stderr, &["layout-move: refused - nothing written: step cutover (463 step 8) waits on 7 preconditions", "  - the lane is not held"]);
    assert!(moved.stdout.is_empty(), "{}", moved.stdout);
    assert_eq!(files(&dir), before);
    drop(tier);
}

#[test]
fn from_the_main_checkout_and_after_the_cutover_the_move_is_refused() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-where");
    let clone = today(&root, &dir);
    let here = layout(&root, &dir, "check", "cutover");
    has(
        &here.stdout,
        &[
            "NOT  this tree's common directory is the main checkout's",
            "run it from the session clone",
        ],
    );
    state(&root, &clone);
    let first = layout(&clone, &dir, "move", "cutover");
    assert_eq!(first.code, 0, "{}{}", first.stdout, first.stderr);
    let again = layout(&clone, &dir, "move", "cutover");
    assert_eq!(again.code, 2);
    has(
        &again.stderr,
        &[
            "names the coordinator's tree",
            "the cutover has run",
            "463 T119",
        ],
    );
}

// The cutover's state moved by its rules (the move test's checks of it): merged, moved in beside its namesake, the tree's own
// record in the coordinator's git directory, and the clone's copy read-only.
fn the_state_moved_by_its_rules(m: &Path, c: &Path) {
    assert_eq!(
        read(&m.join("karo-events/e.jsonl")),
        "{\"m\":1}\n{\"c\":1}\n{\"c\":2}\n"
    );
    assert_eq!(read(&m.join("karo-events/samples/s.jsonl")), "{\"s\":1}\n");
    assert_eq!(read(&m.join("tool-usage.jsonl")), "{\"m\":1}\n{\"c\":1}\n");
    assert_eq!(read(&m.join("builder-pool.log")), "{\"event\":\"take\"}\n");
    assert_eq!(read(&m.join("arbiter-owed.json")), "{\"clone\":true}\n");
    assert_eq!(
        read(&m.join("arbiter-owed.json.pre-463")),
        "{\"mirror\":true}\n"
    );
    assert_eq!(read(&m.join("glyph-clock.json")), "{}\n");
    assert_eq!(
        std::fs::read_link(m.join("tooling-state.git/LINK")).unwrap(),
        Path::new("HEAD")
    );
    assert_eq!(read(&m.join("layout-pause")), "2026-11-26T10:00:00Z\n");
    assert_eq!(
        read(&m.join("worktrees/coordinator/shop-searched.json")),
        "{\"k\":1}\n"
    );
    assert!(!m.join("shop-searched.json").exists());
    assert!(read_only(&c.join("arbiter-owed.json.moved-463")));
}

// The registry after the cutover: the three reserved, the rest free; the resolver reads the new layout (the move test's checks).
fn the_registry_reserves_three_and_the_layout_reads(root: &Path, m: &Path) {
    let coordinator = root.join(".worktrees/coordinator");
    let trees = builder_pool::read_all(m);
    let holder = |role: &str| {
        let at = root.join(".worktrees").join(role);
        trees.iter().find(|t| t.tree == at).unwrap().holder()
    };
    assert_eq!(
        (
            holder("coordinator").as_str(),
            holder("land").as_str(),
            holder("check").as_str(),
            holder("b1").as_str()
        ),
        ("coordinator", "lane", "check", "free")
    );
    let new = Layout::of(root).unwrap();
    assert_eq!(new.shape(), Shape::Layout);
    assert_eq!(new.coordinator(), coordinator);
}

#[test]
fn the_cutover_carries_fr_007_s_four_places_and_switches_the_layout() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-move");
    let e = env(&dir);
    let clone = today(&root, &dir);
    state(&root, &clone);
    let (c, m) = (clone.join(".git"), root.join(".git"));
    settled_costs(&c, &m);
    let pages = root.join(".clones").join("sess-pages");
    git(
        &root,
        &[
            "clone",
            "-q",
            &root.to_string_lossy(),
            &pages.to_string_lossy(),
        ],
    );
    let pages_head = git(&pages, &["rev-parse", "HEAD"]);
    std::fs::create_dir_all(e.cache.join("sess-b1")).unwrap();
    let lane_before = std::fs::read(c.join("karo-lane/lane.jsonl")).unwrap();
    let head = git(&clone, &["rev-parse", "HEAD"]);
    let refs = git(
        &clone,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/karo",
            "refs/heads/staging",
            "refs/heads/develop",
        ],
    );

    let check = layout(&clone, &dir, "check", "cutover");
    assert_eq!(check.code, 0, "{}{}", check.stdout, check.stderr);
    has(
        &check.stdout,
        &[
            "10 of 10 preconditions stand",
            "ok   the lane is held (by the coordinator: the cutover)",
            "and 3 refs: refs/heads/develop",
            "merge the clone's rows onto",
            "move in (its namesake renamed `.pre-463`)",
            "detached at the clone's HEAD",
            "fetch the pages clone",
            "held by `coordinator`",
            "mark the clone parked-pending",
        ],
    );
    assert!(!check.stdout.contains("karo-cache/x"), "{}", check.stdout);
    has(
        &check.stdout,
        &["merge the clone's settled ledger costs into"],
    );
    // the check tree's entry gone from the checkout's registry: the move adds it, as it replaces the others
    let check_tree = root.join(".worktrees").join("check");
    let kept: Vec<Tree> = builder_pool::read_all(&m)
        .into_iter()
        .filter(|t| t.tree != check_tree)
        .collect();
    builder_pool::write(&m, &kept).unwrap();

    let r = layout(&clone, &dir, "move", "cutover");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    has(
        &r.stdout,
        &[
            "carried the clone's HEAD and 3 refs",
            "each checked by rows and SHA-256",
            "a `layout` line written on the lane's log",
        ],
    );
    // the refs: every one carried at its commit
    for l in refs.lines() {
        let (name, sha) = l.split_once(' ').unwrap();
        assert_eq!(git(&root, &["rev-parse", name]).trim(), sha, "{name}");
    }
    // the lane's log: moved first, its bytes equal; the old copy renamed and read-only
    let moved = m.join("karo-lane/lane.jsonl");
    assert!(std::fs::read(&moved).unwrap().starts_with(&lane_before));
    assert_eq!(read(&m.join("karo-lane/attempts/lane-1-1.log")), "green\n");
    assert!(lane_hold::read(&m).is_some());
    let old = c.join("karo-lane.moved-463/lane.jsonl");
    assert_eq!(std::fs::read(&old).unwrap(), lane_before);
    assert!(read_only(&old) && !c.join("karo-lane").exists());
    the_state_moved_by_its_rules(&m, &c);
    // not moved: the cache and the dead log; but the cache's settled ledger costs are merged in, being a record
    a_settled_pass_whose_transcript_is_gone_still_reads_as_answered(&dir, &c, &m);
    assert!(c.join("verify-gate-1.log").exists() && !m.join("verify-gate-1.log").exists());
    // the coordinator's tree at the clone's HEAD; the pages clone's HEAD kept
    let coordinator = root.join(".worktrees/coordinator");
    assert_eq!(git(&coordinator, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&root, &["rev-parse", PAGES_REF]), pages_head);
    the_registry_reserves_three_and_the_layout_reads(&root, &m);
    // the registry and the caches: the clone's pool tree stands and keeps its cache; its registry kept
    assert!(root.join(".clones/sess-b1/work.txt").exists());
    assert!(e.cache.join("sess-b1").exists());
    assert_eq!(builder_pool::read_all(&c).len(), 2);
    // the marker the park reads, and the `layout` line on the moved log
    let marker: serde_json::Value = serde_json::from_str(&read(&c.join(PARKED_PENDING))).unwrap();
    assert_eq!(
        marker["coordinator"],
        coordinator.to_string_lossy().as_ref()
    );
    let last = read(&moved).lines().last().unwrap().to_owned();
    let last: serde_json::Value = serde_json::from_str(&last).unwrap();
    assert_eq!(
        (last["event"].as_str(), last["step"].as_str()),
        (Some("layout"), Some("cutover"))
    );
    assert!(last["failed"].is_null());
}

#[test]
fn a_move_stopped_part_way_names_the_restore_and_a_second_run_finishes_it() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-stop");
    let clone = today(&root, &dir);
    state(&root, &clone);
    let m = root.join(".git");
    put(&m, "arbiter-owed.json.pre-463", "{\"older\":true}\n");
    let r = layout(&clone, &dir, "move", "cutover");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &[
            "layout-move: STOPPED - ",
            "arbiter-owed.json.pre-463 stands already",
            "463 T119",
        ],
    );
    // the lane's log is moved, the layout not switched, the stop on the moved log
    assert!(m.join("karo-lane/lane.jsonl").exists());
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Clone);
    let log = read(&m.join("karo-lane/lane.jsonl"));
    let stop = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|v| v["step"] == "cutover")
        .unwrap();
    let failed = stop["failed"].as_str().unwrap();
    let clash = failed.contains("arbiter-owed.json.pre-463 stands already");
    assert!(clash, "{failed}");
    assert!(stop["done"].as_array().unwrap().len() >= 2, "{stop}");
    std::fs::remove_file(m.join("arbiter-owed.json.pre-463")).unwrap();
    // the second run reads the moved lane's log for its hold and its batches
    let again = layout(&clone, &dir, "move", "cutover");
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Layout);
    assert_eq!(read(&m.join("arbiter-owed.json")), "{\"clone\":true}\n");
}

#[test]
fn a_fetch_git_refuses_stops_the_move_before_anything_is_moved() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-fetch");
    let clone = today(&root, &dir);
    // a ref of the checkout where the carried refs need a directory: the fetch fails (no ref of the same name, so no ground), nothing
    // else is done
    git(&root, &["update-ref", "refs/karo/done", "HEAD"]);
    // and the checkout's lane directory a file, so the stop's `layout` line cannot be written
    std::fs::write(root.join(".git/karo-lane"), "not a directory\n").unwrap();
    let r = layout(&clone, &dir, "move", "cutover");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(&r.stderr, &["layout-move: STOPPED - git fetch"]);
    has(&r.stdout, &["the `layout` line could NOT be written"]);
    assert!(clone.join(".git/karo-lane/lane.jsonl").exists());
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Clone);
}

// The marker the move writes last with a directory in its place: the move stops naming it (every I/O error of the move is said by
// `io`, which this reaches); and the checkout's registry with no entry for the correctness tier's tree is given one, reserved.
#[test]
fn a_marker_it_cannot_write_fails_the_move_naming_it() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-marker");
    let clone = today(&root, &dir);
    let (c, m) = (clone.join(".git"), root.join(".git"));
    std::fs::create_dir_all(c.join(PARKED_PENDING)).unwrap();
    let check = root.join(".worktrees/check");
    let trees: Vec<Tree> = builder_pool::read_all(&m)
        .into_iter()
        .filter(|t| t.tree != check)
        .collect();
    builder_pool::write(&m, &trees).unwrap();
    let r = layout(&clone, &dir, "move", "cutover");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    let named = format!("{}: ", c.join(PARKED_PENDING).display());
    has(&r.stderr, &["layout-move: STOPPED", &named]);
    let held = builder_pool::read_all(&m);
    let entry = held.iter().find(|t| t.tree == check).unwrap();
    assert_eq!(entry.holder(), "check");
}

#[test]
fn the_read_back_names_a_file_or_a_ref_that_does_not_read_back_equal() {
    karo_project::testkit::shop();
    let d = Path::new("/w/karo-events/e.jsonl");
    assert_eq!(super::checked(d, b"a\n", b"a\n"), Ok(()));
    let said = super::checked(d, b"a\n", b"a\nb\n").unwrap_err();
    let head = said.starts_with("/w/karo-events/e.jsonl: read back 1 rows sha256 ");
    assert!(head, "{said}");
    assert!(said.contains(", wanted 2 rows sha256 "), "{said}");
    let refs = vec![("refs/heads/develop".to_owned(), "a".repeat(40))];
    assert_eq!(super::read_back(&refs, |_| Some("a".repeat(40))), Ok(()));
    let none = super::read_back(&refs, |_| None).unwrap_err();
    assert_eq!(
        none,
        "refs/heads/develop reads nothing in the checkout after the fetch, not aaaaaaaaaa"
    );
    let other = super::read_back(&refs, |_| Some("b".repeat(40))).unwrap_err();
    assert_eq!(
        other,
        "refs/heads/develop reads bbbbbbbbbb in the checkout after the fetch, not aaaaaaaaaa"
    );
}

#[test]
fn an_unreadable_clone_a_dirty_coordinator_and_a_kept_pages_ref_are_named() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-grounds-2");
    let clone = today(&root, &dir);
    // the clone's index unreadable, so git status fails; an untracked path in the coordinator's tree; a pages clone whose ref the
    // checkout holds already
    std::fs::write(clone.join(".git/index"), "not an index").unwrap();
    put(&root.join(".worktrees/coordinator"), "stray.txt", "left\n");
    let pages = root.join(".clones").join("sess-pages");
    git(
        &root,
        &[
            "clone",
            "-q",
            &root.to_string_lossy(),
            &pages.to_string_lossy(),
        ],
    );
    // the ref at the pages clone's HEAD stands (a move stopped after its fetch is run again); one elsewhere is named
    git(&root, &["update-ref", PAGES_REF, "HEAD"]);
    let equal = layout(&clone, &dir, "check", "cutover");
    has(
        &equal.stdout,
        &["no ref the cutover carries points elsewhere"],
    );
    assert!(
        !equal.stdout.contains("refs/parked/pages-clone ("),
        "{}",
        equal.stdout
    );
    commit(&pages, "pages.txt", "the pages clone's own commit\n");
    let check = layout(&clone, &dir, "check", "cutover");
    assert_eq!(check.code, 1, "{}{}", check.stdout, check.stderr);
    has(
        &check.stdout,
        &[
            "NOT  git status could not read the clone's own tree",
            "is not clean - it is checked out at the clone's HEAD",
            "refs/parked/pages-clone (",
        ],
    );
}

#[test]
fn a_coordinator_checkout_git_refuses_stops_the_move_before_the_registry() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-checkout");
    let clone = today(&root, &dir);
    // the coordinator's index locked: its status still reads clean, its checkout cannot write
    std::fs::write(root.join(".git/worktrees/coordinator/index.lock"), "").unwrap();
    let r = layout(&clone, &dir, "move", "cutover");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &["layout-move: STOPPED - git checkout -q --detach"],
    );
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Clone);
}

#[test]
fn a_pages_clone_git_cannot_fetch_from_stops_the_move_before_the_registry() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-pages");
    let clone = today(&root, &dir);
    // a pages clone that is no repository: it stands (its `.git` is there), its HEAD cannot be fetched
    std::fs::create_dir_all(root.join(".clones/sess-pages/.git")).unwrap();
    let r = layout(&clone, &dir, "move", "cutover");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &[
            "layout-move: STOPPED - git fetch",
            "HEAD:refs/parked/pages-clone",
        ],
    );
    assert_eq!(Layout::of(&root).unwrap().shape(), Shape::Clone);
}

#[test]
fn a_rename_or_a_read_only_pass_that_fails_names_its_path() {
    karo_project::testkit::shop();
    let (dir, _root) = world("cutover-io");
    let gone = dir.join("gone");
    let err = super::aside(&gone, ".moved-463").unwrap_err();
    let renamed = err.starts_with("rename ") && err.contains("gone.moved-463");
    assert!(renamed, "{err}");
    let err = super::read_only(&gone).unwrap_err();
    let named = err.starts_with(&format!("{}: ", gone.display()));
    assert!(named, "{err}");
}

// A merge whose old copy's name is taken stops before any row is written. A second run after a move that stopped past its append
// leaves the rows already there as they stand, so each is counted once.
#[test]
fn a_merge_writes_nothing_where_its_old_copy_s_name_is_taken_and_counts_a_row_once_on_a_re_run() {
    karo_project::testkit::shop();
    let (dir, _root) = world("cutover-merge");
    let (src, dst) = (dir.join("clone/karo-said"), dir.join("checkout/karo-said"));
    put(&src, "s.jsonl", "{\"c\":1}\n");
    put(&dst, "s.jsonl", "{\"m\":1}\n");
    put(&dir.join("clone"), "karo-said.moved-463", "");
    let err = super::carry(&src, &dst, super::Rule::Merge).unwrap_err();
    assert!(err.contains("karo-said.moved-463 stands already"), "{err}");
    assert_eq!(read(&dst.join("s.jsonl")), "{\"m\":1}\n");
    std::fs::remove_file(dir.join("clone/karo-said.moved-463")).unwrap();
    // the first run's append stood before it stopped: the re-run leaves it, a hook's later row beside it
    put(&dst, "s.jsonl", "{\"m\":1}\n{\"c\":1}\n{\"hook\":1}\n");
    let line = super::carry(&src, &dst, super::Rule::Merge).unwrap();
    let said = line.contains("1 of the rows there already from an earlier run");
    assert!(said, "{line}");
    assert_eq!(
        read(&dst.join("s.jsonl")),
        "{\"m\":1}\n{\"c\":1}\n{\"hook\":1}\n"
    );
}

// An entry of the clone's git directory that is in no class of the inventory and was written since it is named, and holds the
// move. One not written since is left, as already dead at the inventory; a lock, git's own files and the entries classed since
// are not named.
#[test]
fn an_entry_of_the_clone_s_git_directory_in_no_class_and_written_since_the_inventory_is_named() {
    karo_project::testkit::shop();
    let (dir, root) = world("cutover-unclassed");
    let clone = today(&root, &dir);
    state(&root, &clone);
    let c = clone.join(".git");
    put(&c, "karo-novel/a.json", "{}\n");
    put(&c, "novel-state.json", "{}\n");
    put(&c, "stray-old.jsonl", "{}\n");
    before_the_inventory(&c.join("stray-old.jsonl"));
    put(&c, "task-add-9001-x.lock", "");
    put(&c, "t9001-land.log", "a session's run\n");
    put(&c, "karo-spec-cycle/9001-r1-amend.md", "drafted\n");
    put(&c, "karo-static-failed/x.log", "red\n");
    put(&c, "karo-filing/9001-T03.json", "{}\n");
    let before = files(&dir);
    let check = layout(&clone, &dir, "check", "cutover");
    assert_eq!(check.code, 1, "{}{}", check.stdout, check.stderr);
    has(
        &check.stdout,
        &[
            "9 of 10 preconditions stand",
            "NOT  2 entries of the clone's git directory",
            "in no class of migration.md's inventory and written since it (2026-12-01T15:10Z): karo-novel/, novel-state.json - class each",
        ],
    );
    let line = check
        .stdout
        .lines()
        .find(|l| l.contains("of the clone's git directory"))
        .unwrap_or_default();
    for left in [
        "stray-old",
        "task-add-9001",
        "t9001-land",
        "karo-spec-cycle",
        "karo-static-failed",
        "karo-filing",
    ] {
        assert!(!line.contains(left), "{line}");
    }
    let moved = layout(&clone, &dir, "move", "cutover");
    assert_eq!(moved.code, 2, "{}{}", moved.stdout, moved.stderr);
    has(
        &moved.stderr,
        &["waits on 1 precondition", "karo-novel/, novel-state.json"],
    );
    assert_eq!(files(&dir), before);
    std::fs::remove_dir_all(c.join("karo-novel")).unwrap();
    std::fs::remove_file(c.join("novel-state.json")).unwrap();
    let ok = layout(&clone, &dir, "move", "cutover");
    assert_eq!(ok.code, 0, "{}{}", ok.stdout, ok.stderr);
    let m = root.join(".git");
    assert_eq!(
        read(&m.join("karo-spec-cycle/9001-r1-amend.md")),
        "drafted\n"
    );
    assert_eq!(read(&m.join("karo-static-failed/x.log")), "red\n");
    assert!(!m.join("karo-filing").exists());
    assert!(c.join("stray-old.jsonl").exists());
}

#[test]
fn the_settled_costs_merge_copies_into_an_absent_file_adds_nothing_twice_and_names_a_non_object() {
    karo_project::testkit::shop();
    let (dir, _root) = world("cutover-settle-in");
    let (src, dst) = (
        dir.join("c/ledger-settled.json"),
        dir.join("m/karo-cache/ledger-settled.json"),
    );
    put(&dir, "c/ledger-settled.json", "{\"a\": 1, \"b\": 2}");
    let line = super::settle_in(&src, &dst).unwrap().unwrap();
    let said = line.contains("2 keys it lacked added, none overwritten");
    assert!(said, "{line}");
    assert_eq!(super::settle_in(&src, &dst), Ok(None));
    assert_eq!(super::settle_in(&dir.join("c/none.json"), &dst), Ok(None));
    put(&dir, "c/ledger-settled.json", "[1]");
    let err = super::settle_in(&src, &dst).unwrap_err();
    assert!(err.contains("not a JSON object"), "{err}");
}

// Every entry the move carries goes where [`Layout::home_of`] says for the layout it moves into - a tree's own record into the
// coordinator's own git directory, the rest into the checkout's common one - never by a rule spelled beside it.
#[test]
fn every_moved_in_entry_s_home_is_home_of_s_answer() {
    karo_project::testkit::shop();
    let dir = karo_os::tempdir::TempDir::new("cutover-home");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let dest = root.join("karo/.git");
    let coordinator = root.join("karo/.worktrees/coordinator");
    let gd = dest.join("worktrees/coordinator");
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(&coordinator).unwrap();
    std::fs::write(
        coordinator.join(".git"),
        format!("gitdir: {}\n", gd.display()),
    )
    .unwrap();
    let cut = super::Cut {
        clone: root.join("karo/.clones/sess"),
        dest: dest.clone(),
        layout: Layout::moving_in(&dest, &coordinator),
    };
    let (mut own, mut common) = (0, 0);
    let moving = Layout::moving_in(&dest, &coordinator);
    for (name, _) in super::entries() {
        let (home, want) = (cut.home(name), moving.home_of(name));
        assert_eq!(home, want, "{name}");
        if home == gd {
            own += 1;
        } else {
            assert_eq!(home, dest, "{name}");
            common += 1;
        }
    }
    assert_eq!(own, karo_text::layout::tree_records().len());
    assert!(common > 80, "{common}");
}
