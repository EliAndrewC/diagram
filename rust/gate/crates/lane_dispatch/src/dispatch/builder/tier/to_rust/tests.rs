// A repair of the tier's given back by its light builder (r724, 2026-12-26) is started again in a Rust tree, waking no one. Would catch
// the end of such a builder read without its report: the session woken, and the light tree held against every later brief.

use std::path::{Path, PathBuf};

use karo_lane::lane_wake::take_unread;
use karo_lane::tiers::{set, LANE_DISPATCH};
use karo_queue::builder_queue::light::BACK;
use serde_json::{json, Value};

use super::super::tests::{env_of, repo, shell, BY};
use super::super::{stranded, wake, AGENT, BRIEF};
use super::to_rust;
use crate::dispatch::builder::FIELD;
use crate::dispatch::run::one_path;
use crate::dispatch::stand::Stand;
use crate::log;

const SENT: &str = "2026-12-03T10:10:00Z";
const NOW: &str = "2026-12-03T11:00:00Z";
const STEP: &str = "RUNNER: a Rust builder takes it";

// Repair r1 with a builder of the runner's gone from `tree`, its report `report` where it wrote one: the stand, its common directory, the
// file the next brief is recorded in, and the runner's environment, whose brief names the pool tree `pool-t5`.
fn gone(
    tag: &str,
    tree: &str,
    report: Option<&str>,
) -> (Stand, PathBuf, PathBuf, impl Fn(&str) -> Option<String>) {
    let (t, common) = repo(tag);
    t.real_locks();
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let rust = t.path().join("pool-t5");
    std::fs::create_dir_all(&rust).unwrap();
    let asked = t.path().join("asked");
    let env = env_of("true".to_owned(), shell(t.path(), &asked, &rust));
    let owed = json!({"tier": "check", "id": "check-7", "repair": "r1", "line": "lane: check-7 red", "moved": true, "pid": 4_294_967_000_u64, "agent_log": "/a/1.log", FIELD: tree, BRIEF: "make old", AGENT: "check-7-r1"});
    log::append(&common, SENT, "owed", &owed).unwrap();
    if let Some(text) = report {
        write(&common, text);
    }
    (t, common, asked, env)
}

fn write(common: &Path, text: &str) {
    let at = common.join("karo-reports/468-T5-r1.md");
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn backs(common: &Path) -> Vec<Value> {
    karo_lane::lane_log::lines_with(&common.join(karo_text::names::POOL_LOG), &[BACK])
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_repair_its_light_builder_gives_back_is_started_in_a_rust_tree_and_wakes_no_one() {
    let said = format!("STATE: r1; STOP POINT NOT met: it is code\nFOR THE SESSION: {STEP}\n");
    let (t, common, asked, env) = gone("s1785-back", "/pool/light3", Some(&said));
    let proc = &crate::dispatch::proc();
    // its turn held by another path: left to that
    let held = one_path::turn(&common, "r1", 0.0);
    assert!(to_rust(&common, &env, NOW, proc).is_empty());
    drop(held);
    let made = to_rust(&common, &env, NOW, proc);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0][FIELD], json!(t.path().join("pool-t5")));
    assert_eq!(made[0]["line"], "lane: check-7 red");
    let brief = "make builder-brief T=T5 F=468 KIND=fix REPAIR=r1";
    assert_eq!(std::fs::read_to_string(&asked).unwrap(), brief);
    let given = backs(&common);
    assert_eq!(given.len(), 1);
    assert_eq!(
        (&given[0]["feature"], &given[0]["tasks"]),
        (&json!("468"), &json!(["T5"]))
    );
    assert!(take_unread(&common).is_empty());
    // the Rust builder's own end with nothing handed in wakes as before, whatever step its report names
    write(&common, &said);
    assert!(to_rust(&common, &env, NOW, proc).is_empty());
    assert_eq!(wake(&common, NOW, proc).len(), 1);
    assert_eq!(take_unread(&common).len(), 1);
}

// Cut after the step and before the new start, the line still names the light builder: the next pass starts the repair, the step
// logged once. So is one whose hand-in was turned back, with no report at all.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_repair_given_back_but_not_started_is_started_by_the_next_pass() {
    let said = format!("STATE: r1; stopped before building: code\nFOR THE SESSION: {STEP}\n");
    for report in [Some(said.as_str()), None] {
        let tag = format!("s1785-cut-{}", report.is_some());
        let (_t, common, _, env) = gone(&tag, "/pool/light3", report);
        let line = json!({"utc": "2026-12-03T10:50:00Z", "event": BACK, "tree": "/pool/light3", "detail": "468 T5", "feature": "468", "tasks": ["T5"]});
        karo_gate_task_tree::builder_tree::log_in(&common, &line);
        assert_eq!(
            to_rust(&common, &env, NOW, &crate::dispatch::proc()).len(),
            1
        );
        assert_eq!(backs(&common).len(), 1);
        assert!(take_unread(&common).is_empty());
    }
}

// What else the report asks still wakes the session; a light builder that gives nothing back, a report older than its builder, and
// a Rust tree's builder start nothing.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn an_ask_beside_the_step_is_said_and_no_step_starts_nothing() {
    let proc = &crate::dispatch::proc();
    let both = format!("STATE: r1; NOT met: code\nFOR THE SESSION:\n- {STEP}\n- decide S8\n");
    let (_t, common, _, env) = gone("s1785-ask", "/pool/light3", Some(&both));
    assert_eq!(to_rust(&common, &env, NOW, proc).len(), 1);
    let told = take_unread(&common);
    assert_eq!(told.len(), 1);
    let alone = told[0].contains("decide S8") && !told[0].contains("RUNNER");
    assert!(alone, "{told:?}");
    let none = "STATE: r1; NOT met: lost\nFOR THE SESSION: nothing owed\n";
    for (tag, tree, report) in [
        ("s1785-none", "/pool/light3", none),
        ("s1785-rust", "/pool/b3", both.as_str()),
    ] {
        let (_t, common, asked, env) = gone(tag, tree, Some(report));
        assert!(to_rust(&common, &env, NOW, proc).is_empty());
        assert!(!asked.exists() && backs(&common).is_empty());
        assert_eq!(stranded(&common, proc).len(), 1);
    }
    let (_t, common, _, env) = gone("s1785-stale", "/pool/light3", Some(&both));
    let at = common.join("karo-reports/468-T5-r1.md");
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1);
    let f = std::fs::File::options().write(true).open(at).unwrap();
    f.set_modified(old).unwrap();
    assert!(to_rust(&common, &env, NOW, proc).is_empty());
    let closed = json!({"repair": "r9", FIELD: "/pool/light3"});
    assert!(!crate::dispatch::run::steps::given_back(
        &common, &env, NOW, &closed
    ));
}
