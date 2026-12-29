use super::*;

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

// Catches a part left out, the parts out of order, or a file that is no part read as one.
#[test]
fn the_spec_is_read_with_every_part_in_order() {
    let d = karo_os::tempdir::TempDir::new("spec-parts");
    std::fs::write(d.join(SPEC), "head\n").unwrap();
    assert_eq!(files(&d), [d.join(SPEC)]);
    assert_eq!(full_with(&d, &read), "head\n");
    std::fs::create_dir(d.join(DIR)).unwrap();
    for (name, text) in [("02-b.md", "two\n"), ("01-a.md", "one\n"), ("map.tsv", "x")] {
        std::fs::write(d.join(DIR).join(name), text).unwrap();
    }
    assert_eq!(full_with(&d, &read), "head\n\none\n\ntwo\n");
}

// Catches a path of another file taken for the spec's: a plan's part, a file deeper down, a table.
#[test]
fn a_path_is_the_spec_s_or_not() {
    assert!(["spec.md", "spec/01-a.md"].iter().all(|p| is_file(p)));
    let others = [
        "plan.md",
        "spec",
        "spec/map.tsv",
        "spec/old/01-a.md",
        "specs/a.md",
        "plan/spec.md",
    ];
    assert!(!others.iter().any(|p| is_file(p)));
}
