// A lane's world on the git in memory (`karo_gate_task_tree::told`), for the unit tests of what a batch asks of its candidate: the main
// checkout with its `origin`, the coordinator's tree, and the lane's tree in the pool's registry, `staging` and `develop` one branch
// that the changes stand on. No process is started. What `make`, the launcher or a gate would say of the lane's tree is the test's own
// function, asked with the command each time the code under test would start one.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_tree::told::{self, Told};
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use super::bare::{self, ID};
use super::snapshot::red::{ref_of, Snap};
use super::{HandIn, Lane};

pub(in crate::run) struct World {
    // held for the git it answers, which its drop puts back
    _told: Told,
    pub common: PathBuf,
    // the lane's tree, where the candidate stands
    pub tree: PathBuf,
}

// The words of `cmd`, its program's file name first.
pub(in crate::run) fn words(cmd: &Command) -> String {
    let program = Path::new(cmd.get_program()).file_name().unwrap();
    let args = cmd.get_args().map(|a| a.to_string_lossy().into_owned());
    let program = program.to_string_lossy().into_owned();
    std::iter::once(program)
        .chain(args)
        .collect::<Vec<_>>()
        .join(" ")
}

// The world whose `main` holds `files`, each program but git and the locks answered by `says`: the exit and the output it would have,
// given the lane's tree and the command.
pub(in crate::run) fn world(
    tag: &str,
    files: &[(&str, &str)],
    says: impl Fn(&Path, &Command) -> (i32, String) + 'static,
) -> World {
    let told = told::dir(tag);
    let root = told.join("repo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let tasks = ["T01 one", "T02 two", "T03 three", "T04 four"];
    karo_gate_core::ci::fixtures::tasks(&root, "specs/open/features/461-x", &tasks);
    for (rel, text) in files {
        put(&root, rel, text);
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the world"]);
    for r in ["remotes/origin/main", "heads/staging", "heads/develop"] {
        git(&root, &["update-ref", &format!("refs/{r}"), "HEAD"]);
    }
    told::origin(&told, &root);
    let (common, tree) = (
        root.join(".git"),
        root.join(karo_text::layout::WORKTREES).join("land"),
    );
    let at = tree.to_string_lossy();
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    let lane = Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![builder_pool::LANE.to_owned()],
        since: "2026-11-28T00:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[lane]).unwrap();
    karo_gate_core::ci::layout_world::coordinator_tree(&root);
    let before = karo_os::spawn::answering(None).unwrap();
    let land = tree.clone();
    karo_os::spawn::answering(Some(Rc::new(move |cmd: &Command, input: &str| {
        let own = ["git", "flock"].iter().any(|p| cmd.get_program() == *p);
        if own {
            return before(cmd, input);
        }
        let (code, out) = says(&land, cmd);
        Some(Output {
            status: std::os::unix::process::ExitStatusExt::from_raw(code << 8),
            stdout: out.into_bytes(),
            stderr: Vec::new(),
        })
    })));
    World {
        _told: told,
        common,
        tree,
    }
}

impl World {
    pub fn lane(&self) -> Lane<'_> {
        bare::lane_at(&self.common, &|| 1000.0)
    }

    pub fn snap(&self) -> Snap<'_> {
        Snap {
            id: ID,
            d: "0123456789abcdef",
            tree: &self.tree,
        }
    }

    // A commit of `files` in the lane's tree on `from`, its subject `subject`.
    pub fn commit(&self, from: &str, subject: &str, files: &[(&str, &str)]) -> String {
        git(&self.tree, &["checkout", "-q", "--detach", from]);
        self.commit_here(subject, files)
    }

    // [`Self::commit`] where the tree stands.
    pub fn commit_here(&self, subject: &str, files: &[(&str, &str)]) -> String {
        for (rel, text) in files {
            put(&self.tree, rel, text);
        }
        git(&self.tree, &["add", "-A"]);
        git(&self.tree, &["commit", "-qm", subject]);
        git(&self.tree, &["rev-parse", "HEAD"])
    }

    // The batch's candidate, `staging` and `develop` at `tip`, and the lane's tree on it.
    pub fn stands_at(&self, tip: &str) {
        for r in ["refs/heads/staging", "refs/heads/develop", &ref_of(ID)] {
            git(&self.common, &["update-ref", r, tip]);
        }
        git(&self.tree, &["checkout", "-q", "--detach", tip]);
    }

    // The hand-in of 461's `task` that writes `files`, on `develop`'s tip and on the pool's log.
    pub fn change(&self, task: &str, files: &[(&str, &str)]) -> HandIn {
        // the files named, so that two changes of one task made in one second are not read as one (S2443)
        let named: Vec<&str> = files.iter().map(|(rel, _)| *rel).collect();
        let subject = format!("461 {task}: work on {}", named.join(" "));
        let sha = self.commit("refs/heads/develop", &subject, files);
        self.stands_at(&sha);
        let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "handed_in": true, "base": "staged", "detail": format!("461 {task}"), "commit": sha});
        let log = self.common.join(karo_text::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(log, text).unwrap();
        HandIn {
            commit: sha,
            ..bare::hand_in("461", &[task], "0")
        }
    }

    // A filing on `develop`: `rel` written in a commit that is no hand-in.
    pub fn filing(&self, rel: &str, text: &str) -> String {
        let files = [(rel, text)];
        let subject = format!("file-staged: a filing of {rel}");
        let sha = self.commit("refs/heads/develop", &subject, &files);
        self.stands_at(&sha);
        sha
    }

    // `origin/main` one commit of `files` past where it stood, and that commit.
    pub fn main_moves(&self, files: &[(&str, &str)]) -> String {
        let sha = self.commit("origin/main", "main ahead", files);
        git(
            &self.tree,
            &["push", "-q", "origin", "HEAD:refs/heads/main"],
        );
        git(&self.tree, &["fetch", "-q", "origin"]);
        sha
    }

    // The lane's lines of `event`.
    pub fn of(&self, event: &str) -> Vec<Value> {
        bare::of(&self.common, event)
    }

    // `key` of each of the lane's lines of `event`.
    pub fn each(&self, event: &str, key: &str) -> Vec<Value> {
        self.of(event).iter().map(|x| x[key].clone()).collect()
    }
}
