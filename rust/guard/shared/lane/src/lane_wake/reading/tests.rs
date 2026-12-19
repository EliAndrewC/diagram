// A Stop's one reading: what its callers hand it is made at the first ask and lent after.

use std::cell::Cell;

use l7r_base::tempdir::TempDir;

use super::*;

fn repair(id: &str) -> Repair {
    Repair {
        id: id.to_owned(),
        ..Repair::default()
    }
}

fn keys(of: &[&str]) -> BTreeSet<String> {
    of.iter().map(|k| (*k).to_owned()).collect()
}

#[test]
fn the_batches_formed_once_are_the_cell_s() {
    let t = TempDir::new("lane-reading-batches");
    let r = Reading::new(t.path().to_path_buf());
    let cell = r.batches_cell();
    assert!(cell.get().is_none());
    assert!(r.batches().is_empty());
    assert!(cell.get().is_some());
}

#[test]
fn the_runner_s_and_the_open_repairs_are_made_at_the_first_ask_alone() {
    let r = Reading::new(PathBuf::new());
    let asked = Cell::new(0);
    let owned = || {
        asked.set(asked.get() + 1);
        vec![("r1".to_owned(), "fixup")]
    };
    assert_eq!(r.runner_owned(owned), [("r1".to_owned(), "fixup")]);
    assert_eq!(r.runner_owned(owned).len(), 1);
    let open = || {
        asked.set(asked.get() + 1);
        vec![repair("r2")]
    };
    assert_eq!(r.open_repairs(open), [repair("r2")]);
    assert_eq!(r.open_repairs(open).len(), 1);
    assert_eq!(asked.get(), 2);
}

// 477 T323: lent while a later ask's features are among the first's, made again and unkept for another's.
#[test]
fn the_runners_repairs_are_lent_to_an_ask_within_the_first_and_made_again_for_another() {
    let r = Reading::new(PathBuf::new());
    let open = |of: &BTreeSet<String>| of.iter().map(|k| repair(k)).collect::<Vec<_>>();
    let first = r.runners(&keys(&["461", "477"]), &open).into_owned();
    assert_eq!(first, [repair("461"), repair("477")]);
    let within = r.runners(&keys(&["477"]), &open);
    assert!(matches!(&within, Cow::Borrowed(_)));
    assert_eq!(within.len(), 2);
    let other = r.runners(&keys(&["490"]), &open);
    assert!(matches!(&other, Cow::Owned(_)));
    assert_eq!(*other, [repair("490")]);
}

#[test]
fn the_repairs_ledger_is_read_once() {
    let t = TempDir::new("lane-reading-repairs");
    let file = lane_dir(t.path()).join(crate::repair_type::FILE);
    std::fs::create_dir_all(lane_dir(t.path())).unwrap();
    std::fs::write(&file, "{\"repair\":\"r1\"}\n").unwrap();
    let r = Reading::new(t.path().to_path_buf());
    assert_eq!(r.repairs()[0]["repair"], "r1");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(r.repairs().len(), 1);
}
