//! A TASK ITS BUILDER FOUND ALREADY BUILT, CLOSED FROM ITS OWN TREE (468 T104; the GM 2026-12-03 asked it prioritized): 3 of the
//! first 9 verification tasks that day (474 T20, 475 T07, 475 T08) and 7+ handouts the day before ended "already built", each
//! costing the session `make builder-tree-release`, `make task-withdraw` (refused while the tree was held) and `make file-staged`.
//! The land crate's `hand_in/already_built.rs` writes the withdrawal onto `staging`; this is its end: a `withdrawn` line on the
//! pool's log (no done ref - the lane has nothing of it to land), the tree released, the tasks' starts in it ended, ONE line.

use std::path::Path;

use serde_json::json;

use super::Found;
use crate::builder_tree::{self, Env};
use crate::reply;
use l7r_gate_core::Reply;

impl Found {
    /// The withdrawal committed as `sha` (`said` what moved, e.g. `, refs/heads/staging moved to it`) logged, the tree released,
    /// the starts ended, and the one line for the session (a release's stdout left out); a release's stderr and code are the reply's.
    #[must_use]
    pub fn withdrawn(&self, sha: &str, evidence: &str, said: &str) -> Reply {
        let env = Env::live();
        let (p, tree) = (&self.p, &self.tree);
        let line = json!({"utc": env.now, "event": "withdrawn", "tree": tree, "detail": self.holder(), "commit": sha, "evidence": evidence});
        builder_tree::log_line(p, &line);
        let freed = builder_tree::release(p, &self.tasks, &self.feature, &env);
        // how many starts ended is not reported: the withdrawal's reply is ONE line (468 T104), and a start left (0 ended) holds
        // nothing once the tasks are withdrawn - answered.rs's hand-in drops the count the same way
        let _ended =
            l7r_shared::speckit::marks::end_in(&p.common, tree, &self.feature, &self.tasks);
        let out = one_line(&self.feature, &self.tasks, sha, said, tree);
        reply(out, freed.stderr, freed.code)
    }
}

impl Found {
    /// A LANE REPAIR FOUND ALREADY BUILT (468 T143), answered moot as `make repair-moot` answers it (`said` its line): a `withdrawn`
    /// line on the pool's log naming the repair, no commit and no done ref, the tree released, the starts ended, ONE line - its end
    /// `owed` (468 T169: `nothing owed`, or the tick its tasks still owe where the hand-in could not tick them).
    #[must_use]
    pub fn mooted(&self, repair: &str, evidence: &str, said: &str, owed: &str) -> Reply {
        let env = Env::live();
        let (p, tree) = (&self.p, &self.tree);
        let line = json!({"utc": env.now, "event": "withdrawn", "tree": tree, "detail": self.holder(), "moot": repair, "evidence": evidence});
        builder_tree::log_line(p, &line);
        let freed = builder_tree::release(p, &self.tasks, &self.feature, &env);
        let _ended =
            l7r_shared::speckit::marks::end_in(&p.common, tree, &self.feature, &self.tasks);
        let out = format!(
            "builder-done: repair {repair} answered moot as already built ({}); {} freed - {owed}\n",
            said.trim(),
            tree.display()
        );
        reply(out, freed.stderr, freed.code)
    }
}

/// The one line: what was withdrawn, where the commit went, and that the tree is free.
fn one_line(feature: &str, tasks: &[String], sha: &str, said: &str, tree: &Path) -> String {
    format!(
        "builder-done: {feature} {} withdrawn as already built, committed as {}{said}; {} freed - nothing owed\n",
        tasks.join(","),
        sha.get(..10).unwrap_or(sha),
        tree.display()
    )
}
