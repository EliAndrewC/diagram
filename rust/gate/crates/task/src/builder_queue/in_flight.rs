// The builders in flight as `make builder-next` counts and says them (split from `builder_queue.rs` at 497 T09, the 1,000-line bar).

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool;

use crate::builder_tree;

// `make builder-next`'s count of the builders in flight among `trees` under `common` and its line: the lane's runners' own
// builders said apart, outside the count (468 T219), and the trees held idle (477 T698: a recorded wait, no live builder) too,
// each named.
pub(crate) fn in_flight(
    common: &Path,
    trees: &[builder_pool::Tree],
    builders: usize,
) -> (usize, String) {
    let free = trees.iter().filter(|t| t.free() && !t.light()).count();
    // a light tree a runner's repair holds is said once, among the light ones (497 T09)
    let rust: Vec<_> = trees.iter().filter(|t| !t.light()).cloned().collect();
    let outside = l7r_queue::builder_queue::repairs::runner_held(common, &rust).len();
    let mut beside = if outside == 0 {
        String::new()
    } else {
        format!(" (+{outside} the lane's runners started, outside the count)")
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
