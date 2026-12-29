// The two rules on scratch repositories: a checks brief both sides added, taken at its appended side, and a criss-cross merge's file
// asked again of each real merge base.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::{by_real_bases, checks_brief, conflicted, is_checks_brief, Bases, APPENDED};
use crate::held::{asked, repo};

const BRIEF: &str = "specs/open/features/451-x/briefs/c8-checks.md";
const STUB: &str = "# C8 checks\n";

// `files` committed in `root` on top of `from`, with the message `msg`: the new commit's sha.
fn commit_on(root: &Path, from: &str, files: &[(&str, &str)], msg: &str) -> String {
    git(root, &["checkout", "-q", "--detach", from]);
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", msg]);
    git(root, &["rev-parse", "HEAD"])
}

// `theirs` merged onto `ours`, left in progress. Its exit code is not asserted, since a conflict's is not 0.
fn merging(root: &Path, ours: &str, theirs: &str) {
    git(root, &["checkout", "-q", "--detach", ours]);
    let _ = asked(root, &["merge", "-q", "--no-commit", "--no-ff", theirs]);
}

#[test]
fn a_checks_brief_is_a_briefs_file_named_checks() {
    assert!(is_checks_brief(BRIEF));
    for path in [
        "specs/open/features/451-x/briefs/c8-check.md",
        "specs/open/features/451-x/c8-checks.md",
        "docs/451-x/briefs/c8-checks.md",
        "specs/open/features/451-x/briefs/x/c8-checks.md",
    ] {
        assert!(!is_checks_brief(path), "{path}");
    }
}

#[test]
fn a_checks_brief_both_sides_added_is_taken_where_one_side_appended_to_the_other() {
    let (_dir, root) = repo("crossed-brief");
    let start = git(&root, &["rev-parse", "HEAD"]);
    let longer = format!("{STUB}- a check\n");
    let stub = commit_on(&root, &start, &[(BRIEF, STUB)], "stub");
    let appended = commit_on(&root, &start, &[(BRIEF, &longer)], "appended");
    let other = commit_on(&root, &start, &[(BRIEF, "# another\n")], "other");
    // either side may hold the stub
    for (ours, theirs) in [(&stub, &appended), (&appended, &stub)] {
        merging(&root, ours, theirs);
        assert_eq!(
            checks_brief(&root, BRIEF),
            Ok(Some((longer.clone(), APPENDED)))
        );
        git(&root, &["merge", "--abort"]);
    }
    // two texts neither extends: no rule
    merging(&root, &stub, &other);
    assert_eq!(checks_brief(&root, BRIEF), Ok(None));
    git(&root, &["merge", "--abort"]);
    // a base that holds the brief: the words' rule, not this one
    let based = commit_on(&root, &stub, &[(BRIEF, &longer)], "on the stub");
    let beside = commit_on(
        &root,
        &stub,
        &[(BRIEF, &format!("{STUB}- another\n"))],
        "beside",
    );
    merging(&root, &based, &beside);
    assert_eq!(checks_brief(&root, BRIEF), Ok(None));
    git(&root, &["merge", "--abort"]);
    // no merge in progress: no stage a side holds, no rule
    assert_eq!(checks_brief(&root, BRIEF), Ok(None));
    // not a checks brief at all
    assert_eq!(checks_brief(&root, "a.md"), Ok(None));
}

#[test]
fn a_criss_cross_is_asked_of_each_real_base_and_taken_only_where_all_agree() {
    let (_dir, root) = repo("crossed-bases");
    let first = commit_on(&root, "HEAD", &[("f", "r\n")], "r");
    let left = commit_on(&root, &first, &[("f", "c\n")], "c");
    let right = commit_on(&root, &first, &[("f", "e\n")], "e");
    // each side merges c and e by hand
    merging(&root, &left, &right);
    put(&root, "f", "s\n");
    git(&root, &["commit", "-qam", "s"]);
    let ours = git(&root, &["rev-parse", "HEAD"]);
    merging(&root, &left, &right);
    put(&root, "f", "p\n");
    git(&root, &["commit", "-qam", "p"]);
    let theirs = git(&root, &["rev-parse", "HEAD"]);
    let sides = vec!["virtual\n".to_owned(), "s\n".to_owned(), "p\n".to_owned()];
    let asked = std::cell::RefCell::new(Vec::new());
    let agree = |three: Vec<String>| -> Result<(String, &'static str), String> {
        asked.borrow_mut().push(three);
        Ok(("merged\n".to_owned(), "rule"))
    };
    // no merge in progress, or one with a single base: not asked
    git(&root, &["checkout", "-q", "--detach", &ours]);
    assert_eq!(by_real_bases(&root, "f", &sides, &agree), Ok(Bases::One));
    let other = commit_on(&root, &left, &[("h", "x\n")], "x");
    merging(&root, &ours, &other);
    assert_eq!(by_real_bases(&root, "f", &sides, &agree), Ok(Bases::One));
    git(&root, &["merge", "--abort"]);
    merging(&root, &ours, &theirs);
    // every base agreeing: taken; each base's text, the sides kept
    assert_eq!(
        by_real_bases(&root, "f", &sides, &agree),
        Ok(Bases::Agreed("merged\n".to_owned(), "rule"))
    );
    let mut bases: Vec<String> = asked.borrow().iter().map(|t| t[0].clone()).collect();
    bases.sort();
    assert_eq!(bases, ["c\n", "e\n"]);
    assert!(asked
        .borrow()
        .iter()
        .all(|t| t[1] == "s\n" && t[2] == "p\n"));
    // the bases disagreeing, or one refusing: the rule's text is not taken
    let differ = |three: Vec<String>| -> Result<(String, &'static str), String> {
        Ok((three[0].clone(), "rule"))
    };
    assert_eq!(
        by_real_bases(&root, "f", &sides, &differ),
        Ok(Bases::Differ)
    );
    assert_eq!(
        by_real_bases(&root, "f", &sides, &|_| Err("no".to_owned())),
        Ok(Bases::Differ)
    );
    // a base lacking the file holds it empty
    let empty = |three: Vec<String>| -> Result<(String, &'static str), String> {
        Ok((three[0].clone(), "rule"))
    };
    assert_eq!(
        by_real_bases(&root, "g", &sides, &empty),
        Ok(Bases::Agreed(String::new(), "rule"))
    );
}

#[test]
fn a_virtual_base_holding_its_bases_conflict_is_told_by_its_marker() {
    assert!(conflicted(
        "a\n<<<<<<<<< Temporary merge branch 1\nb\n=========\n>>>>>>>>> Temporary merge branch 2\n"
    ));
    assert!(!conflicted("a\nb\n"));
}

// A criss-cross whose virtual base holds its bases' conflict and whose real bases answer differently stops, and is never read by the
// tasks.md rule, which would take the marker lines for its own and file them.
#[test]
fn a_virtual_base_with_its_conflict_stops_where_the_real_bases_differ() {
    use karo_gate_land_base::testkit::TASKS;
    const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
    let (dir, root) = repo("crossed-virtual");
    let at = |extra: &str| TASKS.replace("- [ ] T9 nine\n", &format!("- [ ] T9 nine\n{extra}"));
    let r = commit_on(&root, "HEAD", &[(TASKS_MD, &at("- [ ] T19 r\n"))], "r");
    let c = commit_on(&root, &r, &[(TASKS_MD, TASKS)], "c");
    let e = commit_on(
        &root,
        &r,
        &[(TASKS_MD, &at("- [ ] T19 r\n- [ ] T21 e\n"))],
        "e",
    );
    let mut heads = Vec::new();
    for edit in ["x", "y"] {
        merging(&root, &c, &e);
        put(
            &root,
            TASKS_MD,
            &at(&format!("- [ ] T19 {edit}\n- [ ] T21 e\n")),
        );
        git(&root, &["commit", "-qam", edit]);
        heads.push(git(&root, &["rev-parse", "HEAD"]));
    }
    merging(&root, &heads[0], &heads[1]);
    let scratch = dir.join("scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    let read = super::super::Unmerged::read(&root, &[&TASKS_MD.to_owned()]).unwrap();
    assert_eq!(
        super::super::resolved(&root, &scratch, (TASKS_MD, &read), "HEAD"),
        Err(super::VIRTUAL.to_owned())
    );
}

// A criss-cross whose real bases hold the file alike resolves it by its rule once for all of them, taken as they agree.
#[test]
fn a_criss_cross_whose_real_bases_agree_is_taken_by_its_rule() {
    use karo_gate_land_base::testkit::TASKS;
    const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
    let (dir, root) = repo("crossed-agreed");
    let r = git(&root, &["rev-parse", "HEAD"]);
    let c = commit_on(&root, &r, &[("h", "c\n")], "c");
    let e = commit_on(&root, &r, &[("h", "e\n")], "e");
    let mut heads = Vec::new();
    for task in ["T22 x", "T23 y"] {
        merging(&root, &c, &e);
        put(&root, "h", "m\n");
        put(
            &root,
            TASKS_MD,
            &TASKS.replace("- [ ] T9 nine\n", &format!("- [ ] T9 nine\n- [ ] {task}\n")),
        );
        git(&root, &["commit", "-qam", task]);
        heads.push(git(&root, &["rev-parse", "HEAD"]));
    }
    merging(&root, &heads[0], &heads[1]);
    let scratch = dir.join("scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    let read = super::super::Unmerged::read(&root, &[&TASKS_MD.to_owned()]).unwrap();
    let (text, _) = super::super::resolved(&root, &scratch, (TASKS_MD, &read), "HEAD").unwrap();
    let both = text.contains("- [ ] T22 x\n") && text.contains("- [ ] T23 y\n");
    assert!(both, "{text}");
}
