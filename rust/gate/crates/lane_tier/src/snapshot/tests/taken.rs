// A snapshot that puts a task id on a second task line is held red with one owed line, `develop` unmoved and nothing ejected; a fix
// filed onto `staging` moves it. No check of the tier would find the id, and the landing gate would meet it instead.

use super::*;
use crate::tier::TAKEN;

// A task in its own file, and the archive whose line puts its id on a second one: an open line of `tasks.md` is read by nothing.
const TASK: (&str, &str) = (
    "specs/open/features/464-x/tasks/F464.T126.md",
    "---\nid: F464.T126\ntitle: b\ntype: Lane\n---\n\nWhy.\n",
);
const DONE: &str = "specs/open/features/464-x/tasks-done.md";
const TWICE: &str = "- [x] T126 b\n";

impl World {
    // A hand-in's stand-in: `files` written in one commit on `staging`'s tip, `staging` moved to it.
    pub(super) fn hand_in_files(&self, files: &[(&str, &str)]) -> String {
        let side = self.root.with_file_name("hand");
        if !side.is_dir() {
            let at = side.to_string_lossy();
            git(&self.root, &["worktree", "add", "-q", "--detach", &at]);
        }
        git(&side, &["checkout", "-q", "--detach", STAGING]);
        for (file, text) in files {
            let path = side.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        git(&side, &["add", "-A"]);
        git(&side, &["commit", "-qm", "a hand-in"]);
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&self.root, &["update-ref", STAGING, &sha]);
        sha
    }
}

#[test]
fn a_snapshot_putting_a_task_id_on_a_second_line_is_held_red_and_owed_once() {
    let w = World::new("check-taken");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    let filed = w.hand_in_files(&[TASK]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), filed);
    // the id on a line of the archive too, its own file standing
    let dup = w.hand_in_files(&[(DONE, TWICE)]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), filed, "develop moved over the duplicate");
    assert_eq!(w.tip(STAGING), dup, "something was ejected");
    let own = lines(&w.common);
    let run = own.iter().rfind(|l| l["event"] == "run").unwrap();
    assert_eq!(run["code"], 1);
    assert_eq!(run["red"], serde_json::json!([TAKEN]));
    let owed: Vec<&Value> = own.iter().filter(|l| l["event"] == "owed").collect();
    assert_eq!(owed.len(), 1);
    assert_eq!(owed[0]["why"], TAKEN);
    let said = owed[0]["line"].as_str().unwrap();
    let named = said.contains("feature 464: task id T126 is on two task lines");
    assert!(named, "{said}");
    assert!(said.contains("make file-staged"), "{said}");
    assert!(
        said.contains("remove the second line in the coordinator's tree, "),
        "{said}"
    );
    let attempt = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    let kept = attempt.contains("== taken-ids ==\nfeature 464: task id T126");
    assert!(kept, "{attempt}");
    assert!(!own.iter().any(|l| l["event"] == "eject"));
    // not run again until staging moves
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(lines(&w.common).len(), own.len());
    // the second line removed and filed: develop moves
    let mended = w.hand_in_files(&[(DONE, "")]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), mended);
}

// A snapshot that puts an id on a second line is held for it before any check: none is run, so nothing compiles, and nothing is ejected
// for a red the next snapshot will show. It catches a question asked after the checks again.
#[test]
fn a_taken_id_ends_the_run_before_any_check() {
    let w = World::new("check-taken-red");
    let m = Make {
        codes: vec![("rust-test", 2)],
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    w.hand_in_files(&[TASK, (DONE, TWICE), ("rust/red.rs", "fn r() {}\n")]);
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let own = lines(&w.common);
    let first_run = own.iter().find(|l| l["event"] == "run").unwrap();
    assert_eq!(first_run["red"], serde_json::json!([TAKEN]));
    assert_eq!(first_run["ended"], serde_json::json!([TAKEN]));
    assert_eq!(
        first_run["unrun"],
        serde_json::json!(["rust-test", "hooks-test"])
    );
    assert!(m.calls.borrow().is_empty());
    assert!(own
        .iter()
        .any(|l| l["event"] == "owed" && l["why"] == TAKEN));
    assert!(!own.iter().any(|l| l["event"] == "eject"));
}
