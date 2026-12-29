use super::*;
use crate::tempdir::TempDir;
use std::process::{Command, Stdio};
use std::time::Duration;

// A writer that keeps what it is told, and what it kept.
fn kept() -> (Write, Arc<Mutex<Vec<Ended>>>) {
    let all = Arc::new(Mutex::new(Vec::new()));
    let to = Arc::clone(&all);
    let write = move |e: &Ended| to.lock().unwrap().push(e.clone());
    (Arc::new(write), all)
}

// Would catch a gap between two steps of a walk, a last step without its code, and a step told after the walk or by another thread
// written into it.
#[test]
fn a_walk_names_every_second_of_itself() {
    let (write, all) = kept();
    let from = SystemTime::now();
    at("before");
    let got = walk(
        ("start", from),
        write,
        || {
            at("read");
            std::thread::spawn(|| at("elsewhere")).join().unwrap();
            at("told");
            7
        },
        |n| *n,
    );
    at("after");
    assert_eq!(got, 7);
    let all = all.lock().unwrap().clone();
    let told: Vec<_> = all
        .iter()
        .map(|e| (e.step.as_str(), e.code, e.cut))
        .collect();
    assert_eq!(
        told,
        [("start", 0, false), ("read", 0, false), ("told", 7, false)]
    );
    assert_eq!(all[0].span.0, from);
    for two in all.windows(2) {
        // the next begins before the last's end is read, so nothing lies between
        assert!(two[1].span.0 <= two[0].span.1);
    }
}

// A process stopped by TERM writes the step it stood in, by its writer, and nothing of a step that had ended: this test runs itself as
// that process. Would catch a stopped check that leaves no line of its compile, and another thread's word of the same step let through.
#[test]
fn a_stopped_process_writes_the_step_it_stood_in() {
    if let Some(at) = std::env::var_os("KARO_STEPS_CUT") {
        let file = std::path::PathBuf::from(at);
        let to = file.with_extension("part");
        let write: Write = Arc::new(move |e: &Ended| {
            let quiet = std::thread::spawn(silenced).join().unwrap();
            let line = format!("{} {} {} {} {quiet}\n", e.step, e.code, e.cut, silenced());
            std::fs::write(&to, line).unwrap();
        });
        drop(open("over", SystemTime::now(), Arc::clone(&write)));
        let _held = open("build", SystemTime::now(), write);
        std::fs::write(file, "").unwrap();
        // no longer than a parent takes to stop it, so that one that died leaves nothing looping
        std::thread::sleep(Duration::from_secs(60));
        return;
    }
    let dir = TempDir::new("steps-cut");
    let file = dir.join("stands");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "steps::tests::a_stopped_process_writes_the_step_it_stood_in",
        ])
        .env("KARO_STEPS_CUT", &file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    while !file.exists() && child.try_wait().unwrap().is_none() {
        std::thread::sleep(Duration::from_millis(10));
    }
    crate::signal::send(
        crate::signal::Target::Process(child.id()),
        crate::signal::SIGTERM,
    );
    assert_eq!(child.wait().unwrap().code(), Some(143));
    let said = std::fs::read_to_string(file.with_extension("part")).unwrap();
    assert_eq!(said, "build 143 true false true\n");
}
