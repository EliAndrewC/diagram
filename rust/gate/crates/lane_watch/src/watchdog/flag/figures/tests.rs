// `make slow-run` over a clone that holds the recorded promotion checks of 2026-12-25: its figures, an answer taken and one refused, a mark.

use std::path::{Path, PathBuf};

use karo_gate_task_tree::told;
use serde_json::json;

use super::super::super::twice::tests::{checks, recorded};
use super::super::super::{lines, record};
use super::*;

const NOW: &str = "2026-12-25T20:50:00Z";

fn at(s: &str) -> f64 {
    karo_os::iso::parse(s).unwrap()
}

// A clone `<dir>/.git` with the recorded builds in its event log, made in its own check tree, and the recorded starts in the lane's.
pub fn clone(dir: &Path) -> (PathBuf, PathBuf) {
    let common = dir.join(".git");
    let events = common.join("karo-events");
    std::fs::create_dir_all(&events).unwrap();
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(lane.join(crate::ask::ATTEMPTS)).unwrap();
    let tree = karo_text::layout::Layout::from_common(&common).role_tree("check");
    let rows: Vec<String> = recorded()
        .iter()
        .map(|b| {
            let (t0, t1) = (stamp(b.from), stamp(b.to));
            json!({"ev": "Phase", "step": b.step, "t0": t0, "t1": t1, "t": t1, "code": 0, "make": b.make, "clone": tree, "run": b.run,
                "crates": b.crates, "compiled": b.compiled})
            .to_string()
        })
        .collect();
    std::fs::write(events.join("a.jsonl"), rows.join("\n")).unwrap();
    let starts: Vec<String> = checks().iter().map(ToString::to_string).collect();
    std::fs::write(crate::log::path(&common), starts.join("\n") + "\n").unwrap();
    (common, events)
}

fn ask(at_: (&Path, &Path), words: &[(&str, &str)], now: f64) -> Reply {
    let env = |k: &str| {
        let found = words.iter().find(|(n, _)| *n == k);
        found.map(|(_, v)| (*v).to_owned())
    };
    cli(at_.0, at_.1, &env, now)
}

fn flag(common: &Path, run: &str, twice_s: f64) {
    let e = json!({"flag": run, "twice": 77, "twice_s": twice_s});
    let wake =
        json!({"event": "wake", "t": 1.0, "found": [{"kind": "compiled-twice", "evidence": e}]});
    record(common, &wake).unwrap();
}

// Catches a question with no figure: each of the six answered for check-4027, asked by its flag alone.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn each_question_has_a_figure() {
    let t = told::dir("slow-run-figures");
    let (common, events) = clone(t.path());
    let at_ = (common.as_path(), events.as_path());
    flag(&common, "check-4027", 1.0);
    let log = karo_text::names::lane_dir(&common).join(crate::ask::ATTEMPTS);
    let out = "x: waiting on a compiler token, 90 s so far\nerror: one\nBUILT TWICE: a's own build compiled 2 package(s) again after the \
               joined build: lane (`x` in its own alone), and what is built on it.\n";
    std::fs::write(log.join("check-4027.log"), out).unwrap();
    let got = ask(at_, &[], at(NOW));
    assert_eq!(got.code, 0, "{}", got.stderr);
    for want in [
        "slow-run: check-4027, its builds from 2026-12-25T20:10:",
        "1. What should it take, and what did it? one compile of each of its ",
        "2. Was anything compiled twice? 1",
        "the library built twice: lane (`x` in its own alone)",
        "3. Which change made the rest compile, and how far does it reach? not known for this run",
        "4. Have the last runs in this tree been so too? check-4026 21 min, 15.7 of them twice; check-4025 24 min, 15.7 of them twice; check-4024 ",
        "5. Did it fail or wait in place of working? a red: error: one; 1 wait(s) for a compiler place, 1.5 min at least",
        "6. Which task mends it, or why is none owed? The last answers: none yet",
        "Answer: make slow-run RUN=check-4027 CAUSE=",
    ] {
        assert!(got.stdout.contains(want), "{want}\n{}", got.stdout);
    }
    // an ordinary run, the first of the day: nothing twice, nothing before it
    let first = ask(at_, &[("SLOW_RUN", "check-4019")], at(NOW)).stdout;
    assert!(first.contains("2. Was anything compiled twice? no crate\n"),);
    assert!(first.contains("none in the last day") && first.contains("no red"),);
}

// The answer is held to the rows, and to the flag's own count where the rows are gone; the answers and marks are then read back.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn an_answer_is_held_to_the_count_and_read_back() {
    let t = told::dir("slow-run-answer");
    let (common, events) = clone(t.path());
    let at_ = (common.as_path(), events.as_path());
    let why = ("WHY", "a base library was changed");
    let big = [
        ("SLOW_RUN", "check-4027"),
        ("CAUSE", "big-change"),
        why,
        ("NO_TASK", "it happens once"),
    ];
    flag(&common, "check-4027", 1.0);
    let no = ask(at_, &big, at(NOW));
    assert_eq!(no.code, 2);
    assert!(
        no.stderr.contains("not a big change alone - 1"),
        "{}",
        no.stderr
    );
    // the rows are gone, and the flag's count still stands
    flag(&common, "b2-7", 600.0);
    let gone = [("SLOW_RUN", "b2-7"), big[1], why, big[3]];
    let no = ask(at_, &gone, at(NOW)).stderr;
    assert!(no.contains("77 crate(s) were compiled twice, 10.0 minutes: its flag's count"),);
    let lost = ask(at_, &[("SLOW_RUN", "b2-7")], at(NOW));
    assert!(lost.code == 1 && lost.stderr.contains("no build of b2-7"));
    let yes = [
        ("SLOW_RUN", "check-4027"),
        ("CAUSE", "compiled-twice"),
        why,
        ("TASK", "S1628"),
    ];
    let yes = ask(at_, &yes, at(NOW));
    assert!(yes
        .stdout
        .starts_with("slow-run: check-4027 recorded - 2 flag(s), 1 with no answer"),);
    let none = [
        ("SLOW_RUN", "b2-7"),
        ("CAUSE", "other"),
        why,
        ("NO_TASK", "a trial of ours"),
    ];
    assert_eq!(ask(at_, &none, at(NOW)).code, 0);
    let read = ask(at_, &[("SLOW_RUN", "check-4027")], at(NOW)).stdout;
    let want = "The last answers: b2-7 other (a trial of ours); check-4027 compiled-twice (S1628)";
    assert!(read.contains(want), "{read}");
    // with every flag answered the last one is asked about; a mark needs no flag for a miss
    assert!(ask(at_, &[], at(NOW)).stderr.contains("no build of b2-7"));
    let miss = [("SLOW_RUN", "check-4026"), ("MARK", "miss"), why];
    assert!(ask(at_, &miss, at(NOW)).stdout.contains("1 miss(es)"));
    assert_eq!(lines(&common).last().unwrap()["mark"], "miss");
    // a log that cannot be written is an error
    let log = karo_text::names::lane_dir(&common).join("watchdog.jsonl");
    std::fs::remove_file(&log).unwrap();
    std::fs::create_dir(&log).unwrap();
    assert_eq!(ask(at_, &miss, at(NOW)).code, 1);
}

// With no flag the last run of a tier is shown, and with no run at all it says so.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn with_no_flag_the_last_run_of_a_tier_is_shown() {
    let t = told::dir("slow-run-last");
    let (common, events) = clone(t.path());
    let last = ask((&common, &events), &[], at(NOW));
    assert!(last.stdout.starts_with("slow-run: check-4027"), "{last:?}");
    let empty = ask((&common, &common.join("none")), &[], at(NOW));
    assert_eq!(
        (empty.code, empty.stderr.as_str()),
        (1, "slow-run: no run in the last day\n")
    );
    // the only run there is has nothing to be compared with
    let rows = std::fs::read_to_string(events.join("a.jsonl")).unwrap();
    std::fs::write(events.join("a.jsonl"), rows.lines().next().unwrap()).unwrap();
    let one = ask((&common, &events), &[], at(NOW)).stdout;
    assert!(one.contains("no other run of the last day to compare with"),);
}

// The third question's figure: the changed crate that reaches furthest between the two commits a run's start line names; none for a run with
// no such line.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn a_run_s_change_is_read_between_its_two_commits() {
    use karo_gate_core::ci::fixtures::git;
    let t = told::dir("slow-run-change");
    let repo = t.path();
    git(repo, &["init", "-q"]);
    git(repo, &["config", "user.email", "t@t"]);
    git(repo, &["config", "user.name", "t"]);
    let put = |path: &str, text: &str| {
        let p = repo.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
        git(repo, &["add", "-A", "--", "rust"]);
        git(repo, &["commit", "-qm", "x"]);
        git(repo, &["rev-parse", "HEAD"]).trim().to_owned()
    };
    put("rust/base/Cargo.toml", "[package]\nname = \"base\"\n");
    let from = put(
        "rust/top/Cargo.toml",
        "[package]\n[dependencies]\nbase = { path = \"../base\" }\n",
    );
    let to = put("rust/base/src/lib.rs", "// a\n");
    let tier = &progress::CHECK;
    let log = [json!({"event": tier.start, tier.id: "check-1", "develop": from, "snapshot": to})];
    assert_eq!(
        change(repo, &log, tier, "check-1").as_deref(),
        Some("1 crate(s) changed, and rust/base reaches the most: 1 crate(s) are built on it")
    );
    assert_eq!(change(repo, &log, tier, "check-2"), None);
}
