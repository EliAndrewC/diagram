// The registry's counts and order. That every kind has its modal file on the real tree is `scan::files`' to ask.

use super::{by_file, HAMLET, HAMLET_REGISTRY, SHEET, SHEET_REGISTRY};

#[test]
fn the_table_counts_its_kinds_in_its_order() {
    assert_eq!(HAMLET.iter().map(|f| f.kinds.len()).sum::<usize>(), 61);
    assert_eq!(SHEET.iter().map(|f| f.kinds.len()).sum::<usize>(), 101);
    assert_eq!(HAMLET_REGISTRY.kinds()[0].1.key, "farmhouse");
    assert_eq!(by_file(&HAMLET_REGISTRY)[0].0, "dikepond");
    assert_eq!(SHEET_REGISTRY.dir, "sheet");
}
