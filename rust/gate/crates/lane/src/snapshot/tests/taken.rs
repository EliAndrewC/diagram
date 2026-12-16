// 464 T131, RED FIRST: a snapshot that puts a task id on a second task line (464 T126 twice in 8ec3d29d88, met only by the landing
// gate) is held red with one owed line, `develop` unmoved and nothing ejected; a fix filed onto `staging` moves it.

use super::*;
use crate::snapshot::TAKEN;

const TASKS_MD: &str = "specs/464-x/tasks.md";
const TASKS: &str = "# Tasks\n\n- [ ] T124 a\n- [ ] T126 b\n- [ ] T128 c\n";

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
    let filed = w.hand_in_files(&[(TASKS_MD, TASKS)]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), filed);
    // 393e7566a1's shape: the box filed again after T128, its first line standing
    let twice = format!("{TASKS}- [ ] T126 b\n");
    let dup = w.hand_in_files(&[(TASKS_MD, &twice)]);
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
    let named = said.contains("specs/464-x: task id T126 is on two task lines");
    assert!(named, "{said}");
    assert!(said.contains("make file-staged"), "{said}");
    assert!(
        said.contains("remove the second line in the coordinator's tree, "),
        "{said}"
    );
    let attempt = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    let kept = attempt.contains("== taken-ids ==\nspecs/464-x: task id T126");
    assert!(kept, "{attempt}");
    assert!(!own.iter().any(|l| l["event"] == "eject"));
    // not run again until staging moves
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(lines(&w.common).len(), own.len());
    // the second line removed and filed: develop moves
    let mended = w.hand_in_files(&[(TASKS_MD, TASKS)]);
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), mended);
}

// A snapshot red in a check AND putting an id on a second line: owed for the id, the check's red placed and ejected as before.
#[test]
fn a_check_red_beside_a_taken_id_still_goes_to_its_placement() {
    let w = World::new("check-taken-red");
    let m = Make {
        codes: vec![("rust-test", 2)],
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    let twice = format!("{TASKS}- [ ] T126 b\n");
    w.hand_in_files(&[(TASKS_MD, &twice), ("rust/red.rs", "fn r() {}\n")]);
    one_step(&w, &m, 0.0, 100.0, &mut seen);
    let own = lines(&w.common);
    let first_run = own.iter().find(|l| l["event"] == "run").unwrap();
    assert_eq!(first_run["red"], serde_json::json!(["rust-test", TAKEN]));
    assert!(own
        .iter()
        .any(|l| l["event"] == "owed" && l["why"] == TAKEN));
    assert!(own.iter().any(|l| l["event"] == "owed" && l["why"] == RED));
}
