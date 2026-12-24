// The command line, and what the three verbs' test modules share: a scratch repository and a feature in it.

use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;
use std::sync::Once;

use super::cli;

pub(super) const PLAN_TASKS: &str = "# plan\n\n**D1 - a decision.** Each tub by a door.\n\n## T05 the bath (amendment 1)\n\n- the bath 10 x 8 ft (GUESS)\n\n## T06 the wells\n\n- a well by the kitchen\n";

// The guard census of these tests, in the test build: never the live one.
fn quiet_census() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let dir = l7r_base::tempdir::beside_binary("gate-plan-procedure-census");
        std::env::set_var("GUARD_LOG_DIR", dir);
    });
}

// The feature `name` under `root`: two open tasks, its request, and `plan` its plan.md where given.
pub(super) fn feature_at(root: &Path, plan: Option<&str>, name: &str) -> PathBuf {
    let dir = root.join("specs").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let tasks = "# Tasks\n\n- [ ] T01 plan review\n- [ ] T02 build it\n";
    std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    std::fs::write(
        dir.join("request.md"),
        "# the request\n\n> the GM's words\n",
    )
    .unwrap();
    if let Some(text) = plan {
        std::fs::write(dir.join("plan.md"), text).unwrap();
    }
    dir
}

// `git -C root <args>` asked of the git in memory (`l7r_base::testkit::git`), `init` making the repository: no process is started for a
// fixture, nor for what the code under test asks of it through `l7r_base::spawn`.
pub(super) fn git(root: &Path, args: &[&str]) -> String {
    let said = l7r_base::testkit::git::run(&root.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}: {}", said.err);
    said.out.trim().to_owned()
}

// From here on `answer` is asked for each command first, in place of its start: what a script does and says, or a git that fails, which the
// git in memory never does of itself. None: the git in memory answers.
pub(super) fn told(answer: impl Fn(&Command) -> Option<Output> + 'static) {
    l7r_base::spawn::answering(Some(Rc::new(move |cmd, _| answer(cmd))));
}

// Every `git <sub>` from here on fails as git does where it cannot read what it is asked.
pub(super) fn unreadable(sub: &'static str) {
    told(move |cmd| {
        let asked = cmd.get_program() == "git" && cmd.get_args().any(|a| a == sub);
        asked.then(|| ended(128, "", "fatal: bad object"))
    });
}

// A program that ended with `code`.
pub(super) fn ended(code: i32, out: &str, err: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.into(),
        stderr: err.into(),
    }
}

// A repository at review tier `builder`, where a tick asks the plan review a close-out's row stands for.
pub(super) fn repo() -> l7r_base::tempdir::TempDir {
    quiet_census();
    let root = l7r_base::tempdir::TempDir::new("plan-procedure-repo");
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    let record = serde_json::json!({"review-tier": {"state": "builder"}});
    std::fs::write(
        root.join(l7r_lane_facts::switches::FILE),
        record.to_string(),
    )
    .unwrap();
    root
}

pub(super) fn run(root: &Path, words: &[&str]) -> crate::Reply {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    cli(&words, root)
}

// A verb of the plan gate's own, a word no crate answers and no word at all are the plan gate's to answer; its usage names the three
// verbs this crate takes, so a caller who misspells one is told it.
#[test]
fn every_other_verb_is_the_plan_gate_s_and_its_usage_names_these_three() {
    let root = repo();
    feature_at(&root, Some(PLAN_TASKS), "375-x");
    let section = run(&root, &["section", "375", "T06"]);
    assert_eq!(section.code, 0, "{}", section.stderr);
    assert!(
        section.stdout.contains("a well by the kitchen"),
        "{}",
        section.stdout
    );
    for words in [&["procedure-clos"][..], &[]] {
        let said = run(&root, words);
        assert_eq!(said.code, 2);
        for verb in ["procedure-close", "procedure-take", "procedure-apply"] {
            assert!(said.stderr.contains(verb), "{verb}: {}", said.stderr);
        }
    }
}
