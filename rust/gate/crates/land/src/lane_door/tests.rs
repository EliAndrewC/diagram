// The lane's door: the landing run through the lane's hold, then the two runner starts, each with what the binary's
// `land_or_hand_in` handed it.

use std::cell::RefCell;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_text::builder_pool::Base;

use super::{land_or_hand_in, HeldLanding, LaneSteps};

// A lane that records what it was asked, its hold running the landing it is given, serving hand-ins where `serves`.
struct Asked {
    serves: bool,
    said: RefCell<Vec<String>>,
    // The exit the landing ends with, without its being run; `None` runs it.
    ends: Option<i32>,
}

impl LaneSteps for Asked {
    fn held(&self, args: &[String], cwd: &Path, land: &HeldLanding<'_>) -> Reply {
        self.said.borrow_mut().push("held".to_owned());
        self.ends.map_or_else(
            || land(args, cwd, &l7r_gate_land_run::NoHold),
            |code| Reply {
                stdout: String::new(),
                stderr: String::new(),
                code,
            },
        )
    }
    fn serves_hand_ins(&self, _: &Result<Base, String>) -> bool {
        self.said.borrow_mut().push("serves".to_owned());
        self.serves
    }
    fn on_hand_in(&self, _: &[String], mut done: Reply, serves: bool, _: &Path) -> Reply {
        self.said.borrow_mut().push(format!("lane {serves}"));
        done.stdout += "lane\n";
        done
    }
    fn on_hand_in_check_tier(
        &self,
        _: &[String],
        mut done: Reply,
        staged: bool,
        _: &Path,
    ) -> Reply {
        self.said.borrow_mut().push(format!("check {staged}"));
        done.stdout += "check\n";
        done
    }
}

// Catches a lane step skipped or asked out of order, or the landing run outside the lane's hold.
#[test]
fn the_landing_runs_in_the_lane_s_hold_then_both_runner_starts() {
    let (_dir, root) = l7r_gate_land_base::testkit::held::repo("land-lane-door");
    let args = ["--carry".to_owned()];
    let staged = matches!(
        l7r_gate_land_hand_in::followed_base(&args, &root),
        Ok(Base::Staged)
    );
    for serves in [false, true] {
        let lane = Asked {
            serves,
            said: RefCell::new(Vec::new()),
            ends: None,
        };
        let r = land_or_hand_in(&args, &root, &lane);
        let plain = crate::cli(&args, &root);
        assert_eq!(
            (r.code, r.stderr.as_str()),
            (plain.code, plain.stderr.as_str())
        );
        assert!(
            r.stderr.contains("usage: l7r-gate land --carry"),
            "{}",
            r.stderr
        );
        assert_eq!(r.stdout, format!("{}lane\ncheck\n", plain.stdout));
        assert_eq!(
            *lane.said.borrow(),
            [
                "held".to_owned(),
                "serves".to_owned(),
                format!("lane {serves}"),
                format!("check {staged}")
            ]
        );
    }
}

// A hand-in reads whether it was only asked onto `staging` before the lane is asked whether it serves hand-ins. A bare `--hand-in`
// is refused by its usage, and the lane's steps run on that refusal.
#[test]
fn a_hand_in_asks_its_onto_staging_variable_before_the_lane_s_steps() {
    let (_dir, root) = l7r_gate_land_base::testkit::held::repo("land-lane-door-hand-in");
    let args = ["--hand-in".to_owned()];
    let lane = Asked {
        serves: false,
        said: RefCell::new(Vec::new()),
        ends: None,
    };
    let r = land_or_hand_in(&args, &root, &lane);
    let all = format!("{}{}", r.stdout, r.stderr);
    assert!(all.contains("usage: make builder-done"), "{all}");
    assert_eq!(lane.said.borrow()[0], "held");
    assert!(lane.said.borrow().iter().any(|s| s == "lane false"));
}

// A hand-in that put work in the lane writes its `lane-start` Phase line: one that ended clean, and a fix-up that ended with its merge
// into `staging` still owed (exit 4), on which the runner is started too. A refused one writes none.
// Catches the start of the runner on an owed fix-up left untimed.
#[test]
fn the_runner_s_start_is_timed_wherever_the_hand_in_started_it() {
    for (code, timed) in [(0, true), (4, true), (1, false)] {
        let (_dir, root) = l7r_gate_land_base::testkit::held::repo("land-lane-door-start");
        let args = ["--hand-in", "T01", "9001"].map(str::to_owned);
        let lane = Asked {
            serves: true,
            said: RefCell::new(Vec::new()),
            ends: Some(code),
        };
        assert_eq!(land_or_hand_in(&args, &root, &lane).code, code);
        let logs = std::fs::read_dir(root.join(".git/l7r-events"));
        let started = logs
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| std::fs::read_to_string(e.path()).ok())
            .any(|text| text.contains("lane-start"));
        assert_eq!(started, timed, "exit {code}");
    }
}
