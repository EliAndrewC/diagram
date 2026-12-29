// `make repair-moot R= REASON= RULING=ask:<id>` on an integrate repair whose change (a fix-up's commit) staging carries in other code,
// no patch-id matching it, and the round arbiter's ruling, recorded in the coordinator's tree, closing it. Every refusal writes
// nothing.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_task_tree::told::{repo, Told};
use karo_lane::lane_log::{lines_of, mooted};
use karo_queue::builder_queue::repairs::open;
use serde_json::{json, Value};

const REASON: &str = "carried in substance by 477 T520/T521's repair()";
const TRIGGER: &str = "ask:r521-moot";
const WHAT: &str = "The session closes r521 by hand as moot on this ruling.";

// A refused `make repair-moot` case: its variables, its exit code and a line its output holds.
type Case<'a> = (&'a [(&'a str, &'a str)], i32, &'a str);

struct World {
    dir: Told,
    common: PathBuf,
    change: String,
}

fn line(l: &Value) -> String {
    l.to_string() + "\n"
}

// The fix-up's commit on no base, ejected as an integrate repair of an ended batch; `rows` the arbiter's record.
fn world(tag: &str, rows: &[Value]) -> World {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    commit(dir.path(), "rust/base.rs", "fn base() {}\n");
    let base = git(dir.path(), &["rev-parse", "HEAD"]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", &base],
    );
    git(dir.path(), &["update-ref", "refs/heads/staging", &base]);
    commit(dir.path(), "rust/plan_twice.rs", "fn repair_heading() {}\n");
    let change = git(dir.path(), &["rev-parse", "HEAD"]);
    put(dir.path(), ".git/builder-pool.log", "");
    put(
        dir.path(),
        ".git/karo-lane/lane.jsonl",
        &line(
            &json!({"utc": "2026-12-14T18:32:40Z", "event": "eject", "of_batch": "ended-lane-472", "change": change, "repair": "r521", "why": "ended"}),
        ),
    );
    let entry = json!({"utc": "2026-12-14T18:32:40Z", "repair": "r521", "feature": "", "tasks": [], "kind": "integrate", "ejected": [change], "batch": "ended-lane-472", "why": "ended", "units": ["its carry onto staging stops in conflict"], "attempt": "refs/karo/fixup-carry/lane-472"});
    put(dir.path(), ".git/karo-lane/repairs.jsonl", &line(&entry));
    let coordinator = karo_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let text: String = rows.iter().map(line).collect();
    put(
        &coordinator,
        "specs/open/features/477-x/arbiter.jsonl",
        &text,
    );
    World {
        dir,
        common,
        change,
    }
}

// An arbiter's row on that repair, `ruling` its verdict and `what` its words.
fn row(trigger: &str, ruling: &str, what: &str) -> Value {
    json!({"trigger": trigger, "kind": "ask", "unit": "", "asked": "Repair r521 cannot be closed: make repair-moot refuses it with no patch-id match.", "ruling": ruling, "why": "Only the code layout differs.", "what": what})
}

impl World {
    fn pool(&self) -> Vec<Value> {
        lines_of(&self.common.join(karo_text::names::POOL_LOG))
    }

    fn cli(&self, vars: &[(&str, &str)]) -> karo_gate_core::Reply {
        let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
        crate::moot::cli(&self.common, self.dir.path(), &env)
    }
}

// Refused by `R=` alone (no patch-id on any base), closed by `RULING=`: one moot line naming the ruling, the repair no longer open.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.arbiter_ruled_moot.
#[test]
fn a_repair_the_arbiter_ruled_moot_is_closed_on_its_ruling() {
    let w = world("moot-ruled-r521", &[row(TRIGGER, "continue", WHAT)]);
    let alone = w.cli(&[("R", "r521"), ("REASON", REASON)]);
    assert_eq!(alone.code, 1, "{alone:?}");
    assert!(open(&w.common).iter().any(|r| r.id == "r521"));
    let said = w.cli(&[("R", "r521"), ("REASON", REASON), ("RULING", TRIGGER)]);
    assert_eq!(said.code, 0, "{said:?}");
    let named = said
        .stdout
        .contains("r521 answered moot on the round arbiter's ruling ask:r521-moot");
    assert!(named, "{said:?}");
    let last = w.pool().last().cloned().unwrap();
    assert_eq!(last["event"], "moot");
    assert_eq!(last["repair_of"], "r521");
    assert_eq!(last["ruling"], TRIGGER);
    assert_eq!(last["changes"], json!([w.change]));
    assert_eq!(mooted(&w.pool(), "r521"), Some(REASON));
    // The repair was the world's one entry: nothing is left open.
    assert!(open(&w.common).is_empty());
}

// Each refusal names what is missing and writes nothing: the usage, an entry not open, no ruling, a process-fault, a ruling that
// names the repair but not as moot, one that names another repair.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.arbiter_ruled_moot.
#[test]
fn each_refusal_names_what_is_missing_and_writes_nothing() {
    let rows = [
        row(TRIGGER, "continue", WHAT),
        row("ask:r521-fault", "process-fault", WHAT),
        row(
            "ask:r521-other",
            "continue",
            "Brief r521 again with its attempt file.",
        ),
        row("ask:r5210-moot", "accept", "Close r5210 by hand as moot."),
    ];
    let w = world("moot-ruled-refused", &rows);
    let cases: [Case; 8] = [
        (
            &[("REASON", REASON), ("RULING", TRIGGER)],
            2,
            "make repair-moot R=<repair id",
        ),
        (
            &[("R", "r521"), ("REASON", "moot"), ("RULING", TRIGGER)],
            2,
            "RULING=ask:",
        ),
        (
            &[("R", "r521"), ("REASON", REASON), ("RULING", "r521-moot")],
            2,
            "RULING=ask:",
        ),
        (
            &[("R", "r521"), ("REASON", REASON), ("RULING", "ask: ")],
            2,
            "RULING=ask:",
        ),
        (
            &[("R", "r9"), ("REASON", REASON), ("RULING", TRIGGER)],
            1,
            "r9 is not an open repair",
        ),
        (
            &[
                ("R", "r521"),
                ("REASON", REASON),
                ("RULING", "ask:r521-none"),
            ],
            1,
            "no ruling of the round arbiter holds the trigger ask:r521-none",
        ),
        (
            &[
                ("R", "r521"),
                ("REASON", REASON),
                ("RULING", "ask:r521-fault"),
            ],
            1,
            "is process-fault, which closes no repair",
        ),
        (
            &[
                ("R", "r521"),
                ("REASON", REASON),
                ("RULING", "ask:r521-other"),
            ],
            1,
            "does not rule r521 moot",
        ),
    ];
    for (vars, code, says) in cases {
        let said = w.cli(vars);
        assert_eq!(said.code, code, "{vars:?} {said:?}");
        assert!(said.stderr.contains(says), "{vars:?} {said:?}");
    }
    let other = w.cli(&[
        ("R", "r521"),
        ("REASON", REASON),
        ("RULING", "ask:r5210-moot"),
    ]);
    let refused = other.stderr.contains("does not rule r521 moot");
    assert!(refused, "{other:?}");
    assert!(w.pool().is_empty());
}

// Answered once, the repair is not open, and a second close is refused.
#[test]
fn a_repair_already_closed_is_not_closed_again() {
    let w = world("moot-ruled-twice", &[row(TRIGGER, "accept", WHAT)]);
    let vars = [("R", "r521"), ("REASON", REASON), ("RULING", TRIGGER)];
    assert_eq!(w.cli(&vars).code, 0);
    let again = w.cli(&vars);
    assert_eq!(again.code, 1, "{again:?}");
    assert_eq!(w.pool().len(), 1);
}

// A repair whose change handed in a task names it to tick; a pool's log that cannot be written refuses naming it.
#[test]
fn its_handed_tasks_are_named_and_an_unwritable_log_refuses() {
    let w = world("moot-ruled-handed", &[row(TRIGGER, "continue", WHAT)]);
    let done = json!({"utc": "2026-12-14T18:00:00Z", "event": "done", "handed_in": true, "detail": "477 T520", "commit": w.change, "tree": "/t"});
    put(w.dir.path(), ".git/builder-pool.log", &line(&done));
    let said = w.cli(&[("R", "r521"), ("REASON", REASON), ("RULING", TRIGGER)]);
    assert_eq!(said.code, 0, "{said:?}");
    let ticks = said
        .stdout
        .contains("make tick now takes its tasks: 477 T520");
    assert!(ticks, "{said:?}");
    let v = world("moot-ruled-unwritable", &[row(TRIGGER, "continue", WHAT)]);
    let log = v.common.join(karo_text::names::POOL_LOG);
    std::fs::remove_file(&log).unwrap();
    std::fs::create_dir(&log).unwrap();
    let refused = v.cli(&[("R", "r521"), ("REASON", REASON), ("RULING", TRIGGER)]);
    assert_eq!(refused.code, 1, "{refused:?}");
    assert!(refused.stderr.contains("builder-pool.log"), "{refused:?}");
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.arbiter_ruled_moot.
#[test]
fn the_word_moot_is_read_whole_and_any_case() {
    assert!(super::says_moot("Close it as Moot."));
    assert!(!super::says_moot("it was mooted"));
    // The command's name is no ruling: "make repair-moot refuses r521" rules nothing moot.
    assert!(!super::says_moot(
        "make repair-moot refuses r521; brief it again"
    ));
}
