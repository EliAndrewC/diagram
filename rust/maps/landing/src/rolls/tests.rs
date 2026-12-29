// The money backfill rolled over as a filing asks for it.

use karo_gate_core::ci::fixtures::{git, put};
use karo_project::Names;

use super::{FEATURE, FILE};
use crate::fixture::built;
use crate::tests::ask;

const BACKFILL: &str = "specs/open/features/413-money-tooltip-on-the-record/backfill.md";

// Would catch a backfill left past the bar, a part no filing is told of, or an amount staged beside a roll-over taken for a part of it.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_backfill_past_the_bar_is_rolled_and_its_roll_over_told_from_an_edit() {
    let line = |n: usize| {
        let why = "a reason it is passed over ".repeat(22);
        format!("- {n:04}-a-question | {n} ryo | {why}\n")
    };
    let whole: String = (1..=40).map(line).collect();
    let (root, _) = built("landing-rolls", &[&[(BACKFILL, &whole)]], 0);
    let said = |verb: &str, paths: &str| {
        let r = ask(&root, &["landing", verb], paths.as_bytes());
        assert_eq!(r.code, 0, "{}", r.stderr);
        r.stdout
    };
    let other = "specs/open/features/451-x/backfill.md";
    assert_eq!(said("roll-over", other), "");
    let parts = said("roll-over", &format!("{other}\n{BACKFILL}\n"));
    let first = "specs/open/features/413-money-tooltip-on-the-record/backfill/01-0001-to-";
    assert!(parts.starts_with(first), "{parts}");
    assert_eq!(said("roll-over", BACKFILL), "", "within the bar");
    let part = parts.lines().next().unwrap();
    let staged = format!("{BACKFILL}\n{part}");
    let asked = format!("{other}\n{staged}\n");
    assert_eq!(said("roll-over-alone", &asked), staged);
    assert_eq!(said("roll-over-alone", other), "");
    let now = std::fs::read_to_string(root.join(BACKFILL)).unwrap();
    put(&root, BACKFILL, &format!("{now}{}", line(41)));
    git(&root, &["add", "--", BACKFILL]);
    assert_eq!(said("roll-over-alone", &asked), "");
}

// Would catch the name the filing knows the file by and the program's own drifting apart: it would then be filed whole.
#[test]
fn the_projects_list_names_the_file_the_program_rolls() {
    let names = Names::read(include_str!("../../../../../.settings/project/names.toml")).unwrap();
    assert_eq!(names.list("rolling-files"), [format!("{FEATURE}/{FILE}")]);
}
