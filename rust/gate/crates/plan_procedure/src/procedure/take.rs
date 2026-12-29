// `make procedure-take F=<feature> T=<task>` (`karo-gate plan procedure-take <feature> <task>`) brings the task a close-out closes
// into the tree it runs in. The close-out (`.claude/workflows/close-out.js`) runs in the coordinator's tree, which holds
// `develop`'s work, while a hand-in lands on `staging`. Without the take, the close-out's steps would read the tree as it was
// before the conversion, and its claims bundle and `refs.json` would come out wrong. So where the tree lacks a commit carrying the
// task that `staging` holds, `staging`'s tip is taken in by `scripts/take-tip.sh`: a fast-forward, or a merge that keeps the tree's
// uncommitted edits, or a refusal naming each conflict with nothing moved. A commit carrying the task that `staging` does not hold
// is never taken: it is named, one line each, and the close-out reads it from its ref as `make procedure-close` does.
// Work set aside that a later landed hand-in superseded is not named: `scope::commits_of`, which both read, leaves it out.
//
// Exit 0: the tree holds every commit of the task that `staging` holds, taken now or before. Exit 1: no commit carries the task, or
// the take was refused, with its words. Exit 2: a usage error, or a read that failed. An exit-0 line never says `nothing taken` or
// `not taken`, because the close-out's runner, an agent, would read such words as a refusal and stop.
//
// A builder's pool tree closes out only its own conversion: the tree must be held for the conversion's close-out task, whose record
// is handed in by `make builder-done`. Nothing is merged there; a commit it lacks is refused, naming the hand-in's own command that
// brings the tree onto staging's tip. In any other tree the take is refused while a builder holds the close-out task, so no
// conversion is closed out twice.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use karo_gate_plan::plan;
use karo_records::procedure::close_out;
use karo_text::builder_pool;

use super::close::scope;

// The branch a hand-in lands on.
const STAGING: &str = "refs/heads/staging";

// `git -C root <args>`: whether it succeeded, and its output.
fn git(root: &Path, args: &[&str]) -> (bool, String) {
    karo_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args)).map_or(
        (false, String::new()),
        |o| {
            (
                o.status.success(),
                String::from_utf8_lossy(&o.stdout).trim().to_owned(),
            )
        },
    )
}

// Whether `commit` is an ancestor of `of` (or it) under `root`.
fn holds(root: &Path, of: &str, commit: &str) -> bool {
    git(root, &["merge-base", "--is-ancestor", commit, of]).0
}

// `scripts/take-tip.sh <tip>`, the tools' where `root` holds none, run in `root`: its words, or its refusal's.
fn take_tip(root: &Path, tip: &str) -> Result<String, String> {
    let script =
        karo_gate_core::program::scripts_for(root, std::env::current_exe().ok().as_deref())
            .join("take-tip.sh");
    let out = karo_os::spawn::output(Command::new(&script).arg(tip).current_dir(root))
        .map_err(|e| format!("{} did not run: {e}", script.display()))?;
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_owned();
    if out.status.success() {
        Ok(said)
    } else {
        Err(said)
    }
}

// Whether `root`, closing out the task `name` (`<feature>-<task>`) whose own close-out task is `own`, is the pool tree held for
// `own`, where nothing is merged. Refused in a pool tree held for anything else, and in any other tree while a pool tree is held
// for `own`.
fn held_here(root: &Path, name: &str, own: Option<&(String, String)>) -> Result<bool, String> {
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .1;
    let common = Path::new(&common);
    let here = real(root);
    let holder = own.and_then(|(home, t)| builder_pool::holding(common, home, t));
    if holder.as_deref().is_some_and(|t| real(t) == here) {
        return Ok(true);
    }
    if let (Some(tree), Some((home, own))) = (&holder, own) {
        return Err(format!(
            "{name} is being closed out by its own task {home} {own} in {} - nothing owed here\n",
            tree.display()
        ));
    }
    if builder_pool::read(common)
        .iter()
        .any(|t| real(&t.tree) == here)
    {
        return Err(format!(
            "{} is a builder's pool tree not held for {name}'s close-out task - make builder-brief T=<that task> F=<its feature> hands one out, or run it in its own tree: make paperwork-tree FOR=close-out-{name}, its path as the workflow's tree\n",
            root.display()
        ));
    }
    Ok(false)
}

// `karo-gate plan procedure-take <feature> <task>`: (code, what to print).
pub(super) fn run(root: &Path, words: &[String]) -> (i32, String) {
    let [feature, task] = words else {
        return (
            2,
            "usage: karo-gate plan procedure-take <feature> <task>\n".to_owned(),
        );
    };
    let dir = plan::resolve_feature(feature, root);
    let number = dir
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .and_then(|n| n.split('-').next().map(str::to_owned))
        .unwrap_or_else(|| feature.clone());
    let name = format!("{number}-{task}");
    let own = close_out::open_task(root, &number, task);
    let pooled = match held_here(root, &name, own.as_ref()) {
        Ok(p) => p,
        Err(why) => {
            return (
                1,
                format!("procedure-take: refused - nothing taken or recorded: {why}"),
            )
        }
    };
    let commits = match scope::commits_of(root, &number, task) {
        Ok(c) => c,
        Err(e) => return (2, format!("procedure-take: {e}\n")),
    };
    if commits.is_empty() {
        return (1, format!("procedure-take: refused - no commit carries {name} (a hand-in ref refs/karo/done/{name} or task/ branch, or a commit whose subject opens `{number} {task}`) - run the close-out after make builder-done\n"));
    }
    let staged = git(root, &["rev-parse", "--verify", "-q", STAGING]).1;
    let (on_staging, off): (Vec<&String>, Vec<&String>) = commits
        .iter()
        .partition(|c| !staged.is_empty() && holds(root, &staged, c));
    let lacked = on_staging
        .iter()
        .filter(|c| !holds(root, "HEAD", c))
        .count();
    if pooled && lacked > 0 {
        let (home, own) = own.unwrap_or_default();
        return (1, format!("procedure-take: refused - the held tree lacks {lacked} commit(s) of {name} that staging holds - make builder-done T={own} F={home} ONTO_STAGING=1 brings it onto staging's tip\n"));
    }
    let mut said = if lacked == 0 {
        format!(
            "procedure-take: taken already - the tree holds {name}'s {} commit(s) on staging\n",
            on_staging.len()
        )
    } else {
        match take_tip(root, &staged) {
            Ok(words) => format!(
                "procedure-take: staging's tip {} taken into the tree, {lacked} commit(s) of {name} with it ({words})\n",
                &staged[..staged.len().min(10)]
            ),
            Err(words) => {
                return (1, format!("procedure-take: refused - staging's tip {} was not taken, the tree lacking {lacked} commit(s) of {name}: {words}\n", &staged[..staged.len().min(10)]));
            }
        }
    };
    for c in off.iter().filter(|c| !holds(root, "HEAD", c)) {
        let _ = writeln!(
            said,
            "procedure-take: {} carries {name} off staging - left on its ref, which make procedure-close reads",
            &c[..c.len().min(10)]
        );
    }
    (0, said)
}

#[cfg(test)]
mod tests;
