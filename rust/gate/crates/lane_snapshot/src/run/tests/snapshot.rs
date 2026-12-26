// The develop-to-main tier's snapshot batch on real repositories: the world its groups below share, with the staged setting, hand-ins
// and filings on `develop`. What the run decides between its calls is tested on values in
// `run/snapshot/rounds/tests.rs`; a batch from its freeze to its landing is `snapshot/red.rs`'s placed red.

use super::*;
use l7r_gate_lane_base::lines::MODE;

impl World {
    // The staged setting: the clone's record's `hand-in-base` `staged`, and `staging` and `develop` made at `origin/main` - its
    // `review-tier` `builder`, so no tier review is asked (the tests of one are in `snapshot/review.rs`, [`Self::reviewed`]).
    fn staged(&self) {
        self.switches(
            r#"{"hand-in-base": {"state": "staged"}, "review-tier": {"state": "builder"}}"#,
        );
    }

    // The staged setting with `review-tier` at its default, `develop-to-main`: the snapshot batch asks its tier review.
    pub(super) fn reviewed(&self) {
        self.switches(r#"{"hand-in-base": {"state": "staged"}}"#);
    }

    fn switches(&self, record: &str) {
        put(&self.clone, "docs/settings/switches.json", record);
        let main = git(&self.clone, &["rev-parse", "origin/main"]);
        git(&self.clone, &["update-ref", "refs/heads/staging", &main]);
        git(&self.clone, &["update-ref", "refs/heads/develop", &main]);
    }

    // A staged hand-in of `task` that has passed the correctness tier: committed on `develop`'s tip, `staging` and `develop`
    // moved to it, kept under its done ref and on the pool's log with `"base": "staged"`.
    pub(super) fn on_develop(&self, task: &str, file: &str, text: &str) -> String {
        self.on_develop_all(task, &[(file, text)])
    }

    // [`Self::on_develop`] of a hand-in that writes each of `files` (its path, its text) in its one commit.
    fn on_develop_all(&self, task: &str, files: &[(&str, &str)]) -> String {
        let tree = self.dir.path().join(format!("s-{task}-{}", files[0].0));
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        git(
            &self.clone,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &tree.to_string_lossy(),
                &tip,
            ],
        );
        for (file, text) in files {
            put(&tree, file, text);
        }
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", &format!("461 {task}: work")]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        // a change of two features (`T01,462:T02`) kept under a ref a task, each under its own feature's
        for t in task.split(',') {
            let (f, t) = l7r_text::names::own("461", t);
            git(
                &self.clone,
                &["update-ref", &format!("refs/l7r/done/{f}-{t}"), &sha],
            );
        }
        let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "handed_in": true, "base": "staged", "detail": format!("461 {task}"), "commit": sha});
        let log = self.common.join(l7r_text::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(&log, text).unwrap();
        sha
    }

    fn owed(&self) -> Vec<String> {
        self.lane()
            .iter()
            .filter(|x| x["event"] == "owed")
            .map(|x| x["line"].as_str().unwrap().to_owned())
            .collect()
    }

    // Whether `branch` holds `origin/main` as fetched.
    fn holds_main(&self, branch: &str) -> bool {
        git(&self.clone, &["fetch", "-q", "origin"]);
        let base = git(&self.clone, &["merge-base", "origin/main", branch]);
        base == git(&self.clone, &["rev-parse", "origin/main"])
    }

    // A coordinator's filing on `develop`: `file` written in one commit there, `staging` and `develop` moved to it, no hand-in.
    fn filing(&self, file: &str, text: &str) -> String {
        let tree = self
            .dir
            .path()
            .join(format!("f-{}", file.replace('/', "-")));
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        git(
            &self.clone,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &tree.to_string_lossy(),
                &tip,
            ],
        );
        put(&tree, file, text);
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "file-staged: a filing"]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }

    // The session's fix on `develop`: `file` removed in one filing commit, `staging` and `develop` moved to it.
    fn removed_on_develop(&self, file: &str) -> String {
        let tree = self.dir.path().join("fix-on-develop");
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        let at = tree.to_string_lossy().into_owned();
        git(
            &self.clone,
            &["worktree", "add", "-q", "--detach", &at, &tip],
        );
        git(&tree, &["rm", "-q", file]);
        git(&tree, &["commit", "-qm", "file-staged: the part removed"]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }

    // The correctness tier's `moved` line (`l7r_gate_lane_tier::snapshot`'s step 4): `develop` moved to `to` after a green run of `ran`, `prefix`
    // where the move was a bisection's prefix (`red.rs`).
    fn tier_moved(&self, ran: &str, to: &str, prefix: bool) {
        let mut v = json!({"tier": l7r_gate_lane_base::tier::TIER, "id": "check-1", "snapshot": ran, "from": "x"});
        if prefix {
            v["prefix"] = json!(1);
            v["ran"] = json!(ran);
            v["to"] = json!(to);
        } else if to != ran {
            v["to"] = json!(to);
        }
        log::append(&self.common, "2026-12-05T00:00:00Z", "moved", &v).unwrap();
    }
}

// The tree the mirror stand-in last ran in.
fn mirrored_in(w: &World) -> PathBuf {
    PathBuf::from(
        std::fs::read_to_string(w.common.join("mirrored-in"))
            .unwrap()
            .trim(),
    )
}

mod ahead;
mod held_out;
mod red;
mod review;
mod rows_again;
mod seams;
