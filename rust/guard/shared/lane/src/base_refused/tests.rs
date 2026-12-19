// 470 T108: the handout's base refusal stands while `develop` and `origin/main` are the pair it was asked of, read from loose refs
// or `packed-refs`; a moved tip, no record or a damaged one holds nothing.

use super::{path, record, standing, tip, tips, Refused, DEVELOP, MAIN};
use l7r_base::tempdir::TempDir;

const D: &str = "1111111111111111111111111111111111111111";
const M: &str = "2222222222222222222222222222222222222222";

fn put(at: &std::path::Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_tip_is_read_loose_else_packed_and_none_where_neither_holds_it() {
    let dir = TempDir::new("base-refused-tips");
    let common = dir.path();
    assert_eq!(tip(common, DEVELOP), None);
    assert_eq!(tips(common), None);
    put(
        &common.join("packed-refs"),
        &format!("# pack-refs with: peeled\n{M} {MAIN}\n{D} {DEVELOP}\n"),
    );
    assert_eq!(tips(common), Some((D.to_owned(), M.to_owned())));
    put(
        &common.join(DEVELOP),
        "3333333333333333333333333333333333333333\n",
    );
    assert_eq!(
        tip(common, DEVELOP).as_deref(),
        Some("3333333333333333333333333333333333333333")
    );
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_refusal_stands_over_its_pair_and_holds_nothing_once_a_tip_moves() {
    let dir = TempDir::new("base-refused-standing");
    let common = dir.path();
    put(&common.join(DEVELOP), &format!("{D}\n"));
    put(&common.join(MAIN), &format!("{M}\n"));
    assert_eq!(standing(common), None);
    record(common, D, M, "merge-main: stops in scripts/both.py\n").unwrap();
    let r = standing(common).unwrap();
    assert_eq!(
        r,
        Refused {
            develop: D.to_owned(),
            main: M.to_owned(),
            said: "merge-main: stops in scripts/both.py\n".to_owned(),
        }
    );
    assert_eq!(r.line(), "pool-idle: a tree is free, but every handout is refused while origin/main 2222222222 does not merge onto develop's tip 1111111111 (merge-main: stops in scripts/both.py) - the pool waits for the correctness tier to move develop or for main to move; the Stop is not held meanwhile (470 T108)");
    // develop moved (the correctness tier): the record holds nothing
    put(
        &common.join(DEVELOP),
        "4444444444444444444444444444444444444444\n",
    );
    assert_eq!(standing(common), None);
    // a damaged record, or one with no pair, holds nothing
    put(&common.join(DEVELOP), &format!("{D}\n"));
    for bad in ["{", "{\"develop\": 1}", "{\"develop\": \"x\"}"] {
        put(&path(common), bad);
        assert_eq!(standing(common), None);
    }
    // no said is an empty said
    put(
        &path(common),
        &format!("{{\"develop\": \"{D}\", \"main\": \"{M}\"}}"),
    );
    assert_eq!(standing(common).unwrap().said, "");
}
