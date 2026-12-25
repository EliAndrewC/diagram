// The launcher's `lane-step <step> <reply file>` answered on a test's own thread, for the tests of the programs that ask the lane a step
// (`rust/gate/programs/common/src/lane_ask.rs`): no shell is started, and what was asked is kept.

use std::cell::RefCell;
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

// What the steps of a thread asked: a line a step, its name and its input.
pub type Asked = Rc<RefCell<String>>;

// Every `lane-step` this thread asks from here on is answered: `reply` written to the file the step names, or, with none, nothing written
// and an exit of 127, as `bash` ends where the launcher is not there.
#[must_use]
pub fn answered(reply: Option<&'static str>) -> Asked {
    let asked = Asked::default();
    let kept = Rc::clone(&asked);
    let answer = move |cmd: &Command, input: &str| {
        let words: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
        let [_, verb, step, file] = &words[..] else {
            return None;
        };
        if verb != "lane-step" {
            return None;
        }
        kept.borrow_mut().push_str(&format!("{step} {input}\n"));
        let code = reply.map_or(127, |text| {
            std::fs::write(&**file, text).unwrap();
            0
        });
        Some(Output {
            status: ExitStatus::from_raw(code << 8),
            stdout: Vec::new(),
            stderr: Vec::new(),
        })
    };
    l7r_base::spawn::answering(Some(Rc::new(answer)));
    asked
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::answered;

    // Would catch an answer given to a program that is no step, which would then never be started.
    #[test]
    fn a_step_is_answered_and_kept_and_no_other_command_is() {
        let dir = l7r_base::tempdir::TempDir::new("core-lane-steps");
        let file = dir.join("reply.json");
        let ask = |verb: &str| {
            let mut cmd = Command::new("bash");
            cmd.args(["l7r-gate.sh", verb, "before-next"]).arg(&file);
            l7r_base::spawn::answered(&cmd, "{}").map(|o| o.status.code())
        };
        let asked = answered(Some("the reply"));
        assert_eq!(ask("lane-step"), Some(Some(0)));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "the reply");
        assert_eq!(*asked.borrow(), "before-next {}\n");
        assert_eq!(ask("land"), None);
        assert_eq!(l7r_base::spawn::answered(&Command::new("bash"), ""), None);
        let unanswered = answered(None);
        assert_eq!(ask("lane-step"), Some(Some(127)));
        assert_eq!(*unanswered.borrow(), "before-next {}\n");
    }
}
