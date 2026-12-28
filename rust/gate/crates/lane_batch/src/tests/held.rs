// The step's world (`lane_snapshot/src/run/tests/world.rs`) on the git in memory: the same trees, branches and `origin`, with no process
// started. What its Makefile's `carry` and `land` do, which a real `make` would do with a `git` of its own, is done here in Rust.
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started, TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use std::io::Write as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, scratch};
use l7r_gate_task_tree::told::{self, Told};
use l7r_os::spawn::answering;

use super::tests::world::made;
use super::tests::World;

// The world, and the git it is answered by, which its drop puts back.
pub(super) struct Held {
    world: World,
    _told: Told,
}

impl std::ops::Deref for Held {
    type Target = World;
    fn deref(&self) -> &World {
        &self.world
    }
}

pub(super) fn world(tag: &str) -> Held {
    let told = told::dir(&format!("{tag}-told"));
    let own = answering(None).unwrap();
    answering(Some(Rc::new(move |cmd: &Command, input: &str| {
        if cmd.get_program() != "make" {
            return own(cmd, input);
        }
        let (code, said) = make(cmd);
        Some(Output {
            status: ExitStatus::from_raw(code << 8),
            stdout: said.into_bytes(),
            stderr: Vec::new(),
        })
    })));
    Held {
        world: made(scratch(tag)),
        _told: told,
    }
}

// What the world's Makefile does for `cmd`: its exit and its words. A target that no test here meets stops the test.
fn make(cmd: &Command) -> (i32, String) {
    let tree = cmd.get_current_dir().unwrap();
    let words: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
    let of = |key: &str| words.iter().find_map(|w| w.strip_prefix(key)).unwrap();
    match &*words[1] {
        "carry" => (0, git(tree, &["cherry-pick", of("COMMIT=")])),
        "land" => {
            let first = cmd.get_envs().any(|(k, _)| k == "L7R_LAND_FIRST_PASS");
            land(tree, first.then(|| of("T=")))
        }
        other => panic!("the world in memory has no `make {other}`"),
    }
}

// `make land` in `tree`: refused by the text of the tree's own `refuse.md` where it holds one, else pushed. `first`: its first pass
// alone, over those tasks, kept in the common directory's `first-passes`.
fn land(tree: &Path, first: Option<&str>) -> (i32, String) {
    if let Some(tasks) = first {
        let common = git(
            tree,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        );
        let kept = Path::new(&common).join("first-passes");
        let mut kept = std::fs::File::options()
            .create(true)
            .append(true)
            .open(kept)
            .unwrap();
        writeln!(kept, "{tasks}").unwrap();
    }
    if let Ok(refusal) = std::fs::read_to_string(tree.join(super::unowned::PART)) {
        return (1, refusal);
    }
    if first.is_none() {
        git(tree, &["push", "-q", "origin", "HEAD:main"]);
    }
    (0, String::new())
}
