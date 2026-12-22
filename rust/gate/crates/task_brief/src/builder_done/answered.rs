// A REPAIR'S END KEPT (moved out of `builder_done.rs` by feature 462 T604, which brought that file past its scale bar): a batch's
// fix-up ([`Found::fixed_line`], 461 T155) and a staged setting's integrate repair ([`Found::integrated`], 464 T03) - each a `done` line
// with the entry it answers and no done ref, the tree released and the tasks' starts ended.

use l7r_gate_core::Reply;
use serde_json::json;

use super::{builder_tree, Env, Found, REFS};

impl Found {
    // A BATCH'S FIX-UP KEPT (461 T155; the land crate's `hand_in/fixup.rs`, which has moved the batch's ref onto `sha`): its `done`
    // line with the entry it answers (`repair_of`) and NO `handed_in` - it is the batch's next attempt, never a hand-in the lane
    // would batch - NO done ref (the tasks' refs are the batch's own changes, which this would write over), the tree released
    // and the tasks' starts in it ended.
    // Its line ([`Found::fixed_line`]) and its tree's end ([`Found::fixed_end`]) are two calls, the fix-up's merge into `staging`
    // between them (497 T48): the line stands whatever the merge comes to, and the tree is held while its builder owes one.
    pub fn fixed_line(&self, sha: &str) {
        self.line(sha, None, &(self.doors.env)());
    }

    // The tree released after [`Found::fixed_line`], and what is said of the fix-up.
    #[must_use]
    pub fn fixed_end(&self, sha: &str, at: &str) -> Reply {
        let said = format!("the batch's ONE fix-up: {at} moved onto it, the batch's next attempt (make lane for its place) - no done ref, no hand-in of its own");
        self.end(sha, &said, &(self.doors.env)())
    }

    // A STAGED SETTING'S INTEGRATE REPAIR KEPT (464 T03; the land crate's `hand_in/integrate.rs`, which has moved `at`, `staging`,
    // onto `sha`): as a fix-up's ([`Found::fixed_line`]) - its `done` line with the entry it answers (`repair_of`) and `"base":
    // "staged"`, NO done ref and NO `handed_in` - since the commit already stands on `staging`, no lane batches it, a `why` `main`
    // entry has no task to key a ref under, and a `why` `revert` entry's task is the failing change's, whose done ref the change's own
    // repair builds on and this commit would write over. The tree released and the tasks' starts in it ended.
    #[must_use]
    pub fn integrated(&self, sha: &str, at: &str) -> Reply {
        self.integrated_in(sha, at, &(self.doors.env)())
    }

    pub(crate) fn integrated_in(&self, sha: &str, at: &str, env: &Env) -> Reply {
        let said = format!("the integrate repair's commit: {at} moved onto it - no done ref, no hand-in for the lane to batch");
        self.answered_in(sha, Some("staged"), &said, env)
    }

    // A SUPERSEDED BATCH'S FIX-UP KEPT FOR A CARRY (468 T39; the land crate's `hand_in/fixup/ended.rs`, which has committed `sha`
    // on the batch as carried): the lane ended its batch as superseded, so no ref takes it and no lane batches it - it is kept
    // under the tasks' done refs, which say "this commit waits on its carry" (`make builder-trees` lists it, `make carry` spends
    // them), its `done` line naming the closed entry (`repair_of`) with NO `handed_in`, the tree released, its starts ended.
    #[must_use]
    pub fn kept_for_carry(&self, sha: &str) -> Reply {
        self.kept_for_carry_in(sha, &(self.doors.env)())
    }

    pub(crate) fn kept_for_carry_in(&self, sha: &str, env: &Env) -> Reply {
        let a = self.ask();
        let refs: Vec<String> = a
            .tasks
            .iter()
            .map(|t| format!("{REFS}{}", a.ref_of(t)))
            .collect();
        for name in &refs {
            (self.doors.git)(&self.p.clone, &["update-ref", name, sha]);
        }
        let said = format!("kept at {} for a carry - no batch to take it, no hand-in for the lane to batch; where its work is still wanted: make carry COMMIT={sha}", refs.join(", "));
        self.answered_in(sha, None, &said, env)
    }

    // The `done` line of a commit that answers a repair entry outside the lane's hand-ins ([`Found::integrated`],
    // [`Found::kept_for_carry`]), the tree released and its starts ended, `said` the reply's words for it.
    fn answered_in(&self, sha: &str, base: Option<&str>, said: &str, env: &Env) -> Reply {
        self.line(sha, base, env);
        self.end(sha, said, env)
    }

    // The `done` line of the repair's commit `sha`, `base` the word of the branch it stands on.
    fn line(&self, sha: &str, base: Option<&str>, env: &Env) {
        let (p, tree) = (&self.p, &self.tree);
        self.timed("log", || {
            let holder = self.holder();
            let mut line = json!({"utc": env.now, "event": "done", "tree": tree, "detail": holder, "commit": sha});
            if let Some(r) = self.repair() {
                line["repair_of"] = json!(r);
            }
            if let Some(base) = base {
                line["base"] = json!(base);
            }
            builder_tree::log_line(p, &line);
        });
    }

    // The tree released, the tasks' starts in it ended, the commit `sha` named with `said`.
    fn end(&self, sha: &str, said: &str, env: &Env) -> Reply {
        let (p, tree, a) = (&self.p, &self.tree, self.ask());
        let mut freed = self.timed("release", || {
            (self.doors.release_merge)(p, tree, (a.tasks, a.feature), env)
        });
        self.timed("marks", || {
            l7r_records::features::marks::end_in(&p.common, tree, a.feature, a.tasks)
        });
        freed.stdout = format!(
            "builder-done: {} committed as {} (\"{}\"), {said}\n{}",
            tree.display(),
            sha.get(..10).unwrap_or(sha),
            a.subject,
            freed.stdout
        );
        freed
    }
}
