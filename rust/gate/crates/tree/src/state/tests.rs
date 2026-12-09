//! The record's rules on fixture repositories; the hashes against the Python they replaced are `m:t72-state`.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{
    already_verified, cli, lane_run, read, record, second_red_gate, state_file, utc, write, Run,
    FAILED, GREEN,
};

fn git(dir: &Path, args: &[&str]) {
    assert!(Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap()
        .status
        .success());
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The develop branch layout's coordinator's tree, one commit in (476 T51: the world every gate here runs in, a linked worktree of
/// a main checkout whose registry names it, so its own git directory and the common one differ, as every tree's do).
fn repo(tag: &str) -> (crate::layout_world::Checkout, PathBuf) {
    let dir = crate::layout_world::checkout(&format!("gate-state-{tag}"));
    put(&dir, "a.py", "x = 1\n");
    put(&dir, "scripts/s.sh", "true\n");
    git(&dir, &["add", "a.py", "scripts/s.sh"]);
    git(&dir, &["commit", "-qm", "c"]);
    let at = dir.to_path_buf();
    (dir, at)
}

/// The git common directory of the repository holding `at`, where the arbiter's rows and the lane's files live.
fn common(at: &Path) -> PathBuf {
    crate::layout_world::common(at)
}

/// The tree's own git directory, where its record and its count of reds in a row live.
fn own(at: &Path) -> PathBuf {
    l7r_shared::layout::own_git_dir(at)
}

fn ask(dir: &Path, args: &[&str]) -> crate::Reply {
    cli(
        &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
        dir,
    )
}

#[test]
fn a_worktree_keeps_its_record_in_its_own_git_directory() {
    let dir = l7r_shared::tempdir::TempDir::new("gate-state-wt");
    let common = layout_world(&dir);
    let b1 = dir.join(".worktrees/b1");
    assert_eq!(
        state_file(&b1),
        common.join("worktrees/b1/verification-state.json")
    );
    assert_eq!(read(&b1).unwrap(), None);
    std::fs::write(b1.join(".git"), "gitdir: ../../.git/worktrees/b1\n").unwrap();
    assert_eq!(
        state_file(&b1),
        b1.join("../../.git/worktrees/b1/verification-state.json")
    );
    std::fs::write(b1.join(".git"), "something else\n").unwrap();
    assert_eq!(state_file(&b1), b1.join(".git/verification-state.json"));
}

#[test]
fn a_green_gate_stands_against_a_green_subset_on_the_same_content() {
    let (_dir, dir) = repo("subset");
    let gate = write(&dir, GREEN, "done").unwrap();
    assert!(!gate.commit.is_empty() && !gate.engine_key.is_empty());
    assert_eq!(write(&dir, GREEN, "quick").unwrap(), gate);
    assert_eq!(read(&dir).unwrap().unwrap(), gate);
    put(&dir, "a.py", "x = 2\n");
    let later = write(&dir, GREEN, "quick").unwrap();
    assert_eq!(later.target, "quick");
    let text = std::fs::read_to_string(state_file(&dir)).unwrap();
    assert!(
        text.starts_with("{\n  \"event\": \"green-local\",\n  \"target\": \"quick\",")
            && text.ends_with("}\n")
    );
}

#[test]
fn an_unknown_event_is_refused() {
    let (_dir, dir) = repo("event");
    assert!(write(&dir, "nonsense", "done")
        .unwrap_err()
        .contains("unknown verification event"));
}

#[test]
fn a_second_red_gate_in_a_row_owes_the_arbiter_and_a_first_does_not() {
    let (_dir, dir) = repo("red");
    let owed = common(&dir).join("arbiter-owed.json");
    write(&dir, FAILED, "done").unwrap();
    assert!(!owed.exists());
    write(&dir, FAILED, "quick").unwrap();
    assert!(!owed.exists());
    write(&dir, FAILED, "done").unwrap();
    let text = std::fs::read_to_string(&owed).unwrap();
    assert!(
        text.contains("\"red-gate@")
            && text.contains(
                "\n  \"detail\": \"a second red make done in a row\",\n  \"kind\": \"red-gate\""
            ),
    );
    second_red_gate(&dir, 0.0, &Run::default()).unwrap();
    let both: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&owed).unwrap()).unwrap();
    assert_eq!(both.as_object().unwrap().len(), 2);
    assert!(both.get(format!("red-gate@{}", utc(0.0))).is_some());
    write(&dir, GREEN, "done").unwrap();
    assert_eq!(
        std::fs::read_to_string(own(&dir).join("last-gate")).unwrap(),
        "green-local\n"
    );
}

#[test]
fn only_a_green_gate_on_exactly_this_content_is_reused() {
    let (_dir, dir) = repo("reuse");
    let why = |d: &Path| already_verified(d).unwrap();
    assert_eq!(
        why(&dir),
        (false, "no local check recorded in this tree".to_owned())
    );
    write(&dir, GREEN, "quick").unwrap();
    assert!(why(&dir)
        .1
        .contains("only a green `make done` can be reused"));
    write(&dir, GREEN, "done").unwrap();
    assert!(why(&dir).0 && why(&dir).1.starts_with("already verified"));
    put(&dir, "pool/a.json", "{}\n");
    assert!(why(&dir)
        .1
        .contains("the engine code it tested (Python, Rust, the pool's sources) changed"));
    write(&dir, GREEN, "done").unwrap();
    put(&dir, "b.py", "y = 1\n");
    assert!(why(&dir).1.contains("the engine code it tested"));
    // a record from before the engine key was kept vouches for nothing (the diagram area now holds every engine path, T224, so a
    // record whose hash stands differs only here)
    write(&dir, GREEN, "done").unwrap();
    let file = state_file(&dir);
    let mut kept: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    kept["engine_key"] = "".into();
    std::fs::write(&file, kept.to_string()).unwrap();
    assert!(why(&dir).1.contains("it recorded no engine key"));
}

#[test]
fn the_command_line_answers_and_refuses() {
    let (_dir, dir) = repo("cli");
    assert_eq!(ask(&dir, &["read"]).stdout, "null\n");
    assert_eq!(
        ask(&dir, &["write", GREEN, "quick"]).stdout,
        "verification-state: green-local (quick) recorded\n"
    );
    assert_eq!(ask(&dir, &["write", GREEN, "done", "reused"]).code, 0);
    assert!(ask(&dir, &["read"]).stdout.contains("\"target\":\"done\""));
    assert!(Path::new(ask(&dir, &["dir"]).stdout.trim()).ends_with(".git/worktrees/coordinator"));
    assert_eq!(ask(&dir, &["verified-done"]).code, 0);
    assert_eq!(ask(&dir, &["write", FAILED, "quick"]).code, 0);
    assert_eq!(ask(&dir, &["verified-done"]).code, 1);
    assert_eq!(ask(&dir, &["write", GREEN]).code, 2);
    assert!(ask(&dir, &["write", "x", "y"])
        .stderr
        .starts_with("l7r-gate state: unknown"));
    std::fs::write(state_file(&dir), "not json").unwrap();
    assert!(read(&dir).is_err());
    assert_eq!(utc(0.0), "1970-01-01T00:00:00Z");
}

/// RED FIRST (feature 461 T84): the ruling of red-gate@2026-11-28T03:47:58Z on 461 T74/T63's landing was filed in 462's
/// `arbiter.jsonl` - the clone's `.specify/feature.json` - and charged 462 T22 a part B, because the tripwire's row named no
/// feature. It names the landing's feature (`home`, never `feature`: that key scopes which feature's gates a row holds, and a red
/// gate holds the tree's every gate) and its tasks, where the run was told them and the feature's directory is there.
#[test]
fn a_second_red_gate_names_the_landing_it_tripped() {
    let (_dir, dir) = repo("red-home");
    std::fs::create_dir_all(dir.join("specs/461-x")).unwrap();
    let owed = common(&dir).join("arbiter-owed.json");
    let landing = Run {
        feature: "461-x".to_owned(),
        tasks: "T74 T63".to_owned(),
        ..Run::default()
    };
    record(&dir, FAILED, "done", &landing).unwrap();
    record(&dir, FAILED, "done", &landing).unwrap();
    let row: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&owed).unwrap()).unwrap();
    let row = row.as_object().unwrap().values().next().unwrap().clone();
    assert_eq!(row["home"], "461-x");
    assert_eq!(row["tasks"], serde_json::json!(["T74", "T63"]));
    assert_eq!(row["kind"], "red-gate");
    assert!(row.get("feature").is_none());
    // a feature with no directory, or none told, names nothing: the arbiter resolves it as before
    std::fs::remove_file(&owed).unwrap();
    let stray = Run {
        feature: "999-gone".to_owned(),
        ..Run::default()
    };
    record(&dir, FAILED, "done", &stray).unwrap();
    let text = std::fs::read_to_string(&owed).unwrap();
    assert!(!text.contains("home") && !text.contains("tasks"), "{text}");
}

/// THE STAND-DOWN'S REACH (feature 461 T17, plan D6 step 4): the lane's own rule takes a second red only for a run in the lane's
/// tree whose batch is open in `lane.jsonl`, or one the runner holding `lane.lock` started; every other run is stopped as before.
/// The worlds are the develop branch layout's (476 T51): the lane's tree `.worktrees/land` beside the coordinator's, the registry
/// naming both, the lane's log and lock in the common directory.
mod lane {
    use std::path::{Path, PathBuf};

    use l7r_shared::builder_pool::LANE;

    use super::{common, own, record, repo, Run, FAILED};
    use crate::layout_world::{hold, tree, Checkout};

    /// Two red `make done`s in a row as `run`, and whether the second owed the arbiter.
    fn owed_after_two_reds(dir: &Path, batch: &str, me: u32) -> bool {
        let run = Run {
            batch: batch.to_owned(),
            me,
            ..Run::default()
        };
        let owed = common(dir).join("arbiter-owed.json");
        let _ = std::fs::remove_file(&owed);
        let _ = std::fs::remove_file(own(dir).join("last-gate"));
        record(dir, FAILED, "done", &run).unwrap();
        record(dir, FAILED, "done", &run).unwrap();
        owed.exists()
    }

    /// A checkout whose registry names `.worktrees/land` the lane's tree: the checkout (its coordinator's tree) and the lane's.
    fn lane_world(tag: &str) -> (Checkout, PathBuf) {
        let (dir, _) = repo(tag);
        let land = tree(&dir, "land");
        hold(&common(&dir), &land, LANE);
        (dir, land)
    }

    fn log(at: &Path, lines: &[&str]) {
        let lane = common(at).join("l7r-lane");
        std::fs::create_dir_all(&lane).unwrap();
        std::fs::write(lane.join("lane.jsonl"), lines.join("\n")).unwrap();
    }

    const OPEN: &str = r#"{"event":"batch","batch":"b1","changes":["c1"]}"#;

    #[test]
    fn a_run_in_the_lanes_tree_with_its_batch_open_is_left_to_the_lane() {
        let (_d, land) = lane_world("lane-open");
        log(
            &land,
            &["not json", OPEN, r#"{"event":"run","batch":"b1","code":1}"#],
        );
        assert!(!owed_after_two_reds(&land, "b1", 0));
    }

    #[test]
    fn a_by_hand_run_outside_the_lanes_tree_is_stopped_its_batch_open_or_not() {
        let (coordinator, land) = lane_world("lane-by-hand");
        log(&land, &[OPEN]);
        assert!(owed_after_two_reds(&coordinator, "b1", std::process::id()));
        let b1 = tree(&land, "b1");
        assert!(owed_after_two_reds(&b1, "b1", 0));
        let (none, _) = lane_world("lane-unnamed");
        assert!(owed_after_two_reds(&none, "b9", 0));
    }

    #[test]
    fn a_run_in_the_lanes_tree_whose_batch_is_not_open_is_stopped() {
        for (tag, batch, lines) in [
            ("none", "b2", vec![OPEN]),
            (
                "landed",
                "b1",
                vec![OPEN, r#"{"event":"landed","batch":"b1"}"#],
            ),
            (
                "stopped",
                "b1",
                vec![OPEN, r#"{"event":"stop","batch":"b1"}"#],
            ),
            ("unset", "", vec![OPEN]),
        ] {
            let (_d, land) = lane_world(&format!("lane-shut-{tag}"));
            log(&land, &lines);
            assert!(owed_after_two_reds(&land, batch, 0), "{tag}");
        }
        let (_d, land) = lane_world("lane-again");
        log(&land, &[OPEN, r#"{"event":"stop","batch":"b1"}"#, OPEN]);
        assert!(!owed_after_two_reds(&land, "b1", 0));
        // 477 T248: a snapshot hold's stop marked open (`lane_log::OPEN_FIELD`) holds a change, not the batch, which runs on
        let (_d, land) = lane_world("lane-held");
        log(
            &land,
            &[OPEN, r#"{"event":"stop","batch":"b1","open":true}"#],
        );
        assert!(!owed_after_two_reds(&land, "b1", 0));
    }

    #[test]
    fn a_run_the_lanes_runner_started_is_left_to_the_lane_and_no_other() {
        let (coordinator, land) = lane_world("lane-runner");
        let lock = common(&land).join("l7r-lane/lane.lock");
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        let me = std::process::id();
        // the lock free: no runner lives, whatever pid the file holds
        std::fs::write(&lock, format!("{me}\n")).unwrap();
        assert!(owed_after_two_reds(&land, "b2", me));
        let _held = l7r_shared::tool::flock_within(&lock, 1.0).unwrap().unwrap();
        // held by a pid that is no ancestor of this run, and by none the file can name
        let mut other = std::process::Command::new("sleep")
            .arg("5")
            .spawn()
            .unwrap();
        std::fs::write(&lock, format!("{}\n", other.id())).unwrap();
        assert!(owed_after_two_reds(&land, "b2", me));
        other.kill().unwrap();
        other.wait().unwrap();
        std::fs::write(&lock, "nobody\n").unwrap();
        assert!(owed_after_two_reds(&land, "b2", me));
        // held by this run's parent, or by this run itself: the runner started it
        std::fs::write(&lock, format!("{}\n", std::os::unix::process::parent_id())).unwrap();
        assert!(!owed_after_two_reds(&land, "b2", me));
        std::fs::write(&lock, format!("{me}\n")).unwrap();
        assert!(!owed_after_two_reds(&land, "b2", me));
        // started by the runner but in another tree, the coordinator's: today's rule
        assert!(owed_after_two_reds(&coordinator, "b2", me));
    }
}

/// THE DEVELOP BRANCH LAYOUT (feature 463 T066, FR-008), from files alone: `<dir>/.git` the common directory; `.worktrees/<role>`
/// each a worktree whose `.git` FILE names its own git directory, whose `commondir` names the common one; the registry naming the
/// coordinator's tree and the lane's. The common directory, canonical, is the answer.
fn layout_world(dir: &Path) -> PathBuf {
    use l7r_shared::builder_pool::{self, Tree, COORDINATOR, LANE};
    let common = dir.join(".git");
    for role in ["coordinator", "b1", "land"] {
        put(dir, &format!(".git/worktrees/{role}/commondir"), "../..\n");
        let gitdir = common.join("worktrees").join(role);
        put(
            dir,
            &format!(".worktrees/{role}/.git"),
            &format!("gitdir: {}\n", gitdir.display()),
        );
    }
    let held = |role: &str, by: &str| Tree {
        tree: dir.join(".worktrees").join(role),
        feature: String::new(),
        tasks: vec![by.to_owned()],
        since: "2026-12-01T00:00:00Z".to_owned(),
    };
    builder_pool::write(
        &common,
        &[held("coordinator", COORDINATOR), held("land", LANE)],
    )
    .unwrap();
    std::fs::canonicalize(common).unwrap()
}

/// Feature 463 T066 (FR-008; T059's T91): in the new layout each tree keeps its OWN record, as `make`'s `--absolute-git-dir` files
/// and the pair guard's `own_git_dir` read it - the coordinator's under `.git/worktrees/coordinator`, never the common directory -
/// but the coordinator's second red gate is owed where every reader of `arbiter-owed.json` looks, the common directory, as the
/// session clone's was - and so is a builder's (463 T93: owed in its own git directory, it was read by nobody).
#[test]
fn in_the_new_layout_the_coordinator_s_second_red_gate_is_owed_in_the_common_directory() {
    let dir = l7r_shared::tempdir::TempDir::new("gate-state-layout");
    let common = layout_world(&dir);
    let coordinator = dir.join(".worktrees/coordinator");
    let b1 = dir.join(".worktrees/b1");
    assert_eq!(
        state_file(&coordinator),
        common.join("worktrees/coordinator/verification-state.json")
    );
    assert_eq!(
        state_file(&b1),
        common.join("worktrees/b1/verification-state.json")
    );
    second_red_gate(&coordinator, 0.0, &Run::default()).unwrap();
    assert!(common.join("arbiter-owed.json").is_file());
    assert!(!common
        .join("worktrees/coordinator/arbiter-owed.json")
        .exists());
    std::fs::remove_file(common.join("arbiter-owed.json")).unwrap();
    second_red_gate(&b1, 0.0, &Run::default()).unwrap();
    assert!(common.join("arbiter-owed.json").is_file());
    assert!(!common.join("worktrees/b1/arbiter-owed.json").exists());
}

/// Feature 463 T066 (FR-008): the lane's stand-down reads the registry, the lane's log and its lock from the common directory in the
/// new layout too: a run in `.worktrees/land` with its batch open is the lane's; the same run in a builder's tree, or where no
/// repository stands, is not.
#[test]
fn in_the_new_layout_the_lane_s_run_is_known_from_its_tree() {
    let dir = l7r_shared::tempdir::TempDir::new("gate-state-layout-lane");
    let common = layout_world(&dir);
    put(
        &common,
        "l7r-lane/lane.jsonl",
        r#"{"event":"batch","batch":"b1","changes":["c1"]}"#,
    );
    let run = Run {
        batch: "b1".to_owned(),
        ..Run::default()
    };
    assert!(lane_run(&dir.join(".worktrees/land"), &run));
    assert!(!lane_run(&dir.join(".worktrees/b1"), &run));
    let bare = l7r_shared::tempdir::TempDir::new("gate-state-no-repository");
    assert!(!lane_run(&bare, &run));
}

/// Feature 463 T91: step 9's move-in puts the clone's record where the coordinator's tree reads it - the layout resolver's home of a
/// [`TREE_RECORDS`](l7r_shared::layout::TREE_RECORDS) record, the coordinator's own git directory - and migration.md's step-9 line
/// for each such record says so, so a doc that sends one into the common directory again is red.
#[test]
fn in_the_new_layout_the_move_in_puts_each_tree_record_where_the_coordinator_reads_it() {
    use l7r_shared::layout::{Layout, TREE_RECORDS};
    let dir = l7r_shared::tempdir::TempDir::new("gate-state-move-in");
    let common = layout_world(&dir);
    let coordinator = dir.join(".worktrees/coordinator");
    let layout = Layout::of(&dir.join(".worktrees/b1")).unwrap();
    assert!(TREE_RECORDS.contains(&super::NAME));
    let home = layout.home_of(super::NAME);
    assert_eq!(state_file(&coordinator), home.join(super::NAME));
    assert_ne!(home, common);

    let doc = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../specs/463-develop-branch-layout/migration.md");
    let text = std::fs::read_to_string(doc).unwrap();
    for name in TREE_RECORDS {
        let named = format!("`{name}`");
        let bucket = text.split("\n- **").find(|b| b.contains(&named));
        let into_own = bucket.is_some_and(|b| b.contains("worktrees/coordinator"));
        assert!(into_own, "{name}: {bucket:?}");
    }
}

/// Feature 463 T93, in the develop branch layout (476 T51 moved it from today's `<clone>-b1`): a builder's tree `.worktrees/b1` (a
/// linked worktree, its own git directory `<checkout>/.git/worktrees/b1`): its second red `make done` is owed in the checkout's
/// common directory, where every reader of `arbiter-owed.json` looks (`checks::common_dir`: the gate's hold, `make arbiter-bundle`,
/// the landing's `gate-held`) - never in its own git directory, where it was read by nobody and the tripwire never fired. The
/// coordinator's is owed there too.
#[test]
fn a_pool_tree_s_second_red_gate_is_owed_where_its_readers_look() {
    let (_keep, dir) = repo("t93-layout");
    let b1 = crate::layout_world::tree(&dir, "b1");
    let common = common(&dir);
    let own = own(&b1);
    assert_ne!(std::fs::canonicalize(&own).unwrap(), common);
    record(&b1, FAILED, "done", &Run::default()).unwrap();
    assert!(!common.join("arbiter-owed.json").exists());
    record(&b1, FAILED, "done", &Run::default()).unwrap();
    assert!(!own.join("arbiter-owed.json").exists());
    // the coordinator's gate and the tree's are both held by the tree's second red
    let held = |at: &Path| l7r_shared::checks::arbiter::blocking(at, "", true).len();
    assert_eq!((held(&dir), held(&b1)), (1, 1));
    std::fs::remove_file(common.join("arbiter-owed.json")).unwrap();
    record(&dir, FAILED, "done", &Run::default()).unwrap();
    record(&dir, FAILED, "done", &Run::default()).unwrap();
    assert!(common.join("arbiter-owed.json").is_file());
}

/// Feature 463 T93: where no repository stands above the tree, the row is owed in its own `.git` as before (the resolver's None).
#[test]
fn with_no_repository_a_second_red_gate_is_owed_in_the_tree_s_own_git_directory() {
    let dir = l7r_shared::tempdir::TempDir::new("gate-state-t93-bare");
    std::fs::write(dir.join(".git"), "no gitdir here\n").unwrap();
    assert_eq!(super::owed_dir(&dir), dir.join(".git"));
}
