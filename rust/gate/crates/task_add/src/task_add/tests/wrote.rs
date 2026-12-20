// What a filing says it WROTE (477 T132): the tier review's carry commits that alone on the coordinator's tree's HEAD (`lane`'s
// `review/own.rs`), so a change a filing made and did not name is left there uncommitted, the case 468 T117 exists for.

use super::{quick_repo, words};
use crate::tests::env_of;

// 477 T132: a kept filing names each file and the exact text it put there (the tier review's carry commits those alone); a filing
// quick refuses, withdrawn, names none, nor does a call refused before anything is written. 477 T588: neither moves a record - the
// ticked T09 stays in tasks.md for the writer onto `staging` to archive.
#[test]
fn a_kept_filing_names_the_text_it_wrote_and_a_refused_one_none() {
    let (_dir, root) = quick_repo("task-add-wrote");
    let d = root.join("specs/9001-x");
    let (refused, none) =
        super::super::cli_wrote_with(&words(&["9001"]), &root, "cite FR-404 bare", &env_of(&[]));
    assert_eq!(
        (refused.code, none.inserted.len()),
        (2, 0),
        "{}",
        refused.stderr
    );
    assert_eq!(none.moved, []);
    let (kept, wrote) =
        super::super::cli_wrote_with(&words(&["9001"]), &root, "a clean line", &env_of(&[]));
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert_eq!(wrote.moved, []);
    assert!(std::fs::read_to_string(d.join("tasks.md"))
        .unwrap()
        .contains("- [x] T09 done"));
    let paths: Vec<_> = wrote.inserted.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(paths, [d.join("tasks.md"), d.join("plan.md")]);
    for (path, text) in &wrote.inserted {
        assert!(std::fs::read_to_string(path)
            .unwrap()
            .contains(text.as_str()));
        assert!(text.contains("T10"), "{text}");
    }
    let boxed = &wrote.inserted[0].1;
    assert!(boxed.starts_with("- [ ] T10 a clean line\n"), "{boxed}");
    let (usage, nothing) = super::super::cli_wrote(&[], &root, "");
    assert_eq!(
        (usage.code, nothing),
        (2, super::super::wrote::Wrote::default())
    );
}
