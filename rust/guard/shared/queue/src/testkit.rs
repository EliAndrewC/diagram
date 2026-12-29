// The setup that the tests of this crate share: `git` in a repository held in memory.

use std::path::Path;

// The spec of an open feature its last review passed: with no such spec, only a feature's class work is offered.
pub const OPEN_SPEC: &str = "**Status**: Open\n\n## Review history\n\n- round 1: FAITHFUL.\n";

// `git -C <at> <args>` of a fixture, which must succeed: what it said, trimmed. `init` makes the repository in memory
// (`karo_os::testkit::git`), its files on disk, and every `git` the code under test then asks is answered from it with no process
// started.
pub fn git(at: &Path, args: &[&str]) -> String {
    let said = karo_os::testkit::git::run(&at.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out.trim().to_owned()
}

// A repository of its own beside a test's files under `dir`, which no test looks in: while it stands, the rest of `dir` is outside any
// repository, as a git directory made by hand is to git, and is answered so with no process started.
pub fn no_repository(dir: &Path) {
    let apart = dir.join("elsewhere");
    git(&apart, &["init", "-q"]);
}

// What `read` gave, and each `rev-parse` it asked git of where `staging` or `develop` stands, or of a commit's tree, as it was named.
pub fn branch_asks<T>(read: impl FnOnce() -> T) -> (T, Vec<String>) {
    let asks = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = std::rc::Rc::clone(&asks);
    let answers = std::rc::Rc::new(move |cmd: &std::process::Command, _: &str| {
        let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
        let branch = |a: &str| {
            [karo_text::names::STAGING, "refs/heads/develop"]
                .iter()
                .any(|b| a.starts_with(b))
                || a.ends_with("^{tree}")
        };
        if args.iter().any(|a| a == "rev-parse") {
            let named = args.iter().filter(|a| branch(a)).map(ToString::to_string);
            seen.borrow_mut().extend(named);
        }
        None
    });
    let before = karo_os::spawn::answering(Some(answers));
    let out = read();
    karo_os::spawn::answering(before);
    let asks = asks.borrow().clone();
    (out, asks)
}

// The project of the tree `root` asks the shell script `script` what it has wait.
pub(crate) fn parks(root: &std::path::Path, script: &str) {
    let list = root.join(karo_project::listed::file(karo_project::listed::TASKS));
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    let program = root.join(".settings/parks.sh");
    std::fs::write(&program, format!("{script}\n")).unwrap();
    std::fs::write(list, format!("parked = \"sh {}\"\n", program.display())).unwrap();
}
