// The project's two programs as the lane asks them: scripts that write down what they were told.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::{put, scratch};
use serde_json::{json, Value};

use super::{idle, sweep, Idle};
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::CGROUP;

const AT: &str = "2026-12-24T20:00:00Z";

struct Site {
    dir: karo_os::tempdir::TempDir,
}

impl Site {
    // A clone whose list has `sweep` and `idle`, each the script `body` after it wrote down its input.
    fn new(tag: &str, body: &str) -> Self {
        let dir = scratch(tag);
        std::fs::create_dir_all(dir.join(".git/karo-lane")).unwrap();
        let s = Self { dir };
        put(
            &s.dir,
            "p.sh",
            &format!("cat > {}\n{body}\n", s.at().display()),
        );
        let line = |name: &str| format!("{name} = \"sh {}/p.sh\"\n", s.dir.display());
        s.list(&(line("sweep") + &line("idle")));
        s
    }

    fn at(&self) -> PathBuf {
        self.dir.join("told")
    }

    fn list(&self, text: &str) {
        put(&self.dir, ".settings/project/lane.toml", text);
    }

    fn common(&self) -> PathBuf {
        self.dir.join(".git")
    }

    fn told(&self) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.at()).unwrap()).unwrap()
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_sweep_is_given_a_shell_only_where_a_start_may_be_made() {
    let s = Site::new("project-sweep", "echo '{\"move\": \"x\"}'");
    let common = s.common();
    let full = s.dir.join("cg");
    put(&full, "memory.max", "1073741824\n");
    put(&full, "memory.stat", "anon 1073741824\n");
    let full = full.to_string_lossy().into_owned();
    let named = |k: &str| (k == SHELL).then(|| "/bin/x".to_owned());
    let short = |k: &str| named(k).or_else(|| (k == CGROUP).then(|| full.clone()));
    let shell = |env: &dyn Fn(&str) -> Option<String>, stopping: bool| {
        assert_eq!(
            sweep(&common, env, AT, &|| stopping),
            [json!({"move": "x"})]
        );
        let told = s.told();
        assert_eq!(
            (&told["common"], &told["now"]),
            (&json!(common), &json!(AT))
        );
        told["shell"].clone()
    };
    assert_eq!(shell(&named, false), "/bin/x");
    assert_eq!(shell(&|_| None, false), Value::Null);
    assert_eq!(shell(&named, true), Value::Null);
    assert_eq!(shell(&short, false), Value::Null);
    let hold = karo_lane::lane_hold::Hold {
        utc: AT.to_owned(),
        reason: "the GM's stop".to_owned(),
        who: "test".to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    assert_eq!(shell(&named, false), Value::Null);
}

// Would catch a program that cannot start leaving the places empty with nobody told.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn what_stands_idle_is_the_program_s_answer_or_that_it_gave_none() {
    let line = r#"{"name": "a", "line": "b {minutes}", "evidence": {"n": 1}}"#;
    let s = Site::new("project-idle", &format!("echo '{line}'"));
    let proc = s.dir.join("proc");
    let look = || idle(&s.common(), &proc);
    let one = Idle {
        name: "a".to_owned(),
        line: "b {minutes}".to_owned(),
        evidence: json!({"n": 1}),
    };
    assert_eq!(look(), [one]);
    assert_eq!(s.told()["proc"], json!(proc));
    for (body, why) in [("echo x", "`x` is no JSON"), ("exit 3", "failed")] {
        put(&s.dir, "p.sh", body);
        let said = look();
        assert_eq!(said[0].name, "unanswered");
        assert!(said[0].line.contains(why), "{}", said[0].line);
        assert!(sweep(&s.common(), &|_| None, AT, &|| false).is_empty());
    }
    std::fs::remove_file(s.dir.join(".settings/project/lane.toml")).unwrap();
    assert_eq!(look(), []);
}
