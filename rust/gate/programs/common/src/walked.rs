// The verbs whose steps are told in the event log, a `Phase` line each (`karo_os::steps`): each step ends where the next begins, so the
// command has no second without a name, from the start of the make that ran it. The verb's own code names a step with
// `karo_os::steps::at`, as `<command>:<step>`. The first, `<command>:start`, is what ran before this program: make's reading of its files
// and the launcher.
// PROCESS: GATE_TIME_ATTRIBUTED.parts_with_total

use std::ffi::OsString;
use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::steps;
use karo_gate_core::Reply;
use karo_text::env::Rooted;

// The words a command line opens with, and the command it is.
const WALKED: [(&[&str], &str); 4] = [
    (&["plan", "decide"], "decide"),
    (&["measure", "split"], "split-count"),
    (&["task-add"], "task-add"),
    // a filing's own program asks the lane for it, and waits
    (&["lane-step", "task-add"], "task-add"),
];

fn command(args: &[OsString]) -> Option<&'static str> {
    let opens = |words: &&[&str]| {
        args.len() >= words.len() && words.iter().zip(args).all(|(w, a)| a.as_os_str() == *w)
    };
    let (_, name) = WALKED.iter().find(|(words, _)| opens(words))?;
    Some(name)
}

// `go`, the program's answer to `args`, its steps told where its verb is one of [`WALKED`].
pub(super) fn by_name(args: &[OsString], go: impl FnOnce() -> Reply) -> Reply {
    let Some(name) = command(args) else {
        return go();
    };
    let root = Rooted::process(karo_gate_tree::top());
    under(&root, Path::new("/proc"), name, go)
}

fn under(root: &Rooted, proc: &Path, name: &str, go: impl FnOnce() -> Reply) -> Reply {
    let own = std::process::id();
    let first = karo_base::make::outermost(proc, own).unwrap_or(own);
    let began = steps::began(proc, first).unwrap_or_else(SystemTime::now);
    let make = karo_base::make::outermost_goal(proc, own).unwrap_or_default();
    let write = steps::writer(root, "gate", &make, serde_json::Map::new());
    let first = format!("{name}:start");
    let go = || {
        karo_os::steps::at(&format!("{name}:read"));
        go()
    };
    karo_os::steps::walk((&first, began), write, go, |r| r.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a command of the list told by no step, and another command's steps written.
    #[test]
    fn the_commands_of_the_list_are_told_and_no_other() {
        let of = |l: &str| command(&l.split(' ').map(OsString::from).collect::<Vec<_>>());
        assert_eq!(of("plan decide 477 T01"), Some("decide"));
        assert_eq!(of("measure split"), Some("split-count"));
        assert_eq!(of("task-add 477"), Some("task-add"));
        assert_eq!(of("lane-step task-add /tmp/x"), Some("task-add"));
        assert_eq!(of("plan"), None);
        assert_eq!(of("plan section"), None);
        let done = by_name(&[OsString::from("find")], || Reply {
            stdout: "found".to_owned(),
            stderr: String::new(),
            code: 0,
        });
        assert_eq!(done.stdout, "found");
    }

    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    // Would catch a command whose start, a step of its code or its last step with its code goes unwritten.
    #[test]
    fn a_command_s_steps_are_written_from_its_start_to_its_end() {
        let dir = karo_os::tempdir::TempDir::new("walked");
        let events = dir.join("events");
        std::fs::create_dir_all(&events).unwrap();
        let root = Rooted::with(dir.path(), &[("KARO_EVENTS_DIR", events.to_str().unwrap())]);
        let done = under(&root, Path::new("/proc"), "decide", || {
            karo_os::steps::at("decide:lint");
            Reply {
                stdout: String::new(),
                stderr: String::new(),
                code: 2,
            }
        });
        assert_eq!(done.code, 2);
        let file = std::fs::read_dir(&events)
            .unwrap()
            .flatten()
            .find(|e| e.path().is_file())
            .unwrap();
        let text = std::fs::read_to_string(file.path()).unwrap();
        let rows: Vec<serde_json::Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let told: Vec<_> = rows
            .iter()
            .map(|r| (r["step"].as_str().unwrap(), r["code"].as_i64().unwrap()))
            .collect();
        assert_eq!(
            told,
            [("decide:start", 0), ("decide:read", 0), ("decide:lint", 2)]
        );
    }
}
