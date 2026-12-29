// A task its builder found already built, closed from its own tree, which saves the session a release, a withdrawal and a filing by
// hand. The hand-in (`rust/gate/crates/land_hand_in/src/hand_in/already_built.rs`) writes the withdrawal onto `staging`; this is its
// end: a `withdrawn` line on the pool's log (no done ref, since the lane has nothing of it to land), the tree released, the tasks'
// starts in it ended, one line said.

use std::path::Path;

use serde_json::json;

use super::Found;
use crate::builder_tree;
use crate::reply;
use karo_gate_core::Reply;

impl Found {
    // The withdrawal committed as `sha` (`said` what moved, e.g. `, refs/heads/staging moved to it`) logged, the tree released,
    // the starts ended, and the one line for the session (a release's stdout left out); a release's stderr and code are the reply's.
    #[must_use]
    pub fn withdrawn(&self, sha: &str, evidence: &str, said: &str) -> Reply {
        let env = (self.doors.env)();
        let (p, tree) = (&self.p, &self.tree);
        let line = json!({"utc": env.now, "event": "withdrawn", "tree": tree, "detail": self.holder(), "commit": sha, "evidence": evidence});
        builder_tree::log_line(p, &line);
        let freed = (self.doors.release)(p, (&self.tasks, &self.feature), &env);
        // how many starts ended is not reported: the withdrawal's reply is one line, and a start left holds nothing once the tasks are
        // withdrawn
        let _ended =
            karo_records::features::marks::end_in(&p.common, tree, &self.feature, &self.tasks);
        let out = one_line(&self.feature, &self.tasks, sha, said, tree);
        reply(out, freed.stderr, freed.code)
    }
}

impl Found {
    // A lane repair found already built, answered moot as `make repair-moot` answers it (`said` its line): a `withdrawn` line on the
    // pool's log naming the repair, no commit and no done ref, the tree released, the starts ended, one line said. The line ends with
    // `owed`: `nothing owed`, or the tick its tasks still owe where the hand-in could not tick them.
    #[must_use]
    pub fn mooted(&self, repair: &str, evidence: &str, said: &str, owed: &str) -> Reply {
        let env = (self.doors.env)();
        let (p, tree) = (&self.p, &self.tree);
        let line = json!({"utc": env.now, "event": "withdrawn", "tree": tree, "detail": self.holder(), "moot": repair, "evidence": evidence});
        builder_tree::log_line(p, &line);
        let freed = (self.doors.release)(p, (&self.tasks, &self.feature), &env);
        let _ended =
            karo_records::features::marks::end_in(&p.common, tree, &self.feature, &self.tasks);
        let out = format!(
            "builder-done: repair {repair} answered moot as already built ({}); {} freed - {owed}\n",
            said.trim(),
            tree.display()
        );
        reply(out, freed.stderr, freed.code)
    }
}

impl Found {
    // Tasks found already built whose boxes `at` (a branch) holds ticked already: a `withdrawn` line on the pool's log, by which the
    // run list knows the builder's end, with no commit since none was made; the tree released, the starts ended, one line said.
    #[must_use]
    pub fn stood(&self, evidence: &str, at: &str) -> Reply {
        let env = (self.doors.env)();
        let (p, tree) = (&self.p, &self.tree);
        let line = json!({"utc": env.now, "event": "withdrawn", "tree": tree, "detail": self.holder(), "ticked_on": at, "evidence": evidence});
        builder_tree::log_line(p, &line);
        let freed = (self.doors.release)(p, (&self.tasks, &self.feature), &env);
        let _ended =
            karo_records::features::marks::end_in(&p.common, tree, &self.feature, &self.tasks);
        let out = format!(
            "builder-done: {} {} ticked on {at} already, nothing committed; {} freed - nothing owed\n",
            self.feature,
            self.tasks.join(","),
            tree.display()
        );
        reply(out, freed.stderr, freed.code)
    }
}

// The one line: what was withdrawn, where the commit went, and that the tree is free.
fn one_line(feature: &str, tasks: &[String], sha: &str, said: &str, tree: &Path) -> String {
    format!(
        "builder-done: {feature} {} withdrawn as already built, committed as {}{said}; {} freed - nothing owed\n",
        tasks.join(","),
        sha.get(..10).unwrap_or(sha),
        tree.display()
    )
}
