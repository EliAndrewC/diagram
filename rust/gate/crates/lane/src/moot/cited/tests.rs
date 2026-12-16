// `make repair-moot R= REASON=` (477 T653) on r576's shape: an arbiter's repair whose ruling asks work of the change (its re-land
// with more), the change only reverted on main, and a commit on `staging` naming the repair and citing the ruling it answers - as
// f4f28d1ef5 ("... (repair r576: ...) - applied from refs/l7r/hand-in/477-T620 by the round arbiter's rulings ask:r576-land-from-ref
// and ask:r576-apply-plan-conflict") does. Red on staging's 0977d3d99a: refused "r60 carries the round arbiter's ruling, which may
// ask what no commit on main answers", as r576's moot was at 18:0xZ on 2026-12-16. Every refusal writes nothing.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use l7r_gate_core::Reply;
use l7r_shared::builder_queue::repairs::open;
use l7r_shared::lane_log::{lines_of, mooted};
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

const REASON: &str = "its re-land stands on staging, applied on the arbiter's ruling";
const TRIGGER: &str = "ask:r60-land-from-ref";
const UNIT: &str =
    "continue: Put T01's change back onto develop, and in the same change register its constant.";

struct World {
    dir: TempDir,
    common: PathBuf,
    coordinator: PathBuf,
}

fn line(l: &Value) -> String {
    l.to_string() + "\n"
}

// T01's change on main and reverted there; its arbiter's repair r60 filed and ejected; the arbiter's record in the coordinator's
// tree holding `rows`.
fn world(tag: &str, rows: &[Value]) -> World {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    commit(dir.path(), "specs/464-x/tasks.md", "- [ ] T01 a task\n");
    commit(dir.path(), "rust/a.rs", "fn a() {\n    one();\n}\n");
    let change = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["revert", "--no-edit", &change]);
    let main = git(dir.path(), &["rev-parse", "HEAD"]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", &main],
    );
    git(dir.path(), &["update-ref", "refs/heads/staging", &main]);
    put(dir.path(), ".git/builder-pool.log", "");
    let eject = json!({"utc": "2026-12-16T16:10:24Z", "event": "eject", "of_batch": "lane-554", "change": change, "repair": "r60", "why": "arbiter"});
    put(dir.path(), ".git/l7r-lane/lane.jsonl", &line(&eject));
    let entry = json!({"utc": "2026-12-16T16:10:24Z", "repair": "r60", "feature": "464-x", "tasks": ["T01"], "kind": "fix", "ejected": [change], "batch": "lane-554", "why": "arbiter", "units": [UNIT], "attempt": "ask:lane-464-T01"});
    put(dir.path(), ".git/l7r-lane/repairs.jsonl", &line(&entry));
    let coordinator = crate::layout_world::coordinator_tree(dir.path());
    let text: String = rows.iter().map(line).collect();
    put(&coordinator, "specs/464-x/arbiter.jsonl", &text);
    World {
        dir,
        common,
        coordinator,
    }
}

fn row(trigger: &str, ruling: &str) -> Value {
    json!({"trigger": trigger, "kind": "ask", "unit": "", "asked": "May the session apply r60's built work onto staging?", "ruling": ruling, "why": "The work is built and checked.", "what": "Apply it onto staging as a filing."})
}

impl World {
    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn pool(&self) -> Vec<Value> {
        lines_of(&self.common.join(l7r_shared::builder_queue::LOG))
    }

    // A commit of `message` on `branch` (moved to it), its parent that branch's tip.
    fn commit_on(&self, branch: &str, message: &str) -> String {
        let root = self.root();
        git(root, &["checkout", "-q", "--detach", branch]);
        put(
            root,
            "rust/a.rs",
            &format!("fn a() {{\n    one();\n}}\n// {message}\n"),
        );
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", message]);
        let sha = git(root, &["rev-parse", "HEAD"]);
        git(root, &["update-ref", branch, &sha]);
        sha
    }

    // `make repair-moot R=<id> REASON=` run from the coordinator's tree.
    fn moot(&self, id: &str) -> Reply {
        let vars = [("R", id), ("REASON", REASON)];
        let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
        crate::lane::cli(
            &["moot".to_owned()],
            &self.coordinator,
            Path::new("/nonexistent"),
            &env,
        )
    }

    fn refused(&self, says: &str) {
        let before = self.pool();
        let r = self.moot("r60");
        assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
        assert!(r.stderr.contains(says), "{}", r.stderr);
        assert_eq!(self.pool(), before);
    }
}

#[test]
fn an_arbiter_s_repair_a_staging_commit_names_citing_its_ruling_is_moot() {
    let w = world("moot-cited", &[row(TRIGGER, "continue")]);
    let msg = format!("464 T01: the change re-landed (repair r60) - applied from refs/l7r/hand-in/464-T01 by the round arbiter's ruling {TRIGGER}");
    let sha = w.commit_on("refs/heads/staging", &msg);
    assert!(open(&w.common).iter().any(|r| r.id == "r60"));
    let r = w.moot("r60");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let said = format!(
        "r60 answered moot (cited by {} on staging, the round arbiter's ruling {TRIGGER})",
        &sha[..10]
    );
    assert!(r.stdout.contains(&said), "{}", r.stdout);
    let pool = w.pool();
    assert_eq!(mooted(&pool, "r60"), Some(REASON));
    let last = pool.last().unwrap();
    assert_eq!(last["cited_by"], sha);
    assert_eq!(last["ruling"], TRIGGER);
    assert!(open(&w.common).is_empty());
}

#[test]
fn a_commit_on_main_citing_an_accept_ruling_closes_it_too() {
    let w = world("moot-cited-main", &[row(TRIGGER, "accept")]);
    let msg = format!("464 T01 re-landed, repair r60, on {TRIGGER}.");
    w.commit_on("refs/remotes/origin/main", &msg);
    assert_eq!(w.moot("r60").code, 0);
}

#[test]
fn a_commit_that_does_not_name_the_repair_and_cite_a_closing_ruling_answers_nothing() {
    let w = world(
        "moot-cited-refused",
        &[row(TRIGGER, "process-fault"), row("ask:r60-other", "")],
    );
    let says = "carries the round arbiter's ruling";
    w.refused(says);
    // another repair's id, a word inside another; a ruling no row records; one with no verdict; a process fault
    w.commit_on(
        "refs/heads/staging",
        &format!("464 T01: repair r600 on {TRIGGER}"),
    );
    w.commit_on(
        "refs/heads/staging",
        "464 T01: repair r60 on ask:r60-unrecorded",
    );
    w.commit_on("refs/heads/staging", "464 T01: repair r60 on ask:r60-other");
    w.commit_on(
        "refs/heads/staging",
        "464 T01: repair r60, cited as ask: alone",
    );
    w.commit_on(
        "refs/heads/staging",
        &format!("464 T01: repair r60 on {TRIGGER}"),
    );
    w.refused("no commit on staging or origin/main since its filing names r60 and cites a continue or accept ruling");
}

#[test]
fn a_commit_on_no_base_answers_nothing() {
    let w = world("moot-cited-side", &[row(TRIGGER, "continue")]);
    git(
        w.root(),
        &["update-ref", "refs/heads/side", "refs/heads/staging"],
    );
    w.commit_on(
        "refs/heads/side",
        &format!("464 T01: repair r60 on {TRIGGER}"),
    );
    w.refused("carries the round arbiter's ruling");
}

#[test]
fn an_unwritable_log_writes_nothing_and_says_so() {
    let w = world("moot-cited-unwritable", &[row(TRIGGER, "continue")]);
    w.commit_on(
        "refs/heads/staging",
        &format!("464 T01: repair r60 on {TRIGGER}"),
    );
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    std::fs::remove_file(&log).unwrap();
    std::fs::create_dir_all(&log).unwrap();
    let r = w.moot("r60");
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.contains("repair-moot: "), "{}", r.stderr);
}

// The ejected change's own hand-in on the pool's log: the moot names its tasks for the tick.
#[test]
fn a_moot_names_the_handed_in_tasks_make_tick_now_takes() {
    let w = world("moot-cited-handed", &[row(TRIGGER, "continue")]);
    let change = open(&w.common)[0].changes[0].clone();
    let done = json!({"utc": "2026-12-16T16:00:00Z", "event": "done", "tree": "/t", "detail": "464 T01", "commit": change, "handed_in": true});
    put(w.root(), ".git/builder-pool.log", &line(&done));
    w.commit_on(
        "refs/heads/staging",
        &format!("464 T01: repair r60 on {TRIGGER}"),
    );
    let r = w.moot("r60");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout
            .contains(" - make tick now takes its tasks: 464 T01"),
        "{}",
        r.stdout
    );
}
