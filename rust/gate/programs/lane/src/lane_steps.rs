// The lane's own steps behind the task and land crates' doors: `l7r_gate_task`'s and `l7r_gate_land`'s `lane_door::LaneSteps`, each
// step answered by the lane crate's own function. This program links the lane, so its doors are answered in process. The task and
// land programs are built without the lane and ask each step of this one, as `lane-step <step> <reply file>` through the launcher
// ([`step`], `l7r_gate_program::lane_ask`).

use std::io::Read;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_gate_land::lane_door::{HeldLanding, LaneSteps as _};
use l7r_gate_program::lane_ask::{reply_json, reply_of, words};
use l7r_gate_task::lane_door::LaneSteps as _;
use l7r_text::builder_pool::Base;
use serde_json::Value;

// The lane in process: `exe` the binary the lane's runner is started from.
pub struct InProcess {
    pub exe: PathBuf,
}

impl l7r_gate_task::lane_door::LaneSteps for InProcess {
    fn before_next(&self, cwd: &Path) -> bool {
        l7r_gate_lane_dispatch::moves::before_next(cwd)
    }
    fn task_add(&self, args: &[String], cwd: &Path) -> Reply {
        l7r_gate_lane_dispatch::review::at_once::task_add(args, cwd)
    }
    fn after_verb(&self, verb: &str, done: Reply, cwd: &Path) -> Reply {
        l7r_gate_lane::pool_run::after_verb(verb, done, cwd, &self.exe)
    }
}

impl l7r_gate_land::lane_door::LaneSteps for InProcess {
    fn held(&self, args: &[String], cwd: &Path, land: &HeldLanding<'_>) -> Reply {
        l7r_gate_lane::lane::held(args, cwd, &self.exe, land)
    }
    fn serves_hand_ins(&self, base: &Result<Base, String>) -> bool {
        l7r_lane::lane_wake::serves_hand_ins(base)
    }
    fn on_hand_in(&self, args: &[String], done: Reply, serves: bool, cwd: &Path) -> Reply {
        l7r_gate_lane_runner::runner::on_hand_in(args, done, serves, cwd, &self.exe)
    }
    fn on_hand_in_check_tier(
        &self,
        args: &[String],
        done: Reply,
        staged: bool,
        cwd: &Path,
    ) -> Reply {
        l7r_gate_lane_runner::runner::on_hand_in_check_tier(args, done, staged, cwd, &self.exe)
    }
}

// `l7r-gate lane-step <step> <reply file>`: the step's input read as one JSON object from `input`, the step answered from `cwd` by
// [`InProcess`], and its reply written to the file as one JSON object. This command's own reply is empty, so what the step said
// while it ran is all its caller sees on stdout and stderr.
pub fn step(args: &[String], input: &mut dyn Read, cwd: &Path, exe: &Path) -> Reply {
    let [name, file] = args else {
        return said(
            "usage: l7r-gate lane-step <step> <reply file> (499 T38), the step's input on stdin\n",
            2,
        );
    };
    let mut text = String::new();
    let _ = input.read_to_string(&mut text);
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return said(
            &format!("lane-step {name}: its input is no JSON object: {text}\n"),
            2,
        );
    };
    let Some(reply) = answer(name, &v, cwd, exe) else {
        return said(&format!("lane-step: no step {name}\n"), 2);
    };
    match std::fs::write(file, reply_json(&reply).to_string()) {
        Ok(()) => said("", 0),
        Err(e) => said(
            &format!("lane-step {name}: its reply could not be written to {file}: {e}\n"),
            1,
        ),
    }
}

// The step `name` answered with its input `v` from `cwd`; `None` for a step the lane has not.
fn answer(name: &str, v: &Value, cwd: &Path, exe: &Path) -> Option<Reply> {
    let lane = InProcess {
        exe: exe.to_path_buf(),
    };
    let args = words(v, "args");
    let done = || {
        v.get("done")
            .and_then(reply_of)
            .unwrap_or_else(|| said("", 0))
    };
    let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    Some(match name {
        "before-next" => {
            // the asker is another process, which made no reading before
            let _ = lane.before_next(cwd);
            said("", 0)
        }
        "task-add" => lane.task_add(&args, cwd),
        "after-verb" => lane.after_verb(&text("verb"), done(), cwd),
        "land-held" => lane.held(&args, cwd, &l7r_gate_land::cli_held),
        "on-hand-in" => lane.on_hand_in(&args, done(), flag("serves"), cwd),
        "check-tier" => lane.on_hand_in_check_tier(&args, done(), flag("staged"), cwd),
        "moot" => {
            let (repair, reason) = (text("repair"), text("reason"));
            lane.held(&[], cwd, &|_, _, hold| hold.moot(&repair, &reason))
        }
        _ => return None,
    })
}

// A reply with `stderr` alone and its `code`.
fn said(stderr: &str, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: stderr.to_owned(),
        code,
    }
}

#[cfg(test)]
mod tests {
    use l7r_gate_land::lane_door::LaneSteps as _;
    use l7r_gate_task::lane_door::LaneSteps as _;

    use super::InProcess;

    // Each step reaches the lane crate's own function: outside a repository the filing is refused as the lane's own, the landing is
    // the land crate's usage refusal held by the lane, and neither runner starts for a verb that is not a hand-in.
    #[test]
    fn each_lane_step_is_the_lane_crate_s_own() {
        let _none = l7r_gate_core::ci::fixtures::no_repo("lane-steps");
        let root = l7r_os::tempdir::TempDir::new("gate-lane-steps");
        let lane = InProcess {
            exe: "/no/such/l7r-gate".into(),
        };
        let filed = lane.task_add(&[], root.path());
        let own = l7r_gate_lane_dispatch::review::at_once::task_add(&[], root.path());
        assert_eq!((filed.code, filed.stderr), (own.code, own.stderr));
        let carry = ["--carry".to_owned()];
        let r = l7r_gate_land::lane_door::land_or_hand_in(&carry, root.path(), &lane);
        let plain = l7r_gate_land::cli(&carry, root.path());
        assert_eq!(
            (r.code, r.stdout, r.stderr),
            (plain.code, plain.stdout, plain.stderr)
        );
        assert!(lane.serves_hand_ins(&Ok(l7r_text::builder_pool::Base::Origin)));
    }

    // Each step the task and land programs ask is answered by the same step in process, its reply written to the file named; a
    // command line, an input or a step it cannot read is refused.
    #[test]
    fn each_step_asked_is_answered_in_process_and_written() {
        let _none = l7r_gate_core::ci::fixtures::no_repo("lane-steps");
        let root = l7r_os::tempdir::TempDir::new("gate-lane-step");
        let file = root.join("reply.json");
        let exe = std::path::Path::new("/no/such/l7r-gate");
        let ask = |name: &str, input: &str| {
            let words = [name.to_owned(), file.display().to_string()];
            let r = super::step(&words, &mut input.as_bytes(), root.path(), exe);
            assert_eq!((r.code, r.stderr.as_str()), (0, ""), "{name}");
            let v = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            l7r_gate_program::lane_ask::reply_of(&v).unwrap()
        };
        let lane = InProcess { exe: exe.into() };
        let done = r#"{"code": 0, "stderr": "", "stdout": "done"}"#;
        assert_eq!(ask("before-next", "{}").code, 0);
        assert_eq!(ask("after-verb", r#"{"verb": "queue"}"#).stdout, "");
        assert_eq!(
            ask("task-add", r#"{"args": []}"#),
            lane.task_add(&[], root.path())
        );
        assert_eq!(
            ask(
                "after-verb",
                &format!(r#"{{"verb": "queue", "done": {done}}}"#)
            )
            .stdout,
            "done"
        );
        assert_eq!(
            ask(
                "on-hand-in",
                &format!(r#"{{"args": ["--carry"], "done": {done}, "serves": true}}"#)
            )
            .stdout,
            "done"
        );
        assert_eq!(
            ask(
                "check-tier",
                &format!(r#"{{"args": ["--tick"], "done": {done}, "staged": false}}"#)
            )
            .stdout,
            "done"
        );
        let carry = ["--carry".to_owned()];
        assert_eq!(
            ask("land-held", r#"{"args": ["--carry"]}"#),
            lane.held(&carry, root.path(), &l7r_gate_land::cli_held)
        );
        assert!(ask("moot", r#"{"repair": "r1", "reason": "why"}"#)
            .stderr
            .contains("is in no git repository"));
        let refused = |words: &[&str], input: &str| {
            let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
            super::step(&words, &mut input.as_bytes(), root.path(), exe)
        };
        let at = file.display().to_string();
        assert!(refused(&[], "")
            .stderr
            .starts_with("usage: l7r-gate lane-step"));
        assert!(refused(&["task-add", &at], "no")
            .stderr
            .contains("its input is no JSON object"));
        assert_eq!(
            refused(&["nope", &at], "{}").stderr,
            "lane-step: no step nope\n"
        );
        let r = refused(&["before-next", "/no/such/dir/reply.json"], "{}");
        assert_eq!(r.code, 1);
        assert!(r.stderr.contains("could not be written"));
    }
}
