// The counted work of the walk, the index and the cache, by tree and kind, for the `pipeline` stage of the work budget
// (`rust/gate/crates/trials/work-budget.json`).
//
// The counting is compiled out by default: [`Counts::add`] counts only in a build with the crate's `counters` feature, so every other
// build does no work for it and its [`Counts`] holds nothing. The walk's and the index's counts are charged to the tree they were done
// for; the cache's, and the types declaration read once a run, to `pool`, the tree whose maps need them.
//
// `engine_run` is no part of the budget, since an engine's work is counted by its own stage. It is counted here so that a run that drew a
// map says so beside its counts: the run the budget prices draws none.
//
// Research: plumbing - NONE: it counts, and decides nothing about a map

#[cfg(feature = "counters")]
use std::collections::BTreeMap;

// The counted kinds. Some are caused only by a change (a hashing, an entry removed, a row rewritten), and are 0 on the run the budget
// prices, where every map is served from the cache. `tracked_lookup`, a path asked of git's index, is counted nowhere: it stands at 0 to
// show that the walk asks none.
#[cfg(feature = "counters")]
pub const KINDS: &[&str] = &[
    "dir_list",
    "dir_entry",
    "classify",
    "folder_kind",
    "tier_lookup",
    "tracked_lookup",
    "file_read",
    "lock",
    "parse_block",
    "engine_id",
    "index_row",
    "meta_read",
    "id_compare",
    "record",
    "stat",
    "stat_compare",
    "list_read",
    "hash_block",
    "digest_compare",
    "entry_remove",
    "key_fold",
    "row_update",
    "row_write",
    "rename",
    "link",
    "engine_run",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    #[cfg(feature = "counters")]
    by: BTreeMap<(&'static str, &'static str), u64>,
}

impl Counts {
    // `n` operations of `kind` done for `tree`.
    pub fn add(&mut self, tree: &'static str, kind: &'static str, n: usize) {
        #[cfg(feature = "counters")]
        {
            *self.by.entry((tree, kind)).or_default() += n as u64;
        }
        #[cfg(not(feature = "counters"))]
        let _ = (tree, kind, n);
    }

    // Each kind's count for `tree`, every kind of [`KINDS`] named (a kind not done is 0).
    #[cfg(feature = "counters")]
    #[must_use]
    pub fn of(&self, tree: &str) -> Vec<(&'static str, u64)> {
        KINDS
            .iter()
            .map(|k| {
                let n = self
                    .by
                    .iter()
                    .filter(|((t, kind), _)| *t == tree && kind == k)
                    .map(|(_, n)| *n)
                    .sum();
                (*k, n)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
