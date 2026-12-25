// A function refused as too long is split by its steps, not trimmed to just under the bar (`fn_length/split.rs`): the tree
// remembers the refusal, and the function and each one split from it pass again only at the lower bar, or with a stated reason.

use std::path::{Path, PathBuf};

use super::super::fn_length::run;
use super::fakes::{self, commit, git};

const LIB: &str = "rust/c/src/lib.rs";

// A function `name` of the steps `steps`, one line each, its own lines told from another's by their number.
fn of(name: &str, steps: std::ops::Range<usize>) -> String {
    let body: String = steps.map(|i| format!("    step_{i}();\n")).collect();
    format!("fn {name}() {{\n{body}}}\n")
}

// A repository whose one crate's library is `text`, committed on `develop`.
fn world(tag: &str, text: &str) -> (l7r_base::tempdir::TempDir, PathBuf) {
    let dir = l7r_base::tempdir::TempDir::new(tag);
    let root = std::fs::canonicalize(dir.path()).unwrap();
    fakes::held(&root);
    std::fs::create_dir_all(root.join("rust/c/src")).unwrap();
    std::fs::write(root.join("rust/c/Cargo.toml"), "[package]\nname = \"c\"\n").unwrap();
    put(&root, text);
    commit(&root, "base");
    git(&root, &["branch", "develop"]);
    (dir, root)
}

fn put(root: &Path, text: &str) {
    std::fs::write(root.join(LIB), text).unwrap();
}

// The pool's registry says the tree is held for `task` since `since`, started at its HEAD.
fn hold(root: &Path, task: &str, since: &str) {
    let head = l7r_gate_core::plan::git_line(root, &["rev-parse", "HEAD"]);
    let held = serde_json::json!({"trees": [{"tree": root, "feature": "9001", "tasks": [task], "since": since,
        "start": "develop", "base": head}]});
    std::fs::write(
        root.join(".git").join(l7r_base::builder_pool::FILE),
        held.to_string(),
    )
    .unwrap();
}

// `rust fn-length --base develop`: its exit and what it said.
fn asked(root: &Path) -> (i32, String) {
    let reply = run(root, &["--base".to_owned(), "develop".to_owned()]);
    (reply.code, reply.stdout + &reply.stderr)
}

// `rust fn-length --held`, the fix-up's own ask.
fn held(root: &Path) -> (i32, String) {
    let reply = run(root, &["--held".to_owned()]);
    (reply.code, reply.stdout + &reply.stderr)
}

#[test]
fn a_refused_function_trimmed_to_just_under_the_bar_is_refused_again() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.lower_bar_once_refused.
    let (_dir, root) = world("497-t37-trimmed", "fn small() {}\n");
    hold(&root, "T37", "t1");
    put(&root, &of("bundle", 0..106));
    let (code, said) = asked(&root);
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("name its steps"), "{said}");
    // trimmed: one 15-line step moved out, 91 left
    put(
        &root,
        &format!("{}{}", of("bundle", 15..106), of("step", 0..15)),
    );
    let (code, said) = asked(&root);
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("fn bundle: 91 lines"), "{said}");
    assert!(said.contains("70 lines"), "{said}");
    assert!(said.contains("// ONE STEP: <reason>"), "{said}");
    assert!(!said.contains("fn step"), "{said}");
    // split by its steps it passes, at the lower bar itself
    put(
        &root,
        &format!("{}{}", of("bundle", 36..106), of("first", 0..36)),
    );
    let (code, said) = asked(&root);
    assert_eq!(code, 0, "{said}");
}

#[test]
fn a_function_split_from_a_refused_one_is_held_to_the_lower_bar() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.pieces_held_too.
    let (_dir, root) = world("497-t37-piece", &of("stood", 0..80));
    put(
        &root,
        &format!("{}{}", of("stood", 0..80), of("long", 0..150)),
    );
    assert_eq!(asked(&root).0, 1);
    // the piece is told by the refused function's lines it holds, in another file too; a function that stood at the base is no piece
    put(
        &root,
        &format!("{}{}", of("stood", 0..81), of("long", 0..65)),
    );
    let other = root.join("rust/c/src/other.rs");
    std::fs::write(&other, of("rest", 65..150)).unwrap();
    let (code, said) = asked(&root);
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains("other.rs:1 fn rest: 85 lines, split from fn long"),
        "{said}"
    );
    assert!(!said.contains("fn stood"), "{said}");
    // a new function of its own lines is none of the refused one's, and keeps the 100-line bar
    std::fs::write(&other, of("unlike", 500..595)).unwrap();
    let (code, said) = asked(&root);
    assert_eq!(code, 0, "{said}");
}

#[test]
fn a_function_no_check_refused_keeps_the_hundred_line_bar() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.lower_bar_once_refused.
    let (_dir, root) = world("497-t37-never", "fn small() {}\n");
    put(&root, &of("near", 0..100));
    let (code, said) = asked(&root);
    assert_eq!(code, 0, "{said}");
}

#[test]
fn a_function_that_is_one_step_passes_with_its_reason_stated_above_it() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.one_step_reason.
    let (_dir, root) = world("497-t37-reason", "fn small() {}\n");
    put(&root, &of("table", 0..101));
    assert_eq!(asked(&root).0, 1);
    let with = |above: &str| format!("fn small() {{}}\n\n{above}{}", of("table", 0..90));
    for weak in [
        "",
        "// ONE STEP: long\n",
        "// ONE STEP: it lists every row of the one table\n\n",
        "// a note that is ONE STEP: in no form it takes\n",
    ] {
        put(&root, &with(weak));
        let (code, said) = asked(&root);
        assert_eq!(code, 1, "{weak:?}: {said}");
    }
    put(
        &root,
        &with("// what it does\n// ONE STEP: it lists every row of the one table\n#[must_use]\n"),
    );
    let (code, said) = asked(&root);
    assert_eq!(code, 0, "{said}");
    // the reason lifts the lower bar alone, never clippy's own
    put(
        &root,
        &format!(
            "// ONE STEP: it lists every row of the one table\n{}",
            of("table", 0..101)
        ),
    );
    assert_eq!(asked(&root).0, 1);
}

#[test]
fn the_memory_is_the_task_s_and_ends_with_its_hold() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.refusal_remembered.
    let (_dir, root) = world("497-t37-hold", "fn small() {}\n");
    hold(&root, "T37", "t1");
    put(&root, &of("bundle", 0..106));
    assert_eq!(asked(&root).0, 1);
    put(&root, &of("bundle", 0..91));
    assert_eq!(asked(&root).0, 1);
    // the tree handed to the next task remembers nothing of this one's
    hold(&root, "T38", "t2");
    let (code, said) = asked(&root);
    assert_eq!(code, 0, "{said}");
}

// The lane's lint refused the function in the lane's own tree; the fix-up builder's tree stands at the batch that holds it.
#[test]
fn a_fix_up_s_tree_knows_what_the_lane_s_lint_refused_by_the_batch_it_stands_at() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.refusal_remembered.
    let (_dir, root) = world("497-t37-fixup", &of("bundle", 0..106));
    hold(&root, "T37", "t1");
    put(&root, &of("bundle", 0..91));
    let (code, said) = held(&root);
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("fn bundle: 91 lines"), "{said}");
    // asked again, it is kept once
    assert_eq!(held(&root).0, 1);
    let kept = std::fs::read_to_string(root.join(".git/rust-checks/fn-refused.json")).unwrap();
    assert_eq!(kept.matches("\"bundle\"").count(), 1, "{kept}");
    put(
        &root,
        &format!("{}{}", of("bundle", 0..60), of("rest", 60..106)),
    );
    assert_eq!(held(&root).0, 0);
}

// The files as they stood at the base are read by one git however many the change touches, each text its own file's: one git a file
// would be thousands of starts where a tree has merged. A file the base lacks comes first, since its answer has no text to step over.
#[test]
fn the_files_at_the_base_are_read_from_one_git() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.refusal_remembered.
    let (_dir, root) = world("s1606-one-git", &of("bundle", 0..106));
    hold(&root, "S1606", "t1");
    std::fs::write(root.join("rust/c/src/early.rs"), of("early", 0..3)).unwrap();
    commit(&root, "a file the base lacks");
    put(&root, &of("bundle", 0..91));
    let reads = fakes::reads();
    let (code, said) = held(&root);
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("fn bundle: 91 lines"), "{said}");
    let reads = reads.borrow();
    assert_eq!(reads.len(), 1, "{reads:?}");
    let asked: Vec<&str> = reads[0]
        .lines()
        .filter_map(|l| l.split_once(':'))
        .map(|(_, path)| path)
        .collect();
    assert_eq!(asked, ["rust/c/src/early.rs", LIB]);
}

// `make lint-fix` is the lane's head start too, in a tree no builder holds: there the ask judges nothing.
#[test]
fn the_held_ask_is_silent_in_a_tree_no_builder_holds() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.asked_of_the_mender.
    let (_dir, root) = world("497-t37-unheld", &of("bundle", 0..106));
    put(&root, &of("bundle", 0..105));
    assert_eq!(held(&root), (0, String::new()));
}

// A refusal the tree cannot write down is red all the same, and says the next check will not know of it.
#[test]
fn a_refusal_that_cannot_be_kept_says_so() {
    // Asserts FUNCTION_SPLIT_BY_STEPS.refusal_remembered.
    let (_dir, root) = world("497-t37-unkept", "fn small() {}\n");
    std::fs::write(root.join(".git/rust-checks"), "a file, no directory").unwrap();
    put(&root, &of("bundle", 0..106));
    let (code, said) = asked(&root);
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains("the refusal could not be kept for this tree's next check"),
        "{said}"
    );
}
