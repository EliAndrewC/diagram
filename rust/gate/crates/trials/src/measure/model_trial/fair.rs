// What a recorded run read beside its prompt and its commit, taken into the case so that nothing is done by hand (S2614): the change
// that stood uncommitted in its tree, the task's section as its bundle holds it, and a built gate.
// PROCESS: `CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial`

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::case::must_git;
use super::{at, REFLOG};

// What heads a task's section in a plan review's frozen `blocks.md`.
const HEADS: &str = "<!-- block \"the section of ";

// Where a commit writes how its task came out: the review ledger, the histories of the decisions, and the task files. A replayed check
// given them could read its own answer.
fn tells_the_outcome(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with(".tooling/")
        || path.starts_with("specs/")
        || (path.starts_with("docs/process/") && name.starts_with("history"))
}

// The commit that holds what stood uncommitted in `tree` at `started`: the first move its HEAD made after that moment, where it lands
// on a commit of `base`'s own. A tree that was reset or switched first had none, or lost it.
pub fn change_after(tree: &Path, base: &str, started: &str) -> Option<String> {
    let when = at(started);
    let log = must_git(
        tree,
        &["log", "-g", "--date=unix", "--format=%H %gd", "HEAD"],
    )
    .ok()?;
    let after = |line: &&str| {
        let seconds = REFLOG.captures(line).ok().flatten();
        seconds.is_some_and(|c| c[1].parse::<f64>().is_ok_and(|s| s > when))
    };
    // newest first, so the last of those after the start is the first move made
    let sha = log.lines().take_while(after).last()?.split(' ').next()?;
    let parent = must_git(tree, &["rev-parse", &format!("{sha}^")]).ok()?;
    (parent == base).then(|| sha.to_owned())
}

// `change`'s own diff put into the case's checkout, which stands at `base`, and left uncommitted, less what tells the outcome. `base`
// need not be its parent: it goes on where it merges cleanly. Answers the paths left out.
pub fn apply(tree: &Path, base: &str, change: &str) -> Result<Vec<String>, String> {
    let from = format!("{change}^");
    let listed = must_git(
        tree,
        &["diff", "--name-status", "--no-renames", &from, change],
    )?;
    let left: Vec<(&str, &str)> = listed
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, path)| tells_the_outcome(path))
        .collect();
    // a conflict in what is left out is no matter, so the merge is judged by what remains unmerged
    let (merged, _) = crate::cohort::git(tree, &["cherry-pick", "--no-commit", change]);
    let unmerged = must_git(tree, &["diff", "--name-only", "--diff-filter=U"])?;
    let clean = unmerged.lines().all(tells_the_outcome) && (merged || !unmerged.is_empty());
    for (status, path) in left.iter().filter(|_| clean) {
        // a file the commit added, which `base` does not hold either, is taken away
        if must_git(tree, &["checkout", "-q", base, "--", path]).is_err() {
            must_git(tree, &["rm", "-q", "-f", "--", path])
                .map_err(|e| format!("{status}: {e}"))?;
        }
    }
    if !clean {
        must_git(tree, &["reset", "-q", "--hard", base])?;
        return Err(format!(
            "{change} does not go onto {base}, which the run read"
        ));
    }
    must_git(tree, &["reset", "-q", base])?;
    Ok(left.into_iter().map(|(_, path)| path.to_owned()).collect())
}

// Each task's section that a frozen bundle holds, as the recorded run was given it.
fn judged_sections(inputs: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for bundle in super::children(inputs) {
        let text = std::fs::read_to_string(bundle.join("blocks.md")).unwrap_or_default();
        for block in text.split(HEADS).skip(1) {
            let Some((head, body)) = block.split_once('\n') else {
                continue;
            };
            let id = head.split('"').next().unwrap_or("").to_owned();
            let body = body.split("<!-- block ").next().unwrap_or(body);
            found.push((id, body.to_owned()));
        }
    }
    found
}

// Writes each judged section into its task's own file in the case's checkout, under the file's header, which is where a replayed agent
// looks for it. Answers the tasks written; a section of a feature's `plan.md` has no file of its own and is read in the bundle alone.
pub fn place_sections(tree: &Path, inputs: &Path) -> Result<String, String> {
    let mut placed = String::new();
    for (id, body) in judged_sections(inputs) {
        for feature in super::children(&tree.join("specs/open")) {
            let file = feature.join(format!("{id}.md"));
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let header = text
                .strip_prefix("---\n")
                .and_then(|rest| rest.find("\n---\n"))
                .map_or("", |end| &text[..end + 9]);
            std::fs::write(&file, format!("{header}\n{body}")).map_err(crate::measure::text_err)?;
            let _ = write!(placed, " {id}");
        }
    }
    Ok(placed)
}

// The gate of a case, `<out>/bin/karo-gate`.
pub fn gate_of(out: &Path) -> PathBuf {
    out.join("bin/karo-gate")
}

// Develop's good build of the gate under `tools`, put into the case (a link where one file system holds both, since the build is some
// 90 MB), so that a replayed agent's `make` compiles none. False where there is no good build.
pub fn hand_gate(tools: &Path, out: &Path) -> bool {
    let (good, mine) = (tools.join("good"), gate_of(out));
    if mine.is_file() {
        return true;
    }
    let _ = std::fs::create_dir_all(out.join("bin"));
    let take = |name: &str| {
        let (from, to) = (good.join(name), out.join("bin").join(name));
        std::fs::hard_link(&from, &to).is_ok() || std::fs::copy(&from, &to).is_ok()
    };
    let _ = take("karo-gate.build.json");
    take("karo-gate")
}
