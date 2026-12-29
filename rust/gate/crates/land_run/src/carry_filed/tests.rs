// The rows a carry or a known drift wrote, filed onto `staging` from a scratch tree and the landing's tree put back - each stop
// said, nothing committed onto the landing's HEAD.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::tests::{fx, has, Fx};
use super::STAGING;

const CARRIED: &str = "specs/open/features/449-x/claims-carried.jsonl";
const TASKS: &str = "specs/open/features/449-x/tasks.md";

// A fixture with `staging` at its HEAD.
fn staged(tag: &str) -> Fx {
    let fx = fx(tag);
    git(&fx.root, &["update-ref", STAGING, "HEAD"]);
    fx
}

fn paths() -> Vec<String> {
    vec![CARRIED.to_owned(), TASKS.to_owned()]
}

#[test]
fn nothing_written_files_nothing() {
    let fx = staged("carry-filed-none");
    let was = git(&fx.root, &["rev-parse", STAGING]);
    assert_eq!(fx.land.file_records(&paths(), "m"), Ok(()));
    assert_eq!(git(&fx.root, &["rev-parse", STAGING]), was);
    assert_eq!(fx.said(), (String::new(), String::new()));
}

#[test]
fn a_row_that_is_no_json_is_an_error() {
    let fx = staged("carry-filed-bad");
    put(&fx.root, CARRIED, "not json\n");
    let err = fx.land.file_records(&paths(), "m").unwrap_err();
    assert!(err.starts_with("land: specs/open/features/449-x/claims-carried.jsonl: "));
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.landing_tree_put_back.
#[test]
fn a_row_carrying_no_key_files_nothing_and_its_file_is_put_back() {
    let fx = staged("carry-filed-empty");
    let was = git(&fx.root, &["rev-parse", STAGING]);
    put(&fx.root, CARRIED, "{\"task\": \"T9\", \"keys\": []}\n");
    put(&fx.root, TASKS, "changed\n");
    assert_eq!(fx.land.file_records(&paths(), "m"), Ok(()));
    assert_eq!(git(&fx.root, &["rev-parse", STAGING]), was);
    assert!(!fx.root.join(CARRIED).exists());
    assert_eq!(git(&fx.root, &["status", "--porcelain", "--", "specs"]), "");
    assert!(fx.said().0.contains(
        "land: m - its rows in specs/open/features/449-x/claims-carried.jsonl filed onto staging"
    ));
}

// Asserts LANDING_WRITES_NO_TRACKED_FILE.landing_tree_put_back.
#[test]
fn a_feature_staging_lacks_is_a_stop() {
    let fx = staged("carry-filed-no-feature");
    let rel = "specs/open/features/499-gone/claims-carried.jsonl";
    put(&fx.root, rel, "{\"task\": \"T1\", \"keys\": [\"k\"]}\n");
    assert_eq!(fx.land.file_records(&[rel.to_owned()], "m"), Ok(()));
    assert!(!fx.root.join(rel).exists());
    let err = fx.said().1;
    has(&err, "could not be filed onto staging (staging holds no specs/open/features/499-gone/tasks.md) - put back, not main");
}

// Catches a drift's row refused because its feature, which staging holds, has no tasks.md yet.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging.
#[test]
fn a_drift_of_a_feature_with_no_tasks_is_filed() {
    let fx = fx("carry-filed-no-tasks");
    put(
        &fx.root,
        "specs/open/features/498-new/spec.md",
        "# new\n\n**Status**: Filed\n\n**Affects**: tooling\n",
    );
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "a filed feature"]);
    git(&fx.root, &["update-ref", STAGING, "HEAD"]);
    let row = "{\"kind\": \"known-drift\", \"claim\": \"k\", \"task\": \"T1\"}\n";
    let rel = "specs/open/features/498-new/rulings/T1.jsonl";
    put(&fx.root, rel, row);
    assert_eq!(fx.land.file_records(&[rel.to_owned()], "m"), Ok(()));
    assert_eq!(fx.said().1, "");
    let at = format!("{STAGING}:{rel}");
    assert_eq!(git(&fx.root, &["show", &at]).trim_end(), row.trim_end());
    let gone = "specs/open/features/499-gone/rulings/T1.jsonl";
    put(&fx.root, gone, row);
    assert_eq!(fx.land.file_records(&[gone.to_owned()], "m"), Ok(()));
    has(
        &fx.said().1,
        "(staging holds no specs/open/features/499-gone)",
    );
}

#[test]
fn a_writer_s_refusal_is_a_stop() {
    let fx = fx("carry-filed-writer");
    let rel = "specs/open/features/449-x/rulings/T9.jsonl";
    // T9 has no file of its own, and staging holds a directory where the row's writer appends: its write fails
    put(&fx.root, &format!("{rel}/in-the-way"), "x\n");
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "in the way"]);
    git(&fx.root, &["update-ref", STAGING, "HEAD"]);
    git(&fx.root, &["reset", "-q", "--hard", "HEAD^"]);
    put(
        &fx.root,
        rel,
        "{\"kind\": \"known-drift\", \"claim\": \"k\", \"task\": \"T9\"}\n",
    );
    assert_eq!(fx.land.file_records(&[rel.to_owned()], "m"), Ok(()));
    let err = fx.said().1;
    has(
        &err,
        "could not be filed onto staging (specs/open/features/449-x/rulings/T9.jsonl: ",
    );
}

// Would catch a carried finding lost: its row put back in the landing's tree, no program having filed it.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging.
#[test]
fn a_carry_is_filed_and_one_no_program_filed_is_a_stop() {
    let fx = fx("carry-filed-carried");
    let spec = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";
    put(&fx.root, "specs/open/features/449-x/spec.md", spec);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "a spec"]);
    git(&fx.root, &["update-ref", STAGING, "HEAD"]);
    let rows = |key: &str| {
        put(
            &fx.root,
            CARRIED,
            &format!("{{\"task\": \"T9\", \"keys\": [\"{key}\"]}}\n"),
        );
        assert_eq!(fx.land.file_records(&paths(), "m"), Ok(()));
        fx.said().1
    };
    has(
        &rows("silent"),
        ": no program of the project's filed the carried findings)",
    );
    let warned = fx.said().1;
    assert_eq!(rows("k"), warned);
    let row = git(&fx.root, &["show", &format!("{STAGING}:{CARRIED}")]);
    assert!(row.contains("[\"k\"]"), "{row}");
}

#[test]
fn no_scratch_tree_is_a_stop() {
    let fx = staged("carry-filed-no-scratch");
    // a file where the scratch tree would go
    put(&fx.root, ".git/karo-carry-filed", "in the way\n");
    put(&fx.root, CARRIED, "{\"task\": \"T9\", \"keys\": [\"k\"]}\n");
    assert_eq!(fx.land.file_records(&paths(), "m"), Ok(()));
    let err = fx.said().1;
    has(&err, "could not be filed onto staging (no scratch tree: ");
}

#[test]
fn a_failed_commit_is_a_stop() {
    let fx = staged("carry-filed-commit");
    fx.refuses("commit");
    put(&fx.root, CARRIED, "{\"task\": \"T9\", \"keys\": [\"k\"]}\n");
    assert_eq!(fx.land.file_records(&paths(), "m"), Ok(()));
    let err = fx.said().1;
    has(&err, "could not be filed onto staging (its commit failed: ");
}

#[test]
fn a_blank_line_or_a_row_head_holds_is_no_row_to_file() {
    let fx = staged("carry-filed-head-rows");
    let row = "{\"task\": \"T9\", \"keys\": [\"k\"]}\n";
    put(&fx.root, CARRIED, row);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "a carry at HEAD"]);
    let was = git(&fx.root, &["rev-parse", STAGING]);
    put(&fx.root, CARRIED, &format!("{row}\n  \n"));
    assert_eq!(fx.land.file_records(&paths(), "m"), Ok(()));
    assert_eq!(git(&fx.root, &["rev-parse", STAGING]), was);
    assert_eq!(std::fs::read_to_string(fx.root.join(CARRIED)).unwrap(), row);
    assert_eq!(fx.said(), (String::new(), String::new()));
}

#[test]
fn a_written_file_that_cannot_be_removed_is_an_error() {
    use std::os::unix::fs::PermissionsExt;
    let fx = staged("carry-filed-no-remove");
    put(&fx.root, CARRIED, "{\"task\": \"T9\", \"keys\": [\"k\"]}\n");
    let dir = fx.root.join("specs/open/features/449-x");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let got = fx.land.file_records(&paths(), "m");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let err = got.unwrap_err();
    has(
        &err,
        "land: specs/open/features/449-x/claims-carried.jsonl: ",
    );
}

// Catches a row beside the standalone tasks' home refused as "staging holds no tasks.md", which that home never has.
// Asserts LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging.
#[test]
fn a_row_of_the_standalone_tasks_is_filed() {
    let fx = staged("carry-filed-standalone");
    let rel = "specs/open/standalone-tasks/gm-review.jsonl";
    put(
        &fx.root,
        rel,
        "{\"kind\": \"known-drift\", \"claim\": \"k\", \"task\": \"T1\"}\n",
    );
    assert_eq!(fx.land.file_records(&[rel.to_owned()], "m"), Ok(()));
    let (_, err) = fx.said();
    assert_eq!(err, "");
}
