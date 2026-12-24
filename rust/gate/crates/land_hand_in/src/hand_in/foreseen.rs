// The conflict a hand-in would stop on, told before a builder compiles: `l7r-gate meets-staging refuse|tell`, which
// `scripts/gates/meets-staging.sh` asks for `make builder-checks` (`refuse`, exit [`CONFLICT`]) and for `make rust-test` and
// `make crate-checks` (`tell`, one line). A builder who met it at the hand-in had tested its work already, and tested it again after.
//
// The question is the hand-in's own: the tree's work, uncommitted edits and new files with it, taken from the base `since_base.rs`
// folds to, applied onto `staging`'s tip by the carry's rules (`carry/foresee.rs`). A path a rule resolves is no conflict. Nothing in
// the tree moves: the work is a commit no ref names, written through an index of its own.
//
// Asked only of a tree a builder holds and hands in onto `staging`. The lane's, the correctness tier's and the coordinator's trees hold no
// task, and a build half, a batch's fix-up and an integrate repair do not go onto the tip this way (`onto_staging::refused`).

use std::path::Path;
use std::process::Command;

use l7r_base::builder_pool::{self, Base};
use l7r_base::spawn;
use l7r_base::tempdir::TempDir;
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::{self, Found, Words};

use super::super::branches::{self, short, STAGING};
use super::super::carry::foresee;
use super::super::unfinished::lines;
use super::{base, based, common_of, git, kept_work, must, onto_staging, said, since_base};

// The exit of `refuse` where the work conflicts, apart from a usage error's and a failure's: only this one stops the checks.
// PROCESS: NONE
pub const CONFLICT: i32 = 3;

// The files named, the rest counted.
// PROCESS: GUESS
const SHOWN: usize = 5;

const USAGE: &str =
    "usage: l7r-gate meets-staging refuse|tell   (scripts/gates/meets-staging.sh asks it)\n";

// The conflict of one tree's work with `staging`.
struct Met {
    found: Found,
    tip: String,
    // Each as `<path> (<why>)`.
    files: Vec<String>,
}

pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_at(args, cwd, &base)
}

// [`cli`], the knob `hand-in-base` read by `knob`.
pub(super) fn cli_at(
    args: &[String],
    cwd: &Path,
    knob: &dyn Fn(&Path) -> Result<Base, String>,
) -> Reply {
    let refuse = match args {
        [form] if form == "refuse" => true,
        [form] if form == "tell" => false,
        _ => return said(USAGE.to_owned(), 2),
    };
    match met(cwd, knob) {
        Ok(None) => said(String::new(), 0),
        Ok(Some(met)) if refuse => said(refusal(&met), CONFLICT),
        Ok(Some(met)) => said(notice(&met), 0),
        Err(why) => said(format!("meets-staging: not asked whether this work conflicts with staging, the checks go on: {}\n", lines(&why).join(" | ")), 0),
    }
}

fn met(cwd: &Path, knob: &dyn Fn(&Path) -> Result<Base, String>) -> Result<Option<Met>, String> {
    let top = l7r_gate_task_base::place::repo_root(cwd);
    let held = |t: &builder_pool::Tree| !t.free() && t.tree == top;
    let common = common_of(cwd)?;
    let Some(hold) = builder_pool::read(&common).into_iter().find(held) else {
        return Ok(None);
    };
    if based::from_start(builder_pool::started(&common, &top), knob(&top)?) != Base::Staged {
        return Ok(None);
    }
    let tip = branches::tip(&top, STAGING)?.ok_or(format!("{STAGING} does not exist"))?;
    let head = must(&top, &["rev-parse", "HEAD"])?;
    // asked last where it can be: it reads the pool's whole log
    let args = [hold.tasks.join(","), hold.feature];
    let found = || {
        builder_done::found(&args, &top, Words::plain("asked before the checks", ""))
            .map_err(|no| no.stderr)
    };
    let onto = ["merge-base", "--is-ancestor", &head, &tip];
    let from = if git(&top, &onto)?.0 == 0 {
        // nothing is folded: `staging` holds every commit of the tree
        if apart(&top, &head, &tip)? {
            return Ok(None);
        }
        head
    } else {
        since_base::folds_to(&found()?, &top, Base::Staged)?.map_or(head, |(_, to)| to)
    };
    let index = TempDir::new("l7r-meets-staging");
    let work = kept_work::snapshot_by(&top, &index.path().join("index"))?;
    let commit = ["commit-tree", &work, "-p", &from, "-m", "asked of staging"];
    let sha = must(&top, &commit)?;
    let files = foresee::stops(&top, &sha, &tip)?;
    if files.is_empty() {
        return Ok(None);
    }
    let found = found()?;
    Ok(onto_staging::refused(&found)
        .is_none()
        .then_some(Met { found, tip, files }))
}

// Whether the uncommitted work leaves each file `staging` changed since `head` as `head` holds it: then nothing can conflict. Those files
// alone are read, since git's own reading of the whole tree takes seconds on a loaded machine.
fn apart(top: &Path, head: &str, tip: &str) -> Result<bool, String> {
    let theirs = ["diff", "--raw", "--no-abbrev", "--no-renames", head, tip];
    let theirs = must(top, &theirs)?;
    // `:<mode> <mode> <head's blob> <tip's blob> <status>\t<path>`, the blob all zeros where `head` has no such file
    let held = |l: &str| {
        Some((
            l.split(' ').nth(2)?.to_owned(),
            l.split_once('\t')?.1.to_owned(),
        ))
    };
    let (new, old): (Vec<_>, Vec<_>) = theirs
        .lines()
        .filter_map(held)
        .partition(|(blob, _)| blob.bytes().all(|b| b == b'0'));
    if new.iter().any(|(_, path)| top.join(path).exists()) {
        return Ok(false);
    }
    let (blobs, paths): (Vec<_>, Vec<_>) = old.into_iter().unzip();
    let mut hash = Command::new("git");
    hash.arg("-C")
        .arg(top)
        .args(["hash-object", "--stdin-paths"]);
    // a file gone from the tree fails it, and is a change
    let now = spawn::fed(&mut hash, paths.join("\n")).map_err(|e| format!("git: {e}"))?;
    Ok(now.status.success() && String::from_utf8_lossy(&now.stdout).lines().eq(blobs))
}

fn refusal(met: &Met) -> String {
    let shown = met.files.iter().take(SHOWN);
    let mut list: String = shown.map(|f| format!("  {f}\n")).collect();
    if met.files.len() > SHOWN {
        list += &format!("  and {} more\n", met.files.len() - SHOWN);
    }
    format!(
        "meets-staging: refused before compiling - this work conflicts with staging's tip {} and its hand-in would stop on it:\n{list}Run: {}\nIt brings the work onto that tip uncommitted and leaves the conflicts in the tree. Resolve them, `git add` those paths, run it again until it says the work stands on that tip, then run make builder-checks again.\nTo compile first all the same: STAGING_CONFLICT_OK=\"<reason, two words or more>\" on make builder-checks.\n",
        short(&met.tip),
        onto_staging::command(&met.found)
    )
}

fn notice(met: &Met) -> String {
    let paths: Vec<&str> = met
        .files
        .iter()
        .filter_map(|f| f.split(" (").next())
        .collect();
    format!("meets-staging: note - this work conflicts with staging's tip {} in {}; make builder-checks will refuse until it is resolved ({})\n", short(&met.tip), paths.join(", "), onto_staging::command(&met.found))
}

#[cfg(test)]
mod tests;
