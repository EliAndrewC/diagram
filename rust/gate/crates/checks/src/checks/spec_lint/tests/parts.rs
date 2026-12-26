// Checks 1, 3 and 4 over a spec split into parts, the files of its `spec/` folder.

use super::*;

// A task may cite a requirement that stands in a part of the spec (`spec/`, 503's); one that no part defines is still named.
// Asserts SPEC_LINTED_BEFORE_REVIEW.task_ids_defined.
#[test]
fn check_4_reads_the_spec_s_parts() {
    let (_dir, dir) = feature("# Spec\n", Some("- [ ] T01 by FR-002 and FR-013\n"), None);
    put(
        &dir,
        "spec/02-order.md",
        "# Part 2\n\n**FR-002 - Kept.** x\n",
    );
    let got = lint(&dir, &dir);
    let cites: Vec<&String> = got.iter().filter(|b| b.contains(": cites ")).collect();
    assert!(cites.len() == 1 && cites[0].contains("cites FR-013"));
}

// The split spec of check 3: criteria in `spec.md` over requirements in a part straight under its title (503's form), and a part of its own
// success criteria. Catches a requirement in a part no criterion names, a criterion of a part that names none, and a split spec refused
// for the short line `spec.md` keeps of an id whose whole text is in the part (529's form).
// Asserts SPEC_LINTED_BEFORE_REVIEW.requirements_matched.
#[test]
fn check_3_reads_the_spec_s_parts_as_one_spec() {
    let head = "# S\n\n## Requirements\n\n- **FR-003**: short.\n\n## Success criteria\n\n- **SC-001**: a (FR-001 to FR-002)\n- **SC-002**: see the part\n";
    let (_dir, dir) = feature(head, Some(TASK), None);
    put(&dir, "spec/01-a.md", "# Part\n\n**FR-001 - A.** x\n\n**FR-002 - B.** y\n\n**FR-003 - C.** whole\n\n**FR-004 - D.** z\n");
    put(&dir, "spec/02-b.md", "# Success criteria\n\n- **SC-002** (FR-003): whole\n- **SC-003**: none\n\n## Review history\n\n- **SC-009**: told\n");
    let said: Vec<String> = lint(&dir, &dir)
        .into_iter()
        .filter(|b| b.contains(" names no FR") || b.contains("no success criterion"))
        .collect();
    assert_eq!(said.len(), 2);
    assert!(said[0].contains("spec/02-b.md:4: SC-003 names no FR"));
    assert!(said[1].contains("spec/01-a.md:9: FR-004 is named by no"));
}

// Catches a figure with no pointer passed in a part, and one refused in a part's stretch that states no requirement.
// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_pointed.
#[test]
fn check_1_reads_the_spec_s_parts() {
    let (_dir, dir) = feature("# S\n", Some(TASK), None);
    put(
        &dir,
        "spec/01-a.md",
        "# Part\n\n**FR-001 - A.** x\n\nIt ran for 91 min.\n\n## Why\n\nIt ran for 92 min.\n",
    );
    let said: Vec<String> = lint(&dir, &dir)
        .into_iter()
        .filter(|b| b.contains("no pointer"))
        .collect();
    assert!(said.len() == 1 && said[0].contains("spec/01-a.md:5: "));
}
