use super::{id, now, pinned, Reading};
use karo_text::names::STAGING;
use std::cell::RefCell;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

// What git answers on this thread: `tip` (empty: no such ref), each ask counted.
struct Told {
    tip: Rc<RefCell<(String, usize)>>,
    before: Option<Rc<crate::spawn::Answers>>,
}

impl Told {
    fn at(tip: &str) -> Self {
        let tip = Rc::new(RefCell::new((tip.to_owned(), 0)));
        let said = Rc::clone(&tip);
        let answer = move |_: &Command, _: &str| {
            let mut said = said.borrow_mut();
            said.1 += 1;
            Some(Output {
                status: ExitStatus::from_raw(i32::from(said.0.is_empty()) << 8),
                stdout: format!("{}\n", said.0).into_bytes(),
                stderr: Vec::new(),
            })
        };
        let before = crate::spawn::answering(Some(Rc::new(answer)));
        Self { tip, before }
    }

    fn moved(&self, tip: &str) {
        tip.clone_into(&mut self.tip.borrow_mut().0);
    }

    fn asks(&self) -> usize {
        self.tip.borrow().1
    }
}

impl Drop for Told {
    fn drop(&mut self) {
        crate::spawn::answering(self.before.take());
    }
}

// Would catch: a ref asked of git at each read of one reading, an answer kept past its reading, and one older than a reading given in it.
#[test]
fn a_ref_is_asked_once_a_reading_and_afresh_in_the_next() {
    let git = Told::at("one");
    let at = Path::new("/no-such-repository");
    let tip = || id(at, STAGING).unwrap();
    assert_eq!((tip(), tip(), git.asks()), ("one".into(), "one".into(), 2));
    let outer = Reading::begin();
    assert_eq!((tip(), tip(), git.asks()), ("one".into(), "one".into(), 3));
    git.moved("two");
    let both = (tip(), now(at, STAGING).unwrap());
    assert_eq!(both, ("one".into(), "two".into()));
    assert_eq!(pinned(at, STAGING), "one");
    let inner = Reading::begin();
    assert_eq!((tip(), tip(), git.asks()), ("two".into(), "two".into(), 5));
    drop(inner);
    assert_eq!((tip(), git.asks()), ("one".into(), 5));
    drop(outer);
    assert_eq!((tip(), git.asks()), ("two".into(), 6));
    let named = (pinned(at, STAGING), git.asks());
    assert_eq!(named, (STAGING.into(), 6), "no reading, nothing asked");
}

// Would catch: a ref not there yet answered as missing for the whole reading, and a name each tree reads its own way kept.
#[test]
fn a_ref_that_is_not_there_and_a_name_of_one_tree_are_asked_again() {
    let git = Told::at("");
    let at = Path::new("/no-such-repository");
    let _reading = Reading::begin();
    assert_eq!(
        (id(at, STAGING), id(at, STAGING), git.asks()),
        (None, None, 2)
    );
    git.moved("one");
    assert_eq!(id(at, STAGING).as_deref(), Some("one"));
    git.moved("two");
    assert_eq!(id(at, STAGING).as_deref(), Some("one"));
    assert_eq!(id(at, "HEAD").as_deref(), Some("two"));
    let specs = format!("{}:specs", "a1".repeat(20));
    assert_eq!(id(at, &specs).as_deref(), Some("two"));
    git.moved("three");
    assert_eq!(id(at, "HEAD").as_deref(), Some("three"));
    assert_eq!(id(at, &specs).as_deref(), Some("two"), "a commit's own");
}

// Would catch: each tree of a repository asking for itself, and one repository answered with another's ref.
#[test]
fn the_trees_of_a_repository_share_an_answer_and_two_repositories_do_not() {
    let dir = crate::tempdir::TempDir::new("ref-tips");
    let [one, two, tree] = ["one", "two", "tree"].map(|n| dir.path().join(n));
    for main in [&one, &two] {
        std::fs::create_dir_all(main.join(".git/worktrees/t")).unwrap();
    }
    std::fs::create_dir_all(&tree).unwrap();
    let own = one.join(".git/worktrees/t");
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    let git = Told::at("one");
    let _reading = Reading::begin();
    let tip = |at: &Path| id(at, STAGING).unwrap();
    let all = [tip(&one), tip(&one.join(".git")), tip(&tree)];
    assert_eq!((all, git.asks()), (["one"; 3].map(str::to_owned), 1));
    git.moved("two");
    assert_eq!((tip(&two), git.asks()), ("two".into(), 2));
}

// Would catch: a commit's own tree asked of git again by each step of a command that is no one reading, or one repository's answer given
// for another's.
#[test]
fn what_an_id_names_is_asked_once_whatever_reading_stands() {
    let git = Told::at("tree");
    let (at, other) = (Path::new("/no-such-repository"), Path::new("/another"));
    let name = format!("{}:specs", "a".repeat(40));
    let ask = |at: &Path| (id(at, &name).unwrap(), git.asks());
    assert_eq!(ask(at), ("tree".into(), 1));
    assert_eq!(ask(at), ("tree".into(), 1));
    let reading = Reading::begin();
    assert_eq!(ask(at), ("tree".into(), 1));
    drop(reading);
    assert_eq!(ask(other), ("tree".into(), 2));
}
