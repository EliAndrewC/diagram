// A pull of main keeps no closed task's stale stub: `karo-gate land --pull-stubs <before>`, run by `scripts/sync-with-main.sh` after each
// pull of main and after the coordinator tree's merge of `develop`, `<before>` the clone's HEAD before that one merge. It reads HEAD's
// own merge alone, so two merges are asked one after the other, never once for both. Where the pull made a merge commit (HEAD's first
// parent is `<before>`, a second beside it), each `specs/open/features/*/plan.md` either parent changed loses the unfilled stub of each
// task that a parent holds closed in its tasks.md (and archive) and holds no section of ([`super::taken::stale_stubs`]), and the files
// are committed together in a commit of their
// own. A plan.md with uncommitted edits is left. Where nothing merged, the pull fast-forwarded or nothing is stale, nothing is done and
// nothing said.
//
// The pulls' tasks driver keeps a withdrawn box withdrawn, but a side that filed the task open still brings its stub, which the merge of
// plan.md keeps. A merge driver cannot drop it: git runs one only where both sides changed the file, and where main withdrew the task and
// left plan.md alone, git takes the clone's plan.md whole, stub and all. So this reads the merge as made, from its commit's parents. The
// result is a commit of its own and never an amended merge, since no history is rewritten. A pull that stops in conflict makes no merge
// commit and is left to whoever resolves it.

use std::path::Path;

use karo_gate_core::Reply;

use super::super::unfinished::lines;
use super::paths::feature_dir;
use super::{git, plan_file, taken};

// `land --pull-stubs <before>` in `root`: exit 0 whatever it found, since a step after a pull never fails it, with one line naming what
// it committed, or a reason on stderr where git failed.
pub fn cli(root: &Path, before: &str) -> Reply {
    match run(root, before) {
        Ok(said) => Reply {
            stdout: said.map_or_else(String::new, |s| format!("{s}\n")),
            stderr: String::new(),
            code: 0,
        },
        Err(why) => Reply {
            stdout: String::new(),
            stderr: format!("land --pull-stubs: nothing dropped - {why}\n"),
            code: 0,
        },
    }
}

fn run(root: &Path, before: &str) -> Result<Option<String>, String> {
    let rev = |r: &str| -> Result<Option<String>, String> {
        let (rc, out) = git(
            root,
            &["rev-parse", "-q", "--verify", &format!("{r}^{{commit}}")],
        )?;
        Ok((rc == 0).then(|| out.trim().to_owned()))
    };
    let (Some(ours), Some(theirs)) = (rev("HEAD^1")?, rev("HEAD^2")?) else {
        return Ok(None);
    };
    if rev(before)?.as_deref() != Some(ours.as_str()) {
        return Ok(None);
    }
    let changed = |p: &str| -> Result<Vec<String>, String> {
        Ok(lines(
            &git(root, &["diff", "--no-renames", "--name-only", p, "HEAD"])?.1,
        ))
    };
    let mut paths: Vec<String> = changed(&ours)?;
    paths.extend(changed(&theirs)?);
    // plan.md, or a rolled-over part of it, each read by itself on each side
    paths.retain(|p| plan_file(p));
    paths.sort();
    paths.dedup();
    let show = |r: &str, p: &str| -> Result<String, String> {
        let (rc, out) = git(root, &["show", &format!("{r}:{p}")])?;
        Ok(if rc == 0 { out } else { String::new() })
    };
    let (mut done, mut said) = (Vec::new(), Vec::new());
    for path in &paths {
        // the clone's own uncommitted edit of it (take-tip's kept work) is never touched
        if git(root, &["diff", "--quiet", "HEAD", "--", path])?.0 != 0 {
            continue;
        }
        // the feature's directory, whose file or whose part's it is
        let dir = feature_dir(path);
        let dir = dir.as_str();
        let side = |r: &str| -> Result<(String, String), String> {
            Ok((show(r, path)?, taken::held_at(root, r, dir)))
        };
        let ((op, ot), (tp, tt)) = (side(&ours)?, side(&theirs)?);
        let (kept, ids) = taken::stale_stubs(&show("HEAD", path)?, &[(&op, &ot), (&tp, &tt)]);
        if ids.is_empty() {
            continue;
        }
        std::fs::write(root.join(path), kept).map_err(super::super::io)?;
        said.push(format!("{path} ({})", ids.join(", ")));
        done.push(path.as_str());
    }
    if done.is_empty() {
        return Ok(None);
    }
    let msg = format!(
        "468 T74: the pull's stale stubs of closed tasks dropped - {}",
        said.join("; ")
    );
    let mut args = vec!["commit", "-q", "--no-verify", "-m", &msg, "--"];
    args.extend(&done);
    let (rc, out) = git(root, &args)?;
    if rc != 0 {
        return Err(format!("the commit failed: {}", lines(&out).join(" | ")));
    }
    Ok(Some(format!("sync-with-main: {msg}")))
}

#[cfg(test)]
mod tests;
