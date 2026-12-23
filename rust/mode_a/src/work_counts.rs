// The counted work of a run: basic operations by kind and by function, keyed `<kind>@<function>`. An algorithm is judged on whether it
// makes a sensible number of computations, so its work is counted in units that do not depend on the language or the machine: a candidate
// tried, an index query.
//
// Each thread counts its own work, so the crate's tests, which run in parallel, never read one another's counts.
//
// COMPILED OUT BY DEFAULT: [`count`] counts only in a build with the crate's `counters` feature, as in `rust/phases`. In every other
// build the call does nothing and the counts are empty. `l7r-mode-a caption-counts`, a command of the counting build alone, reads the
// caption placer's counts per caption ([`scope`], [`by_scope`]).
//
// Research: plumbing - NONE: it counts, and decides nothing about the place

use std::cell::RefCell;
use std::collections::BTreeMap;

// The kinds a key may open with. Of the first twenty, only `index_query` and `seat` are counted by the crate's code.
pub const KINDS: [&str; 40] = [
    "pt_test",
    "seg_test",
    "dist",
    "index_query",
    "index_examined",
    "candidate",
    "placed",
    "dropped",
    "moved",
    "call",
    "stage",
    "built",
    "skip",
    "seat",
    "held",
    "build",
    "leader",
    "repair",
    "cell",
    "exact",
    // the caption placer's, as its derivation names them (`specs/449-rust-codebase/derivations/T198-placer.md`, "The counted kinds"),
    // beside `seat` and `index_query` above: what `make budget-sheets` is given
    "index_cell",
    "index_entry",
    "exact_test",
    "shape_distance",
    "sweep_interval",
    "sweep_compare",
    "leader_crossing",
    "wrap_cut",
    "index_insert",
    "shape_box",
    "name_lookup",
    "write",
    // the compound generator's, as its derivation names them (`specs/449-rust-codebase/derivations/T208-compound.md`, "The budget by
    // counted kind"), beside `seat`, `index_query`, `index_cell`, `index_entry`, `exact_test`, `index_insert` and `write` above
    "span_query",
    "span_interval",
    "span_compare",
    "rule_check",
    "sweep_op",
    "graph_edge",
    "roll",
    "decl_write",
];

thread_local! {
    static OPS: RefCell<BTreeMap<String, u64>> = const { RefCell::new(BTreeMap::new()) };
}

// Each scope's counts, in the order the scopes were opened, and the one counting now.
#[cfg(feature = "counters")]
type Scopes = (Vec<(String, BTreeMap<String, u64>)>, Option<usize>);

#[cfg(feature = "counters")]
thread_local! {
    static SCOPES: RefCell<Scopes> = const { RefCell::new((Vec::new(), None)) };
}

// `n` more of `key`, in the run's counts and the open scope's ([`scope`]); nothing in a build without the `counters` feature.
pub fn count(key: &str, n: u64) {
    #[cfg(feature = "counters")]
    {
        // the key is copied only the first time it is counted, since a run counts one key many times
        fn add(ops: &mut BTreeMap<String, u64>, key: &str, n: u64) {
            match ops.get_mut(key) {
                Some(v) => *v += n,
                None => drop(ops.insert(key.to_owned(), n)),
            }
        }
        OPS.with(|ops| add(&mut ops.borrow_mut(), key, n));
        SCOPES.with(|s| {
            let mut s = s.borrow_mut();
            if let Some(at) = s.1 {
                add(&mut s.0[at].1, key, n);
            }
        });
    }
    #[cfg(not(feature = "counters"))]
    let _ = (key, n);
}

// Count into the scope `name` from here on, as well as into the run's: a caption's search, keyed by what the caller names it. A name
// opened again counts on where it left off.
#[cfg(feature = "counters")]
pub fn scope(name: &str) {
    SCOPES.with(|s| {
        let mut s = s.borrow_mut();
        let at = s.0.iter().position(|(n, _)| n == name).unwrap_or_else(|| {
            s.0.push((name.to_owned(), BTreeMap::new()));
            s.0.len() - 1
        });
        s.1 = Some(at);
    });
}

// Every scope's counts on this thread so far, in the order the scopes were opened.
#[cfg(feature = "counters")]
#[must_use]
pub fn by_scope() -> Vec<(String, BTreeMap<String, u64>)> {
    SCOPES.with(|s| s.borrow().0.clone())
}

// Every counted operation of this thread so far, keyed `<kind>@<function>`.
#[must_use]
pub fn ops() -> BTreeMap<String, u64> {
    OPS.with(|ops| ops.borrow().clone())
}

// Clear the counts at the start of a run - the scopes too, none left open.
pub fn reset() {
    OPS.with(|ops| ops.borrow_mut().clear());
    #[cfg(feature = "counters")]
    SCOPES.with(|s| *s.borrow_mut() = (Vec::new(), None));
}

// `counts` summed over functions, by kind.
#[must_use]
pub fn by_kind(counts: &BTreeMap<String, u64>) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    for (key, n) in counts {
        let kind = key.split('@').next().unwrap_or_default();
        *out.entry(kind.to_owned()).or_insert(0) += n;
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{by_kind, count, ops, reset, KINDS};

    #[test]
    fn counts_sum_by_kind() {
        let counts = BTreeMap::from([
            ("candidate@a".to_owned(), 2),
            ("candidate@b".to_owned(), 1),
            ("dist@a".to_owned(), 4),
        ]);
        let got = by_kind(&counts);
        assert_eq!((got["candidate"], got["dist"]), (3, 4));
        assert!(KINDS.contains(&"candidate"));
    }

    // Counted only in the counting build: a drawing build's counts stay empty.
    #[test]
    fn a_thread_counts_its_own_work_in_the_counting_build_alone() {
        reset();
        count("candidate@a", 2);
        count("dist@a", 4);
        let got = ops();
        #[cfg(feature = "counters")]
        assert_eq!((got["candidate@a"], got["dist@a"]), (2, 4));
        #[cfg(not(feature = "counters"))]
        assert!(got.is_empty());
        std::thread::spawn(|| assert!(ops().is_empty()))
            .join()
            .unwrap();
        reset();
        assert!(ops().is_empty());
    }

    // A scope counts what is counted while it is open, the run's counts all of it; a scope opened again counts on.
    #[cfg(feature = "counters")]
    #[test]
    fn a_scope_counts_what_is_counted_while_it_is_open() {
        use super::{by_scope, scope};
        reset();
        count("seat@a", 1);
        scope("first");
        count("seat@a", 2);
        scope("second");
        count("seat@a", 3);
        scope("first");
        count("dist@b", 5);
        let got = by_scope();
        assert_eq!(got.len(), 2);
        assert_eq!(
            (got[0].0.as_str(), got[0].1["seat@a"], got[0].1["dist@b"]),
            ("first", 2, 5)
        );
        assert_eq!((got[1].0.as_str(), got[1].1["seat@a"]), ("second", 3));
        assert_eq!(ops()["seat@a"], 6);
        reset();
        assert!(by_scope().is_empty());
    }
}
