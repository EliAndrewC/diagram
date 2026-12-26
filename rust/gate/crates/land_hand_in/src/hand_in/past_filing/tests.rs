// Which moves of `staging` a hand-in reads nothing of; the carry itself is tested in `hand_in/tests/staged.rs`.

use super::unread;

fn reads_none(moved: &[&str], work: &[&str]) -> bool {
    let all = |p: &[&str]| p.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>();
    unread(&all(moved), &all(work))
}

#[test]
fn only_another_feature_s_spec_files_are_unread() {
    let work = [
        "rust/a.rs",
        "specs/open/features/501-x/tasks.md",
        "specs/notes.md",
    ];
    for moved in [
        vec![
            "specs/open/features/500-y/tasks.md",
            "specs/open/features/500-y/plan.md",
        ],
        vec!["specs/open/features/498-z/tasks.md"],
        vec!["specs/other.md"],
        vec![],
    ] {
        assert!(reads_none(&moved, &work), "{moved:?}");
    }
    for moved in [
        "specs/open/features/501-x/plan.md",
        "specs/notes.md",
        "rust/b.rs",
        "docs/process/audits/x.md",
    ] {
        let none = reads_none(&["specs/open/features/500-y/tasks.md", moved], &work);
        assert!(!none, "{moved}");
    }
}
