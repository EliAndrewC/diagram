// The carried claims findings and the known drifts a landing records are filed onto `staging`, because a landing writes no
// tracked file onto main. The first pass and the claims wait run `claims carry` and `claims known` in the landing's tree, which
// write their rows there (`claims-carried.jsonl` with a new open task's own file, a drift's with its task). Each row
// HEAD lacks is then read off, those files are put back as HEAD holds them, and the rows are written again by the same writers
// (the project's `claims-carry`, `rulings::append`) in a scratch tree at `staging`'s tip, so a new task takes the next id of
// `staging`'s tasks and not of the landing's. That commit goes onto `staging` by the filing's own steps
// (`file_staged::file_rows`) and reaches main with the next batch.
//
// The claims gate, which the landing asks again, reads `staging`'s rows beside its own tree's (`claims`' `carry/staged.rs`), so
// the wait does not meet its own `carry:` or `known:` refusal again. Where there is no `staging`, or the filing stops, the rows
// are put back all the same and said, and the gate refuses as it would on an unfiled carry.
//
// At a hand-in the rows stay in the tree uncommitted, and its own commit takes them with the work.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use karo_records::features::{lookup, rulings};
use serde_json::Value;

use super::Land;

// The ref the rows are filed onto.
const STAGING: &str = "refs/heads/staging";
// The carry record's name (`claims`' `carry::RECORD`).
pub(super) const CARRIED: &str = "claims-carried.jsonl";

impl Land {
    // The rows the carry or the known drifts wrote into `paths` (relative to the root), filed onto `staging` under `message` and the
    // tree put back to its HEAD for `paths`; at a hand-in left in the tree for its commit.
    // PROCESS: LANDING_WRITES_NO_TRACKED_FILE.rest_filed_to_staging
    pub(super) fn file_records(&self, paths: &[String], message: &str) -> Result<(), String> {
        if self.hand_in.borrow().is_some() {
            return Ok(());
        }
        let mut rows: Vec<(String, Value)> = Vec::new();
        let holds = |rel: &str, text: &str| {
            if rel.ends_with(CARRIED) {
                text.to_owned()
            } else {
                rulings::in_file(rel, text)
            }
        };
        for rel in paths {
            let now = std::fs::read_to_string(self.root.join(rel)).unwrap_or_default();
            let now = holds(rel, &now);
            let was = holds(rel, &self.at_head(rel)?.unwrap_or_default());
            let before: HashSet<&str> = was.lines().collect();
            for line in now.lines() {
                if line.trim().is_empty() || before.contains(line) {
                    continue;
                }
                let row = serde_json::from_str(line).map_err(|e| format!("land: {rel}: {e}"))?;
                rows.push((rel.clone(), row));
            }
        }
        self.put_back(paths)?;
        if rows.is_empty() {
            return Ok(());
        }
        let (rc, tip) = self.run(&["git", "rev-parse", "-q", "--verify", STAGING], &[])?;
        let stop = if rc == 0 {
            let scratch = self.git_dir()?.join("karo-carry-filed");
            let filed = self.filed_records(&scratch, tip.trim(), &rows, message);
            let at = scratch.to_string_lossy().into_owned();
            let _ = self.run(&["git", "worktree", "remove", "--force", &at], &[]);
            super::scratch_tree::target_gone(&scratch);
            filed?
        } else {
            Some("no staging to file onto".to_owned())
        };
        let named: BTreeSet<&str> = rows.iter().map(|(rel, _)| rel.as_str()).collect();
        let named = named.into_iter().collect::<Vec<_>>().join(", ");
        match stop {
            None => self.say(&format!("land: {message} - its rows in {named} filed onto staging by the filing's own route, not main (486 T25, plan D7)")),
            Some(why) => self.warn(&format!("land: {message} - its rows in {named} could not be filed onto staging ({why}) - put back, not main; the claims gate refuses them unfiled (486 T25, plan D7)")),
        }
        Ok(())
    }

    // The findings `keys` filed as a new task of the feature at `d` by the project's program, which says what it filed: a silent one, or
    // none listed, filed nothing.
    fn carried(&self, d: &Path, keys: &[String], ruling: &str) -> Result<(), String> {
        let of = serde_json::json!({"dir": d, "keys": keys, "ruling": ruling});
        let said = self
            .inproc
            .told(&self.root, "claims-carry", &of.to_string())?;
        if said.is_empty() {
            return Err("no program of the project's filed the carried findings".to_owned());
        }
        Ok(())
    }

    // `rel`'s text at HEAD, None where HEAD lacks it.
    fn at_head(&self, rel: &str) -> Result<Option<String>, String> {
        let spec = format!("HEAD:{rel}");
        if self.run(&["git", "cat-file", "-e", &spec], &[])?.0 != 0 {
            return Ok(None);
        }
        // `run`, which says a git that cannot start; a blob `cat-file -e` found is shown with nothing on stderr
        Ok(Some(self.run(&["git", "show", &spec], &[])?.1))
    }

    // Each of `paths` put back as HEAD holds it, removed where HEAD lacks it.
    // PROCESS: LANDING_WRITES_NO_TRACKED_FILE.landing_tree_put_back
    fn put_back(&self, paths: &[String]) -> Result<(), String> {
        for rel in paths {
            if self.at_head(rel)?.is_some() {
                self.run(&["git", "checkout", "-q", "HEAD", "--", rel], &[])?;
            } else if self.root.join(rel).is_file() {
                std::fs::remove_file(self.root.join(rel))
                    .map_err(|e| format!("land: {rel}: {e}"))?;
            }
        }
        Ok(())
    }

    // `rows` written again in a scratch tree at `tip`, committed and filed: None where filed (or where nothing was to write), else
    // the stop.
    fn filed_records(
        &self,
        scratch: &Path,
        tip: &str,
        rows: &[(String, Value)],
        message: &str,
    ) -> Result<Option<String>, String> {
        let at = scratch.to_string_lossy().into_owned();
        let _ = self.run(&["git", "worktree", "remove", "--force", &at], &[]);
        let (rc, out) = self.run(&["git", "worktree", "add", "-q", "--detach", &at, tip], &[])?;
        if rc != 0 {
            return Ok(Some(format!("no scratch tree: {}", out.trim())));
        }
        for (rel, row) in rows {
            // the feature's directory, or the standalone tasks' home, whichever file of it the row stands in
            let home = lookup::holder_of(rel).unwrap_or_default();
            let d = scratch.join(&home);
            // the standalone tasks' home stands whether or not its folder does: git keeps no empty one
            if karo_records::features::lookup::is_home_dir(&d) {
                std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            }
            // a carried finding needs the tasks its box goes among; a drift's row stands in a feature that has none yet
            let (held, want) = if rel.ends_with(CARRIED) {
                (
                    karo_records::features::spec_dir::has_tasks(&d),
                    Path::new(rel).with_file_name("tasks.md"),
                )
            } else {
                (d.is_dir(), home.into())
            };
            if !held {
                return Ok(Some(format!("staging holds no {}", want.display())));
            }
            let wrote = if rel.ends_with(CARRIED) {
                let keys: Vec<String> = row
                    .get("keys")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                let ruling = row
                    .get("ruling")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if keys.is_empty() {
                    continue; // a row carrying no key files nothing
                }
                self.carried(&d, &keys, ruling)
            } else {
                rulings::append(&d, row, &karo_text::pyjson::dumps(row, None, false)).map(drop)
            };
            if let Err(why) = wrote {
                return Ok(Some(format!("{rel}: {why}")));
            }
        }
        let git = |args: &[&str]| -> Result<(i32, String), String> {
            let mut cmd = vec!["git", "-C", at.as_str()];
            cmd.extend(args);
            self.run(&cmd, &[])
        };
        git(&["add", "-A", "--", "specs"])?;
        if git(&["status", "--porcelain", "--", "specs"])?
            .1
            .trim()
            .is_empty()
        {
            return Ok(None);
        }
        let full = format!("{message}, filed onto staging (486 T25, plan D7)");
        let (rc, out) = git(&["commit", "-q", "-m", &full, "--", "specs"])?;
        if rc != 0 {
            return Ok(Some(format!("its commit failed: {}", out.trim())));
        }
        let head = git(&["rev-parse", "HEAD"])?.1.trim().to_owned();
        super::file_staged::file_rows(scratch, &head)
    }
}

#[cfg(test)]
pub mod tests;
