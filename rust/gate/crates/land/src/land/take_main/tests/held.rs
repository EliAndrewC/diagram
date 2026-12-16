// TWO SIDES THAT ADDED THE SAME LINES (477 T599 (b)): lane-529's fix-up r557, carried onto `staging`, and lane-530's r558, landed on
// main, each allowed the same two lints in `rust/Cargo.toml` and three crates' tables, so taking main into `staging` stopped on
// every one (integrate repair r560, 2026-12-16). Where one side's added lines hold the other's whole, in order, the merge takes the
// fuller side - the union - and files no repair; where neither holds the other's, it stops as before, on a reason the rule governs.

use super::{cli, take_main, write, World, NOW};
use crate::land::take_main::Took;

const TOML: &str = "rust/Cargo.toml";
const BASE: &str = "[workspace.lints.clippy]\npedantic = \"warn\"\n";

// The lints block with `added` after its first entry.
fn toml(added: &str) -> String {
    format!("{BASE}{added}")
}

#[test]
fn a_file_with_no_rule_whose_sides_added_lines_one_holding_the_others_takes_the_fuller() {
    // RED FIRST: a Cargo.toml has no carry rule, so this stopped as "a file the carry has no rule for" and filed a repair
    let w = World::new("take-main-held", &[(TOML, BASE)]);
    let staged = "missing_errors_doc = \"allow\"\nmissing_panics_doc = \"allow\"\n";
    let landed = format!("# the doc-header lints off\n{staged}");
    w.on_staging(&[(TOML, &toml(staged))]);
    let main = w.on_main(&[(TOML, &toml(&landed))]);
    let said = cli(&w.tree, NOW);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let to = w.staging();
    assert_eq!(
        said.stdout,
        format!(
            "take-main: origin/main {} merged into staging as {} - verified; resolved {TOML} (one side's added lines holding the other's)\n",
            &main[..10],
            &to[..10]
        )
    );
    assert_eq!(w.text(TOML), toml(&landed));
    assert_eq!(write::repairs(&w.common()).len(), 0);
}

#[test]
fn a_source_file_whose_sides_added_the_same_test_and_staging_more_takes_stagings() {
    // RED FIRST: a source file's hunk both sides only added to stopped as "both sides added lines at one place of a source file"
    let base = "fn a() {}\n";
    let w = World::new("take-main-held-rs", &[("rust/lib.rs", base)]);
    let test = "\n#[test]\nfn reads() {}\n";
    let more = format!("{test}\n#[test]\nfn writes() {{}}\n");
    w.on_staging(&[("rust/lib.rs", &format!("{base}{more}"))]);
    let main = w.on_main(&[("rust/lib.rs", &format!("{base}{test}"))]);
    let took = take_main(&w.tree, NOW).unwrap();
    let resolved = vec!["rust/lib.rs (one side's added lines holding the other's)".to_owned()];
    assert_eq!(
        took,
        Took::Merged {
            main,
            to: w.staging(),
            resolved
        }
    );
    assert_eq!(w.text("rust/lib.rs"), format!("{base}{more}"));
}

#[test]
fn sides_that_added_different_lines_stop_on_the_rules_reason_and_file_a_repair() {
    // the worked case's own comments: the same two lints under two different comments - no side holds the other's
    let w = World::new("take-main-not-held", &[(TOML, BASE)]);
    let lints = "missing_errors_doc = \"allow\"\n";
    w.on_staging(&[(TOML, &toml(&format!("# staging's words\n{lints}")))]);
    let main = w.on_main(&[(TOML, &toml(&format!("# main's words\n{lints}")))]);
    let files = vec![format!("{TOML} ({})", crate::land::carry::NOT_HELD)];
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files,
            repair: "r1".to_owned()
        })
    );
}

#[test]
fn a_side_that_is_no_text_stays_the_stop_no_content_can_flip() {
    let w = World::new("take-main-held-binary", &[("art/a.bin", "a\0\n")]);
    w.on_staging(&[("art/a.bin", "a\0\nb\n")]);
    let main = w.on_main(&[("art/a.bin", "a\0\nc\n")]);
    let files = vec![format!("art/a.bin ({})", crate::land::carry::NO_RULE)];
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files,
            repair: "r1".to_owned()
        })
    );
}
