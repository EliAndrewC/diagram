// A hold reads each file once, a hold inside it joins it, and a hold ends with its call, a panic's unwinding included.

use super::{files, held, made, makes, read, reads, text};

#[test]
fn a_hold_reads_once_joins_an_inner_hold_and_ends_with_its_call() {
    let root = crate::tempdir::TempDir::new("shared-held");
    let path = root.join("x.md");
    std::fs::write(&path, "one").unwrap();
    let _ = reads();
    assert_eq!(read(&path).as_deref(), Some("one"));
    assert_eq!(text(&path), "one");
    assert_eq!(reads()[&path], 2);
    let inside = held(|| {
        let first = text(&path);
        std::fs::write(&path, "two").unwrap();
        let inner = held(|| files(&root)("x.md"));
        (first, inner, read(&path), read(&root.join("none.md")))
    });
    assert_eq!(
        inside,
        (
            "one".to_owned(),
            Some("one".to_owned()),
            Some("one".to_owned()),
            None
        )
    );
    assert_eq!(reads()[&path], 1);
    assert_eq!(read(&path).as_deref(), Some("two"));
    let unwound = std::panic::catch_unwind(|| held(|| panic!("inside")));
    assert!(unwound.is_err());
    assert_eq!(read(&path).as_deref(), Some("two"));
    assert_eq!(reads()[&path], 2);
}

// Catches a thing made again within a hold, one directory's given for another's, and one kept past the hold's end, a panic's included.
#[test]
fn a_thing_is_made_once_a_directory_in_a_hold_and_each_time_outside_it() {
    let (a, b) = (std::path::Path::new("a"), std::path::Path::new("b"));
    let _ = makes();
    let len = |dir: &std::path::Path, n: usize| *made("length", dir, || n);
    assert_eq!((len(a, 1), len(a, 2)), (1, 2));
    assert_eq!(makes()["length"], 2);
    let inside = held(|| (len(a, 3), held(|| len(a, 4)), len(a, 5), len(b, 6)));
    assert_eq!(inside, (3, 3, 3, 6));
    assert_eq!(makes()["length"], 2);
    assert_eq!(len(a, 7), 7);
    let unwound = std::panic::catch_unwind(|| {
        held(|| {
            let _ = made("length", std::path::Path::new("a"), || 8_usize);
            panic!("inside")
        })
    });
    assert!(unwound.is_err());
    assert_eq!(len(a, 9), 9);
}
