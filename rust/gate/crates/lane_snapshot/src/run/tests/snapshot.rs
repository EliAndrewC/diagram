// The develop-to-main tier's snapshot batch on real repositories: the world the end-to-end tests share, with the three branches, hand-ins
// and filings on `develop`. What the run decides between its calls is tested on values in
// `run/snapshot/rounds/tests.rs`; a batch from its freeze to its landing is `e2e/placed.rs`'s.

use std::path::Path;

use super::*;

impl World {
    // `staging` and `develop` made at `origin/main`, the clone's record's
    // `review-tier` `builder`, so no tier review is asked (the tests of one are in `e2e/review.rs`, [`Self::reviewed`]).
    pub(in super::super) fn staged(&self) {
        self.switches(r#"{"review-tier": {"state": "builder"}}"#);
    }

    // [`Self::staged`] with `review-tier` at its default, `develop-to-main`: the snapshot batch asks its tier review.
    pub(super) fn reviewed(&self) {
        self.switches("{}");
    }

    fn switches(&self, record: &str) {
        karo_os::testkit::knobs::write(&self.clone, &record);
        let main = git(&self.clone, &["rev-parse", "origin/main"]);
        git(&self.clone, &["update-ref", "refs/heads/staging", &main]);
        git(&self.clone, &["update-ref", "refs/heads/develop", &main]);
    }

    // A staged hand-in of `task` that has passed the correctness tier: committed on `develop`'s tip, `staging` and `develop`
    // moved to it, kept under its done ref and on the pool's log with `"base": "staged"`.
    pub(in super::super) fn on_develop(&self, task: &str, file: &str, text: &str) -> String {
        self.on_develop_all(task, &[(file, text)])
    }

    // [`Self::on_develop`] of a hand-in that writes each of `files` (its path, its text) in its one commit.
    pub(super) fn on_develop_all(&self, task: &str, files: &[(&str, &str)]) -> String {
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
        let named: Vec<&str> = files.iter().map(|(file, _)| *file).collect();
        self.commit_new(&tree, &format!("461 {task}: work on {}", named.join(" ")));
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        // a change of two features (`T01,462:T02`) kept under a ref a task, each under its own feature's
        for t in task.split(',') {
            let (f, t) = karo_text::names::own("461", t);
            git(
                &self.clone,
                &["update-ref", &format!("refs/karo/done/{f}-{t}"), &sha],
            );
        }
        let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "handed_in": true, "base": "staged", "detail": format!("461 {task}"), "commit": sha});
        let log = self.common.join(karo_text::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(&log, text).unwrap();
        sha
    }

    // What `tree` has staged committed as `subject`, one that `develop` does not hold yet. The lane knows a change main holds by its
    // author's second and its subject (`karo_gate_task_base::held`), and a test makes several commits a second: two of one subject
    // were read as one whenever no second passed between them, and the later one never landed (S2443).
    fn commit_new(&self, tree: &Path, subject: &str) {
        let held = git(&self.clone, &["log", "--format=%s", "refs/heads/develop"]);
        assert!(!held.lines().any(|s| s == subject), "twice: {subject}");
        git(tree, &["commit", "-qm", subject]);
    }

    pub(in super::super) fn owed(&self) -> Vec<String> {
        self.lane()
            .iter()
            .filter(|x| x["event"] == "owed")
            .map(|x| x["line"].as_str().unwrap().to_owned())
            .collect()
    }

    // Whether `branch` holds `origin/main` as fetched.
    pub(super) fn holds_main(&self, branch: &str) -> bool {
        git(&self.clone, &["fetch", "-q", "origin"]);
        let base = git(&self.clone, &["merge-base", "origin/main", branch]);
        base == git(&self.clone, &["rev-parse", "origin/main"])
    }

    // A coordinator's filing on `develop`: `file` written in one commit there, `staging` and `develop` moved to it, no hand-in.
    pub(in super::super) fn filing(&self, file: &str, text: &str) -> String {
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
        self.commit_new(&tree, &format!("file-staged: a filing of {file}"));
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }

    // The session's fix on `develop`: `file` removed in one filing commit, `staging` and `develop` moved to it.
    pub(in super::super) fn removed_on_develop(&self, file: &str) -> String {
        let tree = self.dir.path().join("fix-on-develop");
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        let at = tree.to_string_lossy().into_owned();
        git(
            &self.clone,
            &["worktree", "add", "-q", "--detach", &at, &tip],
        );
        git(&tree, &["rm", "-q", file]);
        self.commit_new(&tree, &format!("file-staged: {file} removed"));
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }

    // The correctness tier's `moved` line (`karo_gate_lane_tier::snapshot`'s step 4): `develop` moved to `to` after a green run of `ran`, `prefix`
    // where the move was a bisection's prefix (`e2e/placed.rs`).
    pub(super) fn tier_moved(&self, ran: &str, to: &str, prefix: bool) {
        let mut v = json!({"tier": karo_gate_lane_base::tier::TIER, "id": "check-1", "snapshot": ran, "from": "x"});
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
