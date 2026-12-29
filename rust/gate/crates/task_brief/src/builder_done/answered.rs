// A repair's end kept: a batch's fix-up ([`Found::fixed_line`]), a staged setting's integrate repair ([`Found::integrated`]) and a
// superseded batch's fix-up ([`Found::kept_for_carry`]). Each writes a `done` line with the entry it answers, releases the tree and
// ends the tasks' starts; only the last keeps a done ref.

use karo_gate_core::Reply;
use serde_json::json;

use super::{builder_tree, Env, Found, REFS};

impl Found {
    // A batch's fix-up kept, the batch's ref moved onto `sha` already. Its `done` line names the entry it answers (`repair_of`) and has
    // no `handed_in`, because it is the batch's next attempt and never a hand-in the lane would batch. It gets no done ref: the tasks'
    // refs are the batch's own changes, which this would write over.
    //
    // Its line and its tree's end ([`Found::fixed_end`]) are two calls, with the fix-up's merge into `staging` between them: the line
    // stands whatever the merge comes to, and the tree is held while its builder owes one.
    pub fn fixed_line(&self, sha: &str) {
        self.line(sha, None, &(self.doors.env)());
    }

    // The tree released after [`Found::fixed_line`], and what is said of the fix-up.
    #[must_use]
    pub fn fixed_end(&self, sha: &str, at: &str) -> Reply {
        let said = format!("the batch's ONE fix-up: {at} moved onto it, the batch's next attempt (make lane for its place) - no done ref, no hand-in of its own");
        self.end(sha, &said, &(self.doors.env)())
    }

    // A staged setting's integrate repair kept, `at` (`staging`) moved onto `sha` already. As with a fix-up, its `done` line names the
    // entry it answers, here with `"base": "staged"`, and there is no done ref and no `handed_in`. The commit already stands on
    // `staging`, so no lane batches it. A ref would be wrong too: an entry whose `why` is `main` has no task to key one under, and the
    // task of one whose `why` is `revert` is the failing change's, whose own repair builds on the done ref this commit would write
    // over.
    #[must_use]
    pub fn integrated(&self, sha: &str, at: &str) -> Reply {
        self.integrated_in(sha, at, &(self.doors.env)())
    }

    pub(crate) fn integrated_in(&self, sha: &str, at: &str, env: &Env) -> Reply {
        let said = format!("the integrate repair's commit: {at} moved onto it - no done ref, no hand-in for the lane to batch");
        self.answered_in(sha, Some("staged"), &said, env)
    }

    // A superseded batch's fix-up kept for a carry. The lane ended its batch as superseded, so no ref takes the commit and no lane
    // batches it. It is kept under the tasks' done refs, which say that a commit waits on its carry (`make builder-trees` lists it,
    // `make carry` deletes them), and its `done` line names the closed entry with no `handed_in`.
    #[must_use]
    //
    // # Errors
    //
    // The refusal where a ref could not be written: the commit undone, the tree still held.
    pub fn kept_for_carry(&self, sha: &str) -> Result<Reply, Reply> {
        self.kept_for_carry_in(sha, &(self.doors.env)())
    }

    pub(crate) fn kept_for_carry_in(&self, sha: &str, env: &Env) -> Result<Reply, Reply> {
        let a = self.ask();
        let refs: Vec<String> = a
            .tasks
            .iter()
            .map(|t| format!("{REFS}{}", a.ref_of(t)))
            .collect();
        let (refs, unkept) = self.write_refs(refs, sha);
        if !unkept.is_empty() {
            return Err(self.refused_unkept(sha, &refs, &unkept));
        }
        let said = format!("kept at {} for a carry - no batch to take it, no hand-in for the lane to batch; where its work is still wanted: make carry COMMIT={sha}", refs.join(", "));
        Ok(self.answered_in(sha, None, &said, env))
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
            karo_records::features::marks::end_in(&p.common, tree, a.feature, a.tasks)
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
