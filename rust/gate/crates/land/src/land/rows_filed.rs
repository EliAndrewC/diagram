// THE LANDING WRITES NO LEDGER ROW (486 T09; plan D7, spec US2 scenarios 1 and 3, FR-008, SC-002): a task's rows ride in its hand-in
// (`hand_in/rows.rs`), and the landing's first pass and its claims wait check them and write none onto main. `cheap.rs`'s
// `write_ledger`, which wrote and committed them in the landing's own commit, is gone.
//
// A ROW OWED AT LANDING FOR A HAND-IN MADE BEFORE 486 T09 IS FILED ONTO `staging` (D7: "a row owed at landing for a hand-in made
// before this phase"), its plan reviews' rows and its traced passes' alike, and a later hand-in's is not. THE CUTOFF, HOW IT IS
// RECOGNIZED: a task of the landing is an earlier hand-in where its newest hand-in in the pool's log (`builder-pool.log`'s `done`
// line, `lane_log::hand_ins`) names a commit whose message lacks the hand-in's mark (`hand_in/rows.rs`'s `MARK`), the trailer a
// hand-in puts there only where its writes ran - so a hand-in made before T09, T09's own, and one made by a binary built before
// T09 (at `staged` `make builder-done` runs the coordinator's, until that tree takes T09) are all earlier, by what each did. A task
// with no hand-in in the log, or whose commit is gone, is no earlier hand-in. Where the ledger's check would refuse, the landing's
// two writes of old, `--write-plan-reviews` and `--write specs/<f>/`, both `--landing <f> --tasks <earlier>`, run in a scratch tree
// at `staging`'s tip (never the landing's tree), and of what they append only the rows naming `feature <f>` and an earlier task are
// kept: a pass traced to the feature alone may be a later hand-in's (a task ticked on `staging` is no "open task" to `left.rs`), and
// the session's block review goes by `make file-staged` (`file_staged/plan_rows.rs`). Every row a later hand-in owes, and every row
// naming no earlier task, is refused as D7 says.
//
// THE ROUTE IS THE FILING'S OWN: the rows' one commit goes under `staging` by `make file-staged`'s steps 3 and 4
// (`file_staged::file_rows`, its scratch tree, swap and one retry constant `TAKE_TRIES`), never a ref moved here. The ledger's check
// of a landing or of the lane reads `staging`'s rows beside its own (`reviews`' `ledger_passes/on_staging.rs`), so the landing goes
// on and the rows reach main with the next batch. A landing with no `staging`, or a hand-in's first pass, files nothing: the check
// refuses as it always did; a filing that stops is said, and the check refuses.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{name_of, Land};

// The ref the rows are filed onto.
const STAGING: &str = "refs/heads/staging";

// What one filing of the rows came to.
enum Filing {
    // No row of an earlier hand-in was written: nothing to file.
    Nothing,
    // `staging` took the rows' commit.
    Filed,
    // The filing stopped, `staging` unmoved: its words.
    Stopped(String),
}

impl Land {
    // The rows owed for the tasks of this landing (of feature directory `d`) handed in before 486 T09, written and filed onto
    // `staging` by the filing's own route; a line said where any was, or where the filing stopped.
    pub(super) fn file_owed_rows(&self, d: &Path, tasks: &[String]) -> Result<(), String> {
        if self.hand_in.borrow().is_some() {
            return Ok(());
        }
        let (rc, tip) = self.run(&["git", "rev-parse", "-q", "--verify", STAGING], &[])?;
        if rc != 0 {
            return Ok(());
        }
        let feature = name_of(d);
        let earlier = self.handed_in_earlier(&feature, tasks)?;
        if earlier.is_empty() || self.ledger_refusal(d, tasks).is_empty() {
            return Ok(());
        }
        let scratch = self.git_dir()?.join("l7r-rows-filed");
        let filed = self.filed_at(&scratch, tip.trim(), &feature, &earlier);
        let _ = self.run(
            &["git", "worktree", "remove", "--force", &path(&scratch)],
            &[],
        );
        super::scratch_tree::target_gone(&scratch);
        let which = format!("{feature} {}", earlier.join(","));
        match filed? {
            Filing::Nothing => {}
            Filing::Filed => self.say(&format!("land: the ledger rows owed for {which}, handed in before their hand-ins wrote rows, filed onto staging by the filing's own route, not main (486 T09, plan D7)")),
            Filing::Stopped(why) => self.warn(&format!("land: the ledger rows owed for {which} could not be filed onto staging - the filing stopped, staging unmoved: {why}; the ledger's check refuses them")),
        }
        Ok(())
    }

    // The tasks of `tasks` (of the feature directory named `feature`) handed in before 486 T09: each whose newest hand-in in the
    // pool's log names a commit standing in the repository whose message lacks the hand-in's mark (`hand_in/rows.rs`'s `MARK`).
    fn handed_in_earlier(&self, feature: &str, tasks: &[String]) -> Result<Vec<String>, String> {
        use l7r_lane::lane_log;
        let common = super::take_main::common_dir(&self.root)?;
        let pool = lane_log::lines_of(&common.join(l7r_base::names::POOL_LOG));
        let all = lane_log::hand_ins(&pool);
        let key: String = feature.chars().take_while(char::is_ascii_digit).collect();
        let mut out = Vec::new();
        for task in tasks {
            let (f, t) = l7r_base::names::own(&key, task);
            let newest = all
                .iter()
                .rev()
                .find(|h| h.owned().iter().any(|(hf, ht)| hf == f && ht == t));
            let Some(h) = newest else { continue };
            let (rc, body) =
                self.run(&["git", "log", "-1", "--format=%B", &h.commit, "--"], &[])?;
            if rc == 0 && !body.contains(super::hand_in::MARK) {
                out.push(task.clone());
            }
        }
        Ok(out)
    }

    // The rows of `earlier` written in a scratch tree at `tip` and filed: nothing where none was written.
    fn filed_at(
        &self,
        scratch: &Path,
        tip: &str,
        feature: &str,
        earlier: &[String],
    ) -> Result<Filing, String> {
        let at = path(scratch);
        let _ = self.run(&["git", "worktree", "remove", "--force", &at], &[]);
        let (rc, out) = self.run(&["git", "worktree", "add", "-q", "--detach", &at, tip], &[])?;
        if rc != 0 {
            return Err(format!(
                "land: no scratch tree for the owed ledger rows: {}",
                out.trim()
            ));
        }
        let dir = l7r_records::ledger::folder::DIR;
        let ledger = scratch.join(dir);
        let before = texts(&ledger)?;
        let (at_ledger, ticks) = (path(&ledger), earlier.join(" "));
        // where the scratch tree holds the feature, either layout (498 T03)
        let home = l7r_gate_core::spec_dir::rel(&scratch, feature);
        let at_records = format!("{home}/ (the records its checks wrote; make land)");
        for first in [
            vec!["--write-plan-reviews"],
            vec!["--write", at_records.as_str()],
        ] {
            let mut asked: Vec<String> = first.iter().map(|a| (*a).to_owned()).collect();
            for a in [
                "--ledger",
                &at_ledger,
                "--landing",
                feature,
                "--tasks",
                &ticks,
            ] {
                asked.push(a.to_owned());
            }
            self.inproc.ledger(&asked, scratch);
        }
        let ids: Vec<&str> = earlier.iter().map(String::as_str).collect();
        kept_only(&ledger, &before, feature, &ids)?;
        let git = |args: &[&str]| -> Result<(i32, String), String> {
            let mut cmd = vec!["git", "-C", at.as_str()];
            cmd.extend(args);
            self.run(&cmd, &[])
        };
        if git(&["status", "--porcelain", "--", dir])?
            .1
            .trim()
            .is_empty()
        {
            return Ok(Filing::Nothing);
        }
        git(&["add", "--", dir])?;
        let message = format!("{feature} {}: the ledger rows owed at landing for hand-ins made before 486 T09, filed onto staging (make land, plan D7)", earlier.join(","));
        let (rc, out) = git(&["commit", "-q", "-m", &message, "--", dir])?;
        if rc != 0 {
            return Err(format!(
                "land: the owed ledger rows could not be committed: {}",
                out.trim()
            ));
        }
        let head = git(&["rev-parse", "HEAD"])?.1.trim().to_owned();
        Ok(match super::file_staged::file_rows(scratch, &head)? {
            None => Filing::Filed,
            Some(why) => Filing::Stopped(why),
        })
    }
}

// Whether `row` names `feature` and one of `tasks`, each at a word's end (`feature 486-x,`, `task T09)`).
fn names(row: &str, feature: &str, tasks: &[&str]) -> bool {
    let words: Vec<&str> = row
        .split_whitespace()
        .map(|w| w.trim_end_matches(|c: char| !c.is_ascii_alphanumeric()))
        .collect();
    let has =
        |key: &str, ok: &dyn Fn(&str) -> bool| words.windows(2).any(|w| w[0] == key && ok(w[1]));
    has("feature", &|f| f == feature) && has("task", &|t| tasks.contains(&t))
}

// Each file of the ledger folder `dir` with its text; none where the folder is absent.
fn texts(dir: &Path) -> Result<BTreeMap<PathBuf, String>, String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(BTreeMap::new());
    };
    let mut out = BTreeMap::new();
    for e in entries.flatten() {
        let p = e.path();
        if p.is_file() {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            out.insert(p, text);
        }
    }
    Ok(out)
}

// Of the rows the writes appended to `dir`'s files since `before`, only those naming `feature` and one of `tasks` kept - a row
// naming no earlier task (a pass traced to the feature alone, which a later hand-in's may be, or the session's block review) is
// left owed, refused as D7 says; a file the writes made that keeps none removed.
fn kept_only(
    dir: &Path,
    before: &BTreeMap<PathBuf, String>,
    feature: &str,
    tasks: &[&str],
) -> Result<(), String> {
    for (p, now) in texts(dir)? {
        let was = before.get(&p).map_or("", String::as_str);
        let added = now.strip_prefix(was).unwrap_or_default();
        let kept: String = added
            .lines()
            .filter(|l| names(l, feature, tasks))
            .map(|l| [l, "\n"].concat())
            .collect();
        let put = if was.is_empty() && kept.is_empty() {
            std::fs::remove_file(&p)
        } else {
            std::fs::write(&p, format!("{was}{kept}"))
        };
        put.map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

// A path as an argument.
fn path(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests;
