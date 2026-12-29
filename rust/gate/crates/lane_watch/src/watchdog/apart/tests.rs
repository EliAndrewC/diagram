// The watchdog's reads made by a child: how one is asked and its failure told, what the watchdog makes of the answers, and each read made
// over a scratch clone.

use std::cell::RefCell;
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_gate_task_tree::told;
use serde_json::{json, Value};

use super::super::{line, said, stall, Finding};
use super::{
    answer, child, cli, Asked, HandIn, Open, BUILDS, DISPATCH, DUE, FAILS, HEARTBEAT, IDLE, KIND,
    LINE, OFFER, PICK, STALLS, TURNS, UNHELD, WAITING,
};

// [`child`]'s answer where the program it starts ends with `code` (a wait status) and prints `out` and `err`; and the command it started.
fn asked(code: i32, out: &str, err: &str) -> (Result<Value, String>, Vec<String>) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (told, out, err) = (Rc::clone(&seen), out.to_owned(), err.to_owned());
    let was = karo_os::spawn::answering(Some(Rc::new(move |c: &Command, _: &str| {
        let words = std::iter::once(c.get_program()).chain(c.get_args());
        *told.borrow_mut() = words.map(|w| w.to_string_lossy().into_owned()).collect();
        Some(Output {
            status: ExitStatus::from_raw(code),
            stdout: out.clone().into_bytes(),
            stderr: err.clone().into_bytes(),
        })
    })));
    let got = child(PICK);
    karo_os::spawn::answering(was);
    let command = seen.borrow().clone();
    (got, command)
}

// Would catch: another build asked than the one that runs, or a child that failed read as one that found nothing.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_child_is_this_program_and_its_failure_is_an_error() {
    let (got, command) = asked(0, "[1]\n", "");
    assert_eq!(got, Ok(json!([1])));
    assert_eq!(
        command,
        ["/proc/self/exe", "lane", "watchdog", "ask", "pick"]
    );
    let failed = asked(2 << 8, "", "one\ntwo\n").0.unwrap_err();
    assert_eq!(failed, "exit status: 2: two");
    let killed = asked(9, "", "").0.unwrap_err();
    assert_eq!(killed, "signal: 9 (SIGKILL): it said nothing");
    let never = super::printed(Err(std::io::Error::other("no memory"))).unwrap_err();
    assert_eq!(never, "it could not start: no memory");
    let torn = asked(0, "[1", "").0.unwrap_err();
    assert!(torn.starts_with("its answer could not be read: "), "{torn}");
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn an_answer_is_read_back_as_it_was_found() {
    let one = Finding {
        kind: stall::TIER_RED,
        line: "watchdog: red".to_owned(),
        evidence: json!({"key": "k"}),
    };
    let ask = |what: &str| match what {
        STALLS => Ok(said(&[one.clone(), one.clone()]).into()),
        UNHELD => Ok(
            json!([{"id": "r1", "why": "ready", "since": 5.0}, {"id": "r2", "why": "x", "since": null}]),
        ),
        OFFER => Ok(json!(["477 T5"])),
        DISPATCH => Ok(json!(["a line", "/b/9.md"])),
        WAITING => Ok(json!([HandIn {
            feature: "477".to_owned(),
            tasks: vec!["T1".to_owned()],
            commit: "aa".to_owned(),
            at: String::new(),
            repair_of: None,
            build_half: false
        }])),
        BUILDS => Ok(json!([true])),
        DUE => Ok(json!([[3, "resume it"]])),
        HEARTBEAT => Ok(json!([{"why": "heartbeat"}])),
        _ => Ok(Value::Null),
    };
    let a = Asked::new(&ask);
    assert_eq!(a.findings(STALLS), [one.clone(), one.clone()]);
    assert!(a.findings(PICK).is_empty());
    let owed = ("a line".to_owned(), "/b/9.md".to_owned());
    assert_eq!(a.dispatch(), Some(owed));
    assert_eq!(a.waiting()[0].commit, "aa");
    assert_eq!(a.due(), [(3, "resume it".to_owned())]);
    assert_eq!(a.heartbeat(), Some(json!({"why": "heartbeat"})));
    assert!(a.builds());
    assert!(!Asked::new(&|_| Err(String::new())).builds());
    let open = |id: &str, why: &str, since| Open {
        id: id.to_owned(),
        why: why.to_owned(),
        since,
    };
    assert_eq!(
        a.unheld(),
        [open("r1", "ready", Some(5.0)), open("r2", "x", None)]
    );
    let t = told::dir("lane-watchdog-apart-offer");
    assert_eq!(a.offer(t.path()), ["477 T5"]);
}

// A read that goes on failing is said, and not a passing one: once within the hour, naming each such read. Would catch a check that finds
// nothing because it could not look.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_read_that_goes_on_failing_is_a_finding() {
    let well = std::cell::Cell::new(false);
    let ask = |what: &str| match what {
        IDLE if well.get() => Ok(json!([])),
        _ => Err("signal: 9".to_owned()),
    };
    let a = Asked::new(&ask);
    for _ in 1..FAILS {
        assert!(a.findings(IDLE).is_empty() && a.findings(LINE).is_empty());
        assert_eq!(a.failed(&[], 0.0), None);
    }
    let _ = (a.findings(IDLE), a.findings(LINE));
    let f = a.failed(&[], 0.0).unwrap();
    assert_eq!(
        (f.kind, &f.evidence),
        (KIND, &json!({"reads": ["idle", "line"]}))
    );
    let both = "idle (3 times, last signal: 9); line (3 times, last signal: 9) - by hand: scripts/gates/karo-gate.sh lane watchdog ask idle";
    assert!(f.line.contains(both), "{}", f.line);
    // said within the hour, then again; one that answers is no longer among them
    let log = [json!({"event": "wake", "t": 100.0, "found": [{"kind": KIND}]})];
    assert_eq!(a.failed(&log, 100.0 + stall::AGAIN_S - 1.0), None);
    well.set(true);
    let _ = a.findings(IDLE);
    let later = a.failed(&log, 100.0 + stall::AGAIN_S).unwrap();
    assert_eq!(later.evidence, json!({"reads": ["line"]}));
}

fn shown(_: &std::path::Path) -> line::Shown {
    line::Shown::default()
}

// Each read as the child makes it, over a clone with a repair filed and nothing else on the lane.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn each_read_is_answered_and_any_other_is_an_error() {
    let t = told::repo("lane-watchdog-apart");
    let common = &t.path().join(".git");
    let lane = karo_text::names::lane_dir(common);
    std::fs::create_dir_all(&lane).unwrap();
    let (utc, sha) = ("2026-12-07T14:05:26Z", "e".repeat(40));
    let filed = json!({"utc": utc, "repair": "r9", "feature": "", "tasks": [], "kind": "integrate", "ejected": [sha], "batch": "lane-1", "why": "conflict"});
    std::fs::write(lane.join(crate::repairs::FILE), format!("{filed}\n")).unwrap();
    let eject = json!({"batch": "lane-1", "change": sha, "repair": "r9", "why": "conflict"});
    crate::log::append(common, utc, "eject", &eject).unwrap();
    let none = |_: &str| None;
    for what in [
        BUILDS, PICK, IDLE, STALLS, LINE, DISPATCH, DUE, OFFER, WAITING, HEARTBEAT,
    ] {
        let got = answer(common, &none, &shown, what);
        assert!(got.as_ref().is_ok_and(Value::is_array), "{what}: {got:?}");
    }
    let open = answer(common, &none, &shown, UNHELD).unwrap();
    assert_eq!(open[0]["id"], "r9", "{open}");
    let item = json!({"note": "resume it", "when": "2026-12-01", "state": "open"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{item}\n")).unwrap();
    let due = answer(common, &none, &shown, DUE).unwrap();
    assert_eq!(due[0][0], 1, "{due}");
    let printed = cli(common, &none, &shown, IDLE);
    assert_eq!((printed.stdout.as_str(), printed.code), ("[]\n", 0));
    let other = cli(common, &none, &shown, "x");
    assert_eq!(
        (other.stderr.as_str(), other.code),
        ("watchdog: no such read: x\n", 2)
    );
}

// The heartbeat's read where `staging` stands ahead of `develop` past the ceiling: the fields of its line.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_heartbeat_due_is_answered_with_its_fields() {
    let t = told::dir("lane-watchdog-apart-heartbeat");
    let git = |args: &[&str]| {
        let mut c = Command::new("git");
        c.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
        let done = karo_os::spawn::output(c.args(args).current_dir(t.path())).unwrap();
        assert!(done.status.success(), "{args:?}: {done:?}");
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "main"]);
    git(&["update-ref", "refs/heads/develop", "HEAD"]);
    git(&["commit", "-q", "--allow-empty", "-m", "validated"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let env = |n: &str| (n == karo_lane::lane_wake::heartbeat::KNOB).then(|| "0.001".to_owned());
    let due = answer(&t.path().join(".git"), &env, &shown, HEARTBEAT).unwrap();
    let said = due[0].to_string();
    assert!(said.contains("staging 1 commit(s) ahead of develop"));
}

// The count of the session's turns finds nothing and keeps the counts, of the transcript the environment names; with none, it keeps none.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_count_of_the_turns_is_kept_by_a_child() {
    let t = told::repo("lane-watchdog-apart-turns");
    let common = &t.path().join(".git");
    std::fs::create_dir_all(karo_text::names::lane_dir(common)).unwrap();
    let counts = karo_text::names::lane_dir(common).join(crate::turns::FILE);
    assert_eq!(answer(common, &|_| None, &shown, TURNS), Ok(json!([])));
    assert!(!counts.exists());
    let of = t.path().join(".claude/projects/x");
    std::fs::create_dir_all(&of).unwrap();
    let typed = json!({"type": "user", "timestamp": "2026-12-24T12:00:00Z", "origin": {"kind": "human"}, "message": {"content": "Go on"}});
    std::fs::write(of.join("s1.jsonl"), format!("{typed}\n")).unwrap();
    let env = |n: &str| match n {
        "HOME" => Some(t.path().display().to_string()),
        "CLAUDE_CODE_SESSION_ID" => Some("s1".to_owned()),
        _ => None,
    };
    assert_eq!(answer(common, &env, &shown, TURNS), Ok(json!([])));
    assert!(std::fs::read_to_string(&counts)
        .unwrap()
        .contains("\"gm\":1"));
    std::fs::remove_file(&counts).unwrap();
    std::fs::create_dir(&counts).unwrap();
    assert!(answer(common, &env, &shown, TURNS).is_err());
}

// A whole watch asks each of these reads of its child and makes none itself. Would catch the ranking, or a log parsed whole, back in the
// process that lives for days.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_watch_makes_none_of_these_reads_itself() {
    let t = told::repo("lane-watchdog-apart-watch");
    let common = &t.path().join(".git");
    std::fs::create_dir_all(karo_text::names::lane_dir(common)).unwrap();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" | "LANE_DEAD_GRACE_S" => Some("0".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        _ => None,
    };
    let seen = RefCell::new(Vec::new());
    let ask = |what: &str| {
        seen.borrow_mut().push(what.to_owned());
        Err("no".to_owned())
    };
    let _host = crate::real::described::host(|_| {});
    let woke = super::super::cli(common, &env, &ask);
    assert!(woke.stdout.contains("goes on failing"), "{woke:?}");
    let mut asked = seen.into_inner();
    asked.sort();
    asked.dedup();
    assert_eq!(
        asked,
        [DISPATCH, DUE, HEARTBEAT, IDLE, LINE, OFFER, PICK, STALLS, TURNS, UNHELD, WAITING]
    );
}
