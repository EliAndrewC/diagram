// Two sides that added the same lines, as when a fix-up carried onto `staging` and another landed on main allow the same lints in
// `rust/Cargo.toml`. Where one side's added lines hold the other's whole, in order, the merge takes the fuller side and files no
// repair. Where neither holds the other's, it stops, with the rule's reason.

use super::{cli, take_main, write, World, NOW};
use crate::take_main::Took;

const TOML: &str = "rust/Cargo.toml";
const BASE: &str = "[workspace.lints.clippy]\npedantic = \"warn\"\n";

// The lints block with `added` after its first entry.
fn toml(added: &str) -> String {
    format!("{BASE}{added}")
}

#[test]
fn a_file_with_no_rule_whose_sides_added_lines_one_holding_the_others_takes_the_fuller() {
    // a Cargo.toml has no carry rule of its own, so without this one it would stop and file a repair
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
    // without the rule, a hunk of a source file that both sides only added to stops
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
    // the same two lints under two different comments: neither side holds the other's
    let w = World::new("take-main-not-held", &[(TOML, BASE)]);
    let lints = "missing_errors_doc = \"allow\"\n";
    w.on_staging(&[(TOML, &toml(&format!("# staging's words\n{lints}")))]);
    let main = w.on_main(&[(TOML, &toml(&format!("# main's words\n{lints}")))]);
    let files = vec![format!("{TOML} ({})", crate::carry::NOT_HELD)];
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
    let files = vec![format!("art/a.bin ({})", crate::carry::NO_RULE)];
    assert_eq!(
        take_main(&w.tree, NOW),
        Ok(Took::Conflict {
            main,
            files,
            repair: "r1".to_owned()
        })
    );
}
