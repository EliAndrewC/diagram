//! 462 T564: a hold reads each file once, a hold inside it joins it, and a hold ends with its call, a panic's unwinding included.

use super::{files, held, read, reads, text};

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
