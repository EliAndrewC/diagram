// 477 T133: the take's refusal for the clone's own commits stands while `staging` and `origin/main` are the tips it was recorded
// against; a moved tip, a cleared record, no record or a damaged one holds nothing.

use super::{clear, path, record, standing, tip, tips, Refused, MAIN, STAGING};
use l7r_base::tempdir::TempDir;

const S: &str = "1111111111111111111111111111111111111111";
const M: &str = "2222222222222222222222222222222222222222";
const SAID: &str = "builder-tree: refused - no tree handed out: the clone's HEAD holds 1 commit(s) refs/heads/staging lacks, and at hand-in-base staged the coordinator's commits reach a builder only through staging and develop - file them: make file-staged MSG=\"<subject>\" in /c, then make builder-tree again\n";

fn put(at: &std::path::Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_refusal_stands_over_its_tips_and_holds_nothing_once_staging_moves_or_it_is_cleared() {
    let dir = TempDir::new("clone-refused-standing");
    let common = dir.path();
    assert_eq!(tips(common), (String::new(), String::new()));
    put(&common.join(STAGING), &format!("{S}\n"));
    put(&common.join(MAIN), &format!("{M}\n"));
    assert_eq!(standing(common), None);
    record(common, SAID).unwrap();
    let r = standing(common).unwrap();
    assert_eq!(
        r,
        Refused {
            staging: S.to_owned(),
            main: M.to_owned(),
            said: SAID.to_owned(),
        }
    );
    assert_eq!(r.line(), "pool-idle: a tree is free, but every handout is refused until staging or origin/main moves - builder-tree said: refused - no tree handed out: the clone's HEAD holds 1 commit(s) refs/heads/staging lacks, and at hand-in-base staged the coordinator's commits reach a builder only through staging and develop - file them: make file-staged MSG=\"<subject>\" in /c, then make builder-tree again - the Stop is not held meanwhile (477 T133)");
    assert_eq!(r.take(), "make builder-tree refuses every take until staging or origin/main moves: refused - no tree handed out: the clone's HEAD holds 1 commit(s) refs/heads/staging lacks, and at hand-in-base staged the coordinator's commits reach a builder only through staging and develop - file them: make file-staged MSG=\"<subject>\" in /c, then make builder-tree again (477 T133)");
    // filed: staging moved, the record holds nothing
    put(
        &common.join(STAGING),
        "4444444444444444444444444444444444444444\n",
    );
    assert_eq!(standing(common), None);
    // a take that passes clears it; clearing none is no error
    put(&common.join(STAGING), &format!("{S}\n"));
    assert!(standing(common).is_some());
    clear(common).unwrap();
    assert!(!path(common).exists());
    clear(common).unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_damaged_record_holds_nothing_and_a_missing_ref_is_an_empty_tip() {
    let dir = TempDir::new("clone-refused-damaged");
    let common = dir.path();
    put(&common.join(MAIN), &format!("{M}\n"));
    for bad in ["{", "{\"staging\": 1}", "{\"staging\": \"\"}"] {
        put(&path(common), bad);
        assert_eq!(standing(common), None);
    }
    // no staging branch (hand-in-base origin): its tip is empty, and a record without said reads an empty said
    put(
        &path(common),
        &format!("{{\"staging\": \"\", \"main\": \"{M}\"}}"),
    );
    assert_eq!(standing(common).unwrap().said, "");
    // a record that cannot be removed is an error: a directory in its place
    std::fs::remove_file(path(common)).unwrap();
    std::fs::create_dir_all(path(common).join("x")).unwrap();
    assert!(clear(common).is_err());
}

// A tip is read loose, else from `packed-refs`; none where neither holds it.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_tip_is_read_loose_else_packed_and_none_where_neither_holds_it() {
    let dir = TempDir::new("clone-refused-tips");
    let common = dir.path();
    assert_eq!(tip(common, STAGING), None);
    put(
        &common.join("packed-refs"),
        &format!("# pack-refs with: peeled\n{M} {MAIN}\n{S} {STAGING}\n"),
    );
    assert_eq!(tips(common), (S.to_owned(), M.to_owned()));
    put(&common.join(STAGING), &format!("{M}\n"));
    assert_eq!(tip(common, STAGING).as_deref(), Some(M));
}
