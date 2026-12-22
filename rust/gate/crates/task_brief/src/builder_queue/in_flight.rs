// The builders in flight as `make builder-next` counts and says them (split from `builder_queue.rs` at 497 T09, the 1,000-line bar).

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool;

use crate::builder_tree;

// `make builder-next`'s count of the builders in flight among `trees` under `common` and its line: the repairs' and fix-ups'
// builders - the lane's runners' own (468 T219) and those briefed by hand (499 T81) - said apart, outside the count, each tree named
// with its repair, and the trees held idle (477 T698: a recorded wait, no live builder) too,
// each named.
#[must_use]
pub fn in_flight(common: &Path, trees: &[builder_pool::Tree], builders: usize) -> (usize, String) {
    let free = trees.iter().filter(|t| t.free() && !t.light()).count();
    // a light tree a runner's repair holds is said once, among the light ones (497 T09)
    let rust: Vec<_> = trees.iter().filter(|t| !t.light()).cloned().collect();
    // 499 T81: a repair or fix-up briefed by hand stands outside the count as the runners' own do, each tree named with its repair
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let outside = l7r_queue::builder_queue::repairs::runner_held_for(&read, &rust);
    let mut beside = if outside.is_empty() {
        String::new()
    } else {
        let named: Vec<String> = outside
            .iter()
            .map(|(t, r)| format!("{} repair {}", name_of(&t.tree), r.id))
            .collect();
        format!(
            " (+{} repairs and fix-ups, outside the count: {})",
            outside.len(),
            named.join(", ")
        )
    };
    let proc = Path::new("/proc");
    let idle = l7r_queue::handout::idle::held_idle_in(common, proc, trees);
    if !idle.is_empty() {
        let said = l7r_queue::handout::idle::said(&idle);
        let _ = write!(
            beside,
            " (+{} held idle, outside the count: {said})",
            idle.len()
        );
    }
    let light = l7r_queue::builder_queue::light::held(common, proc, trees).len();
    if light > 0 {
        let _ = write!(beside, " (+{light} light, by their own count)");
    }
    let flying = builder_tree::count::held(common, proc, trees).len();
    (flying, format!("builder-next: {flying} of {builders} builders in flight (L7R_BUILDERS){beside}, {free} pool tree(s) free\n"))
}

// A tree's name as the pool says it, `b1` of `/diagram/.worktrees/b1`.
fn name_of(tree: &Path) -> String {
    tree.file_name().map_or_else(
        || tree.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::{name_of, Path};

    #[test]
    fn a_tree_is_named_by_its_directory_and_one_with_no_name_by_its_path() {
        assert_eq!(name_of(Path::new("/diagram/.worktrees/b1")), "b1");
        assert_eq!(name_of(Path::new("/")), "/");
    }
}
