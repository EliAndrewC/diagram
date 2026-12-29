use super::super::words::Words;
use super::Single;

fn found(list: &str, line: &str) -> Vec<String> {
    let words = Words::of(r#"{"root": ["/bakery"]}"#).unwrap();
    let mut found = Single::of(list).unwrap().found(line, &words);
    found.sort();
    found.into_iter().map(|(_, name)| name).collect()
}

const LIST: &str = r#"{"branches": ["proving", "bake/"], "in full": ["shelf"]}"#;

fn check(line: &str, wanted: &[&str]) {
    assert_eq!(found(LIST, line), wanted, "{line}");
}

// Would catch the repository's git directory told as any other path, and a longer folder's name taken for its own.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn a_path_from_the_repositorys_folder_is_told_and_its_git_directory_apart() {
    check(
        r#""/bakery" /bakery/tools /bakery/.git/log /bakery2/x tools/a.rs ${X:-/bakery/b}"#,
        &[
            "path /bakery",
            "path /bakery/tools",
            "git directory /bakery/.git/log",
            "path /bakery/b",
        ],
    );
}

// Would catch a branch missed in a form that git takes, a field's name or a plain word taken for a branch, and a longer name for a listed one.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn a_branch_is_told_by_its_ref_or_as_a_whole_string() {
    check(
        "[\"origin\", \"shelf\"] refs/heads/proving origin/shelf refs/remotes/origin/proving refs/heads/bake/T",
        &[
            "branch origin\", \"shelf",
            "branch refs/heads/proving",
            "branch origin/shelf",
            "branch refs/remotes/origin/proving",
            "branch refs/heads/bake/T",
        ],
    );
    check(
        r#"["proving", 'proving...HEAD', "HEAD..proving", "proving:a.rs", "bake/{id}"]"#,
        &[
            "branch proving",
            "branch proving...HEAD",
            "branch HEAD..proving",
            "branch proving:a.rs",
            "branch bake/{id}",
        ],
    );
    check(
        r#"{"proving": a["proving"]} "shelf" "proving it" origin/shelf-old refs/heads/proving2"#,
        &[],
    );
}

// Would catch an id missed with its feature or without, and a time, a name in code or a longer word taken for one.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn a_task_is_told_by_its_id_with_or_without_its_feature() {
    check(
        "(532 T12) F532.T07: S1532, 485-T136-x",
        &[
            "task id 532 T12",
            "task id F532.T07",
            "task id S1532",
            "task id 485-T136",
        ],
    );
    check("2026-12-28T10:00Z T00:00 T01_BRANCH MST7 T12345", &[]);
}

// Would catch a reader of ids missed in one of the forms that patterns take here, and the pattern of a time taken for one.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn a_pattern_that_reads_an_id_is_told() {
    check(
        r"\b[ST]\d+ (T\d+[a-z]?) S[0-9]+ [TS]\\d standalone S)[0-9]+ x.starts_with('S')",
        &[
            r"id pattern \b[ST]\d",
            r"id pattern T\d",
            "id pattern S[0-9",
            r"id pattern [TS]\\d",
            "id pattern S)[0-9",
            "id pattern starts_with('S')",
        ],
    );
    check(
        r"\d\dT\d\d:\d\d \d{8}T\d{6} [0-9]T[0-9] starts_with('x')",
        &[],
    );
}

// Would catch a list without branches that takes every line for one, and a bad one passed over.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn a_list_without_branches_tells_the_rest_and_a_bad_branch_is_refused() {
    assert_eq!(found("{}", "refs/heads/proving T12"), ["task id T12"]);
    assert!(Single::of(r#"{"branches": ["("]}"#).is_err());
    assert!(Single::of("no list").is_err());
}
