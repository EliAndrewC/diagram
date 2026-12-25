// The machine's places: one search holds the model, the next waits and says for whom, and an ended holder's place is free.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;

use l7r_base::tempdir::TempDir;

use super::{count, dir, held, take, wanted, Wait};

// A take that looks each millisecond and says its wait at every look, `at_wait` called with how often it has.
fn waited(at: &Path, places: usize, at_wait: &dyn Fn(usize)) -> (bool, Vec<String>) {
    let said = RefCell::new(Vec::new());
    let wait = Wait {
        poll: Duration::from_millis(1),
        notice: Duration::ZERO,
        say: &|s| {
            said.borrow_mut().push(s.to_owned());
            at_wait(said.borrow().len());
        },
    };
    let got = take(at, places, "pid 2 in /b", &wait).is_some();
    (got, said.into_inner())
}

// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn one_place_is_held_waited_for_by_name_and_free_once_its_holder_is_gone() {
    let tmp = TempDir::new("embed-places");
    let at = tmp.path().join("made/here");
    let var = |k: &str| match k {
        "L7R_EMBED_PLACES_DIR" => at.display().to_string(),
        "L7R_EMBED_FROM" => "/a".to_owned(),
        _ => String::new(),
    };
    let first = RefCell::new(held(&var, &|_| ()));
    assert!(first.borrow().is_some());
    // at a count of two the second place is free, though the first is held; nobody has waited yet
    assert_eq!(waited(&at, 2, &|_| ()), (true, Vec::new()));
    assert!(!wanted(&var));
    // held: the next waits, naming the holder at each notice and marking that it waits, until the holder is gone
    let (got, said) = waited(&at, 1, &|n| {
        assert!(wanted(&var));
        if n == 2 {
            first.take();
        }
    });
    // (a child another test forked holds the dropped file until its exec, so the wait can last a few looks more)
    assert!(got && said.len() >= 2);
    let me = format!(
        "held by pid {}, the shared server a search in /a started",
        std::process::id()
    );
    assert!(said[0].contains(&me), "{}", said[0]);
    // the mark is the last holder's alone
    let mark = std::fs::read_to_string(at.join("place-0")).unwrap();
    assert_eq!(mark, "pid 2 in /b");
}

// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn a_directory_that_cannot_be_made_holds_no_place_and_says_so() {
    let tmp = TempDir::new("embed-places-none");
    let file = tmp.path().join("file");
    std::fs::write(&file, "").unwrap();
    let (got, said) = waited(&file.join("under"), 1, &|_| ());
    assert!(!got);
    assert!(said[0].starts_with("l7r-embed: this search holds no place"));
}

// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn the_environment_names_the_directory_and_the_count() {
    let home = |k: &str| if k == "HOME" { "/h" } else { "" }.to_owned();
    assert_eq!(
        dir(&home),
        Some(PathBuf::from("/h/.cache/l7r-embed-places"))
    );
    assert_eq!(dir(&|_| "/p".to_owned()), Some(PathBuf::from("/p")));
    assert!(held(&|_| String::new(), &|_| ()).is_none() && !wanted(&|_| String::new()));
    for (value, n) in [("", 1), ("0", 1), ("x", 1), ("3", 3)] {
        assert_eq!(count(&|_| value.to_owned()), n, "{value}");
    }
}
