// The machine's places (501 T97): one search holds the model, the next waits and says for whom, and an ended holder's place is free.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;

use l7r_base::tempdir::TempDir;

use super::{count, dir, held, take, Wait};

// A take that looks each millisecond and says its wait at every look, its caller gone at the `looks`th.
fn waited(at: &Path, places: usize, looks: usize) -> (Result<bool, String>, Vec<String>) {
    let said = RefCell::new(Vec::new());
    let left = RefCell::new(looks);
    let wait = Wait {
        poll: Duration::from_millis(1),
        notice: Duration::ZERO,
        orphaned: &|| {
            let mut n = left.borrow_mut();
            *n = n.saturating_sub(1);
            *n == 0
        },
        say: &|s| said.borrow_mut().push(s.to_owned()),
    };
    let got = take(at, places, "pid 2 in /b", &wait).map(|f| f.is_some());
    (got, said.into_inner())
}

#[test]
fn one_place_is_held_waited_for_by_name_and_free_once_its_holder_is_gone() {
    let tmp = TempDir::new("embed-places");
    let at = tmp.path().join("made/here");
    let var = |k: &str| match k {
        "L7R_EMBED_PLACES_DIR" => at.display().to_string(),
        _ => String::new(),
    };
    let first = held(&var, &|_| ()).unwrap();
    assert!(first.is_some());
    // held: the next waits, naming the holder at each notice, and ends once its caller has gone
    let (got, said) = waited(&at, 1, 3);
    assert_eq!(
        got.unwrap_err(),
        "its caller ended while it waited for a place"
    );
    assert_eq!(said.len(), 2);
    let me = format!("held by pid {} in ", std::process::id());
    assert!(said[0].contains(&me), "{}", said[0]);
    // at a count of two the second place is free, though the first is held
    assert_eq!(waited(&at, 2, 1), (Ok(true), Vec::new()));
    drop(first);
    assert_eq!(waited(&at, 1, 1), (Ok(true), Vec::new()));
    // the mark is the last holder's alone
    let mark = std::fs::read_to_string(at.join("place-0")).unwrap();
    assert_eq!(mark, "pid 2 in /b");
}

#[test]
fn a_directory_that_cannot_be_made_holds_no_place_and_says_so() {
    let tmp = TempDir::new("embed-places-none");
    let file = tmp.path().join("file");
    std::fs::write(&file, "").unwrap();
    let (got, said) = waited(&file.join("under"), 1, 1);
    assert_eq!(got, Ok(false));
    assert!(said[0].starts_with("l7r-embed: this search holds no place"));
}

#[test]
fn the_environment_names_the_directory_and_the_count() {
    let home = |k: &str| if k == "HOME" { "/h" } else { "" }.to_owned();
    assert_eq!(
        dir(&home),
        Some(PathBuf::from("/h/.cache/l7r-embed-places"))
    );
    assert_eq!(dir(&|_| "/p".to_owned()), Some(PathBuf::from("/p")));
    assert!(held(&|_| String::new(), &|_| ()).unwrap().is_none());
    for (value, n) in [("", 1), ("0", 1), ("x", 1), ("3", 3)] {
        assert_eq!(count(&|_| value.to_owned()), n, "{value}");
    }
}
