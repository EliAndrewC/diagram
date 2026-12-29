// The repositories this crate's tests file tasks in, held in memory: `git` and `flock` are answered by `task_tree`'s `told`, and the
// programs a filing starts beside them - `make -n quick`, each check it lists, the gate's doors - by what the test describes here. So a
// filing in a test starts no process.
//
// A check line with no description panics with its words, so that none passes unseen. `task_add/tests/e2e.rs` files on the real programs
// and holds [`LISTED`] and [`described`] to what they answer.
// NAMES MAIN: a test's own repository

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, scratch};
use karo_gate_task_tree::told::{self, Told};
use karo_os::spawn::answering;

use crate::tests::{quiet_census, written};

// A program described: run in a directory with its arguments, its exit and what it prints.
pub type Does = dyn Fn(&Path, &str) -> (i32, String);

// What `make -n quick` lists for the fixture's Makefile (`task_add::tests::QUICK_MAKEFILE`): its three checks, then the two lines a
// filing never runs.
pub const LISTED: &str = "sh early.sh\nsh lint.sh \\\n  specs/open/features/9001-x/tasks.md\ntouch ruffed # python3 -m ruff check karo/\nprintf 'clean\\n' > printed\ntouch stamped # state write green-local quick\n";

#[derive(Default)]
struct Programs {
    // what `make -n quick` lists; none is a tree whose make has no such target
    listed: Option<String>,
    // the check lines, and the programs by their path
    does: BTreeMap<String, Rc<Does>>,
    // whether make and sh are started ([`real_quick`])
    real: bool,
}

thread_local! {
    // The programs of the world this test thread stands in; a new world starts with none.
    static PROGRAMS: RefCell<Programs> = RefCell::default();
}

// `name`, a check line or a program's path, does `does` from here on.
pub fn does(name: &str, does: impl Fn(&Path, &str) -> (i32, String) + 'static) {
    PROGRAMS.with_borrow_mut(|p| p.does.insert(name.to_owned(), Rc::new(does)));
}

// `make -n quick` lists `text` from here on.
pub fn listing(text: &str) {
    PROGRAMS.with_borrow_mut(|p| p.listed = Some(text.to_owned()));
}

// Quick is the one check `line`, which does `check`.
pub fn one_check(line: &str, check: impl Fn(&Path) -> (i32, String) + 'static) {
    listing(&format!("{line}\n"));
    does(line, move |at, _| check(at));
}

// The fixture's own quick, its three checks described as its scripts do them.
pub fn described() {
    listing(LISTED);
    does("sh early.sh", |at, _| {
        if at.join("early-red").exists() {
            return (1, "karo/a.py:3:1: F401 unused import\n".to_owned());
        }
        (0, String::new())
    });
    does("sh lint.sh specs/open/features/9001-x/tasks.md", |at, _| {
        lint(at)
    });
    does("touch ruffed # python3 -m ruff check karo/", |at, _| {
        std::fs::write(at.join("ruffed"), "").unwrap();
        (0, String::new())
    });
}

// `lint.sh`: red on each line of the feature's tasks.md, where it has one, and its tasks' own files that cites an `FR-4nn`, the last one of the line named.
pub fn lint(at: &Path) -> (i32, String) {
    let list = "specs/open/features/9001-x/tasks.md";
    let own = std::fs::read_dir(at.join("specs/open/features/9001-x/tasks"));
    let mut own: Vec<String> = own
        .into_iter()
        .flatten()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md"))
        .map(|name| format!("specs/open/features/9001-x/tasks/{name}"))
        .collect();
    own.sort();
    if at.join(list).is_file() {
        own.insert(0, list.to_owned());
    }
    let mut said = String::new();
    for rel in own {
        let text = std::fs::read(at.join(&rel)).unwrap();
        for (n, line) in String::from_utf8_lossy(&text).lines().enumerate() {
            if let Some(id) = cites(line) {
                let n = n + 1;
                said += &format!("{rel}:{n}: cites {id}, which spec.md does not define\n");
            }
        }
    }
    (i32::from(!said.is_empty()), said)
}

// The last `FR-4nn` of `text`.
pub fn cites(text: &str) -> Option<&str> {
    let found = text
        .rmatch_indices("FR-4")
        .map(|(at, _)| text.get(at..at + 6));
    found
        .flatten()
        .find(|id| id.bytes().skip(4).all(|b| b.is_ascii_digit()))
}

// What `cmd` prints where it is a program described here.
fn answer(cmd: &Command) -> Option<Output> {
    let at = cmd.get_current_dir().unwrap_or(Path::new("."));
    let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
    let program = cmd.get_program().to_string_lossy();
    if ["make", "sh"].contains(&&*program) && PROGRAMS.with_borrow(|p| p.real) {
        return None;
    }
    // a script started by its path is a listed program of the project's, run as it stands
    if program == "sh" && args.len() == 1 {
        return None;
    }
    let (name, args) = match &*program {
        "make" => {
            let listed = PROGRAMS.with_borrow(|p| p.listed.clone());
            let none = "make: *** No rule to make target 'quick'.  Stop.\n";
            return Some(listed.map_or_else(|| ended(2, "", none), |l| ended(0, &l, "")));
        }
        "sh" => (args[1].clone().into_owned(), String::new()),
        _ => (program.clone().into_owned(), args.join(" ")),
    };
    let found = PROGRAMS.with_borrow(|p| p.does.get(&name).cloned());
    assert!(found.is_some() || program != "sh", "no check: {name}");
    let (code, out) = found?(at, &args);
    Some(ended(code, &out, ""))
}

fn ended(code: i32, out: &str, err: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.into(),
        stderr: err.into(),
    }
}

// `told` with the programs described here answered before its own git and locks. Its drop takes both off this thread.
fn beside(told: Told) -> Told {
    PROGRAMS.take();
    let git = answering(None).unwrap();
    answering(Some(Rc::new(move |cmd, input| {
        answer(cmd).or_else(|| git(cmd, input))
    })));
    told
}

// [`crate::world::layout_world`] in memory: the coordinator's tree, in the develop branch layout. Its make has no `quick`.
pub fn layout_world(tag: &str) -> (Told, PathBuf) {
    quiet_census();
    let (told, root) = told::layout_world(tag);
    (beside(told), root)
}

// [`crate::tests::repo`] in memory: the repository `<dir>/repo` at its first commit, which `origin/main` holds too.
pub fn repo(tag: &str) -> Told {
    quiet_census();
    let told = unborn(&format!("task-{tag}"));
    let root = crate::tests::root_of(&told);
    written(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    published(&root);
    told
}

// The repository `<dir>/repo` with no commit, for a test that writes its own files there and asks git of no history.
pub fn unborn(tag: &str) -> Told {
    let dir = scratch(tag);
    let root = crate::tests::root_of(&dir);
    beside(told::empty(dir, &root))
}

// `origin/main` at `root`'s HEAD, as a push of it leaves the ref.
pub fn published(root: &Path) {
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

// An empty repository in memory, as `git init` leaves one.
pub fn inited(tag: &str) -> (Told, PathBuf) {
    let dir = scratch(tag);
    let root = dir.path().to_path_buf();
    (beside(told::empty(dir, &root)), root)
}

// Quick is the tree's own Makefile, listed by the real make and run by the real sh, for a test of either.
pub fn real_quick() {
    PROGRAMS.with_borrow_mut(|p| p.real = true);
}
