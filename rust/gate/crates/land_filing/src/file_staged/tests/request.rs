// 477 T308: a filing splits a request.md past the md-size bar (`make request-split`'s step) and files its parts.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{the_draft_stands, with_a_foreign_draft};

const REQUEST_MD: &str = "specs/451-x/request.md";

// A request of `sections` dated `## ` sections of the GM's words, each about `bytes` long.
fn request_of(sections: usize, bytes: usize) -> String {
    let mut text = "# Feature 451 request\n\n".to_owned();
    for n in 1..=sections {
        let _ = write!(text, "## 2026-12-0{n}: the GM's words\n\n");
        text += &"He said a thing worth keeping. ".repeat(bytes / 31);
        text += "\n\n";
    }
    text
}

// 477 T308, RED FIRST: `make request-split F=` (477 T294) was run by hand, so a request.md the session appended past the md-size
// bar was filed onto `staging` whole and left for the next lane gate's md-size red. A filing that finds a request.md it commits
// past the bar splits it first - its sections into request/ parts, the index within the bar, all of it in the filing's commit, said
// - and a request.md within the bar is filed as it stands; another agent's draft is left alone either way.
#[test]
fn a_filing_splits_a_request_past_the_md_size_bar_into_its_parts_and_files_them() {
    let w = with_a_foreign_draft("file-staged-request-split");
    put(&w.root, REQUEST_MD, &request_of(1, 4_000));
    git(&w.root, &["add", "--", REQUEST_MD]);
    git(&w.root, &["commit", "-qm", "the request"]);
    // within the bar: filed as it stands, nothing split
    put(&w.root, REQUEST_MD, &request_of(2, 4_000));
    let said = file(&w.root, "451: the GM's words", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("request-split"), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        REQUEST_MD
    );
    assert!(!w.root.join("specs/451-x/request").exists());
    // past the bar: split, the index and every part in the one commit, staging at it
    let whole = request_of(3, 9_000);
    assert!(whole.len() > l7r_records::features::archive::MD_BOUND);
    put(&w.root, REQUEST_MD, &whole);
    let said = file(&w.root, "451: the GM's words again", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(&format!("file-staged: {REQUEST_MD} was past the 20000-byte md-size bar, so it was split (make request-split, 477 T294) and filed with its parts: specs/451-x/request/01-")),
        "{}",
        said.stdout
    );
    let shown = git(&w.root, &["show", "--format=", "--name-only", "HEAD"]);
    assert!(
        shown.starts_with(&format!("{REQUEST_MD}\nspecs/451-x/request/01-")),
        "{shown}"
    );
    assert_eq!(shown.lines().count(), 3, "{shown}");
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    let index = git(&w.root, &["cat-file", "-s", &format!("HEAD:{REQUEST_MD}")]);
    assert!(index.parse::<usize>().unwrap() < 20_000, "{index}");
    // the GM's words read back whole from what was filed
    assert_eq!(
        l7r_records::features::archive::request::full(&w.root.join("specs/451-x")),
        whole
    );
    assert_eq!(
        git(
            &w.root,
            &[
                "status",
                "--porcelain",
                "--",
                "specs/451-x/request",
                REQUEST_MD
            ]
        ),
        ""
    );
    the_draft_stands(&w);
}

// 477 T411 (RN-190), RED FIRST: a request.md a commit on the clone's HEAD carried past the bar, `staging` not yet holding it (a
// spec-cycle's own commit), is rolled over in a commit of its own before the filing - by a plain filing with nothing else to commit
// and by `COMMITTED=1` alike - and the session's uncommitted edits elsewhere are left as they stand.
#[test]
fn a_request_a_commit_carried_past_the_md_size_bar_is_split_in_a_commit_of_its_own_before_the_filing(
) {
    for committed in [false, true] {
        let w = with_a_foreign_draft(if committed {
            "file-staged-request-carried-c"
        } else {
            "file-staged-request-carried"
        });
        let whole = request_of(3, 9_000);
        put(&w.root, REQUEST_MD, &whole);
        git(&w.root, &["add", "--", REQUEST_MD]);
        git(&w.root, &["commit", "-qm", "451: the spec-cycle's request"]);
        let said = if committed {
            super::super::file_committed(&w.root, None)
        } else {
            file(&w.root, "", &[], None)
        };
        assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
        assert!(
            said.stdout.contains(&format!(
                "file-staged: {REQUEST_MD} was past the 20000-byte md-size bar, so it was split"
            )),
            "{}",
            said.stdout
        );
        assert_eq!(
            git(&w.root, &["log", "-1", "--format=%s", STAGING]),
            "451: request.md rolled over at the md-size bar (make file-staged, 477 T411)"
        );
        assert!(
            git(
                &w.root,
                &["cat-file", "-s", &format!("{STAGING}:{REQUEST_MD}")]
            )
            .parse::<usize>()
            .unwrap()
                < 20_000
        );
        assert_eq!(
            l7r_records::features::archive::request::full(&w.root.join("specs/451-x")),
            whole
        );
        the_draft_stands(&w);
    }
}

// 477 T411: a carried request.md within the bar is filed as it stands; one past it that the session is still editing is the
// session's, never rolled under the edit by `COMMITTED=1` - and since filed it would stand whole on `staging`, the filing is
// refused, `staging` unmoved, the edit kept, the plain filing that rolls it named.
#[test]
fn a_carried_request_within_the_bar_or_with_an_uncommitted_edit_is_not_rolled_over() {
    let w = with_a_foreign_draft("file-staged-request-carried-left");
    put(&w.root, REQUEST_MD, &request_of(2, 4_000));
    git(&w.root, &["add", "--", REQUEST_MD]);
    git(&w.root, &["commit", "-qm", "451: a request within the bar"]);
    let said = super::super::file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("md-size bar"), "{}", said.stdout);
    // carried within the bar and edited since: left as it stands, the filing going on
    put(&w.root, REQUEST_MD, &request_of(2, 5_000));
    git(&w.root, &["commit", "-qam", "451: still within the bar"]);
    let within = request_of(2, 5_000) + "## 2026-12-09: an edit\n";
    put(&w.root, REQUEST_MD, &within);
    let said = super::super::file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("md-size bar"), "{}", said.stdout);
    assert_eq!(
        std::fs::read_to_string(w.root.join(REQUEST_MD)).unwrap(),
        within
    );
    put(&w.root, REQUEST_MD, &request_of(3, 9_000));
    git(&w.root, &["commit", "-qam", "451: past the bar"]);
    let edit = request_of(3, 9_000) + "## 2026-12-09: more\n";
    put(&w.root, REQUEST_MD, &edit);
    let tip = w.rev(STAGING);
    let said = super::super::file_committed(&w.root, None);
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    let why = format!("file-staged: refused - {STAGING} unmoved: {REQUEST_MD} stands past the 20000-byte md-size bar in a commit the clone's HEAD carries and holds an uncommitted edit");
    assert!(said.stderr.starts_with(&why), "{}", said.stderr);
    assert!(
        said.stderr.contains("make file-staged MSG="),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), tip);
    assert_eq!(
        std::fs::read_to_string(w.root.join(REQUEST_MD)).unwrap(),
        edit
    );
    assert!(!w.root.join("specs/451-x/request").exists());
    // the plain filing commits the edit and rolls it over with it, staging moved
    let said = file(&w.root, "451: the GM's words", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(w.root.join("specs/451-x/request").exists());
}

// 477 T411 (RN-190), RED FIRST: a .md no tool rolls that the clone's commits grew past the bar (a reviewer-notes part, a row-index
// CLAUDE.md) was filed onto `staging` unjudged and first refused at the lane; md-size now judges the filing in its scratch tree and
// refuses it, `staging` unmoved and the clone's commits kept - the session's uncommitted drafts never judged.
#[test]
fn a_filing_whose_commits_grow_a_non_rolling_md_past_the_bar_is_refused_by_md_size() {
    let w = with_a_foreign_draft("file-staged-md-size");
    let tip = w.rev(STAGING);
    // a draft past the bar the session has not committed is no part of the filing
    put(&w.root, "docs/draft.md", &"a draft line\n".repeat(2_000));
    put(
        &w.root,
        "docs/rows.md",
        &"a row of the index\n".repeat(1_200),
    );
    git(&w.root, &["add", "--", "docs/rows.md"]);
    git(&w.root, &["commit", "-qm", "the rows"]);
    let head = w.rev("HEAD");
    let said = super::super::file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}{}", said.stdout, said.stderr);
    let why = format!("file-staged: refused - nothing filed, {STAGING} unmoved: md-size refused a .md the clone's commits touch");
    assert!(said.stderr.starts_with(&why), "{}", said.stderr);
    assert!(said.stderr.contains("docs/rows.md"), "{}", said.stderr);
    assert!(!said.stderr.contains("docs/draft.md"), "{}", said.stderr);
    assert_eq!((w.rev(STAGING), w.rev("HEAD")), (tip, head));
    // within the bar again: filed
    put(&w.root, "docs/rows.md", "a row of the index\n");
    git(&w.root, &["commit", "-qam", "the rows split"]);
    let said = super::super::file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let filed = git(
        &w.root,
        &["cat-file", "-s", &format!("{STAGING}:docs/rows.md")],
    );
    assert_eq!(filed, "19");
}
