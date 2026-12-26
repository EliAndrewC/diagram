// The conflict a hand-in would stop on, refused before a builder compiles (exit [`CONFLICT`]): `l7r-gate meets-staging refuse|compile`,
// which `scripts/gates/meets-staging.sh` asks for `make builder-checks` (`refuse`) and for `make rust-test` and `make crate-checks`
// (`compile`). A builder who met it at the hand-in had tested its work already, and tested it again after. `compile` lets one case by,
// in one line: a conflict the tree is resolving already, whose resolution is to be tested though `staging` has moved again meanwhile.
//
// A CONFLICT IN DOCUMENTS ALONE REFUSES NOTHING (S2034): it is told in one line and the make goes on, since a hand-in asks no compile
// after one is resolved (`confirmed.rs`). The refusal cost what it was to spare: it sent the tree onto `staging`'s tip before its compile,
// whose libraries the shared compiler cache does not hold until promotion or another tree has compiled them.
//
// The question is the hand-in's own: the tree's work, uncommitted edits and new files with it, taken from the base `since_base.rs`
// folds to, applied onto `staging`'s tip by the carry's rules (`carry/foresee.rs`). A path a rule resolves is no conflict. Nothing in
// the tree moves: the work is a commit no ref names, written through an index of its own.
//
// Only a path that both the work and `staging` changed can conflict, so those are found first, from git's record of each file's time and
// size (`foreseen/touched.rs`), and they alone are read, with what their rules read beside them. With none there is no question.
//
// Asked only of a tree a builder holds and hands in onto `staging`. The lane's, the correctness tier's and the coordinator's trees hold no
// task, and a batch's fix-up and an integrate repair do not go onto the tip this way (`onto_staging::refused`).

use std::collections::HashSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

mod touched;

use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::{self, Found, Words};
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::{self, Base};

use super::super::branches::{self, short, STAGING};
use super::super::carry::foresee;
use super::super::unfinished::{git_apart, lines};
use super::{
    base, based, common_of, confirmed, git, kept_work, must, onto_staging, said, scratch_ref,
    since_base, staging,
};

// The exit where the work conflicts, apart from a usage error's and a failure's: only this one stops the checks.
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused
pub const CONFLICT: i32 = 3;

// The files named, the rest counted.
// PROCESS: GUESS
const SHOWN: usize = 5;

// The files named to one `git diff`, which holds each name against each file of the index: past these it is asked of the whole tree.
// PROCESS: GUESS
const NAMED: usize = 200;

const USAGE: &str =
    "usage: l7r-gate meets-staging refuse|compile   (scripts/gates/meets-staging.sh asks it)\n";

// The file each step of the ask is written to as it begins, `<seconds since 1970> <step>`: the script that asks ends an ask past its time
// and says from it what the time went to. None where it is not named.
#[derive(Default)]
pub(super) struct Steps(pub(super) Option<PathBuf>);

impl Steps {
    // The variable `scripts/gates/meets-staging.sh` names the file in.
    const VAR: &str = "L7R_MEETS_STEPS";

    fn begin(&self, step: &str) {
        let Some(at) = &self.0 else { return };
        let now = UNIX_EPOCH.elapsed().unwrap_or_default().as_secs_f64();
        let file = std::fs::File::options().append(true).open(at);
        let _ = file.and_then(|mut f| writeln!(f, "{now:.3} {step}"));
    }
}

// The conflict of one tree's work with `staging`.
struct Met {
    found: Found,
    tip: String,
    // Each as `<path> (<why>)`.
    files: Vec<String>,
    // Whether the tree holds a conflict of its own already, left by a hand-in and not brought to its end.
    resolving: bool,
}

pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let steps = Steps(std::env::var_os(Steps::VAR).map(PathBuf::from));
    cli_at(args, cwd, &base, &steps)
}

impl Met {
    // The files' paths, without why each conflicts.
    fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.iter().filter_map(|f| f.split(" (").next())
    }
}

// [`cli`], the knob `hand-in-base` read by `knob`, its steps written by `steps`.
pub(super) fn cli_at(
    args: &[String],
    cwd: &Path,
    knob: &dyn Fn(&Path) -> Result<Base, String>,
    steps: &Steps,
) -> Reply {
    let refuse = match args {
        [form] if form == "refuse" => true,
        [form] if form == "compile" => false,
        _ => return said(USAGE.to_owned(), 2),
    };
    match met(cwd, knob, steps) {
        Ok(None) => said(String::new(), 0),
        // PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.documents_told
        Ok(Some(met)) if met.paths().all(confirmed::document) => said(documents(&met), 0),
        // PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.resolution_tested
        Ok(Some(met)) if met.resolving && !refuse => said(notice(&met), 0),
        Ok(Some(met)) => said(refusal(&met), CONFLICT),
        // PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.unaskable_goes_on
        Err(why) => said(format!("meets-staging: not asked whether this work conflicts with staging, the checks go on: {}\n", lines(&why).join(" | ")), 0),
    }
}

fn met(
    cwd: &Path,
    knob: &dyn Fn(&Path) -> Result<Base, String>,
    steps: &Steps,
) -> Result<Option<Met>, String> {
    steps.begin("the tree's hold and base");
    let top = l7r_gate_task_base::place::repo_root(cwd);
    let held = |t: &builder_pool::Tree| !t.free() && t.tree == top;
    let common = common_of(cwd)?;
    // PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.handed_in_trees_asked
    let Some(hold) = builder_pool::read(&common).into_iter().find(held) else {
        return Ok(None);
    };
    if based::from_start(builder_pool::started(&common, &top), knob(&top)?) != Base::Staged {
        return Ok(None);
    }
    let tip = branches::tip(&top, STAGING)?.ok_or(format!("{STAGING} does not exist"))?;
    let head = must(&top, &["rev-parse", "HEAD"])?;
    // asked last, and once, where it can be: it reads the pool's log and every task's ref
    let args = [hold.tasks.join(","), hold.feature.clone()];
    let found = || {
        steps.begin("the pool's log and the tasks' refs");
        builder_done::found(&args, &top, Words::plain("asked before the checks", ""))
            .map_err(|no| no.stderr)
    };
    let onto = ["merge-base", "--is-ancestor", &head, &tip];
    let mut asked = None;
    let from = if git(&top, &onto)?.0 == 0 {
        // nothing is folded: `staging` holds every commit of the tree
        head
    } else {
        let to = since_base::folds_to(asked.insert(found()?), &top)?;
        to.map_or(head, |(_, to)| to)
    };
    steps.begin("what the work and staging each changed");
    let Some(changed) = both_changed(&top, &from, &tip)? else {
        return Ok(None);
    };
    steps.begin("the work written as a commit");
    let dir = TempDir::new("l7r-meets-staging");
    let index = dir.path().join("index");
    let paths = written(&top, changed)?;
    let work = kept_work::snapshot_of(&top, &index, &from, &paths)?;
    let commit = ["commit-tree", &work, "-p", &from, "-m", "asked of staging"];
    let sha = must(&top, &commit)?;
    steps.begin("the merge and the rules of its conflicts");
    // PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
    let files = foresee::stops(&top, &sha, &tip)?;
    if files.is_empty() {
        return Ok(None);
    }
    let standing = |t: &String| {
        let at = scratch_ref(&hold.feature, t);
        Ok::<_, String>(git(&top, &["rev-parse", "-q", "--verify", &at])?.0 == 0)
    };
    let resolving = hold.tasks.first().map_or(Ok(false), standing)?;
    let found = asked.map_or_else(found, Ok)?;
    Ok(onto_staging::refused(&found).is_none().then_some(Met {
        found,
        tip,
        files,
        resolving,
    }))
}

// What one ask read of the work and of `staging`.
struct Changed {
    // the paths both changed
    both: Vec<String>,
    // every path the index holds otherwise than the work's base, with git's letter for how
    staged: Vec<(char, String)>,
    held: touched::Held,
}

// The paths of the work that the merge is asked with: those both sides changed, and what their rules read beside them. A file the work
// deleted may stand elsewhere under another name, which git finds among all that came and all that went, so then those are written too.
// A file the work only edited, and `staging` did not, meets nothing and is left out: on a move of many files, a fifth to a half of them (S1924).
fn written(top: &Path, changed: Changed) -> Result<Vec<String>, String> {
    let Changed { both, staged, held } = changed;
    let mut places: Vec<String> = both.iter().flat_map(|p| foresee::beside(p)).collect();
    places.sort();
    places.dedup();
    let mut paths = touched::below(top, &staged, &held, &places)?;
    if both.iter().any(|p| !stands(top, p)) {
        let moved = staged.into_iter().filter(|(how, _)| *how != 'M');
        paths.extend(moved.map(|(_, path)| path));
        paths.extend(staging::come_or_gone(top)?);
    }
    paths.extend(both);
    paths.sort();
    paths.dedup();
    Ok(paths)
}

// The paths that both the work since `from`, uncommitted edits and new files with it, and `staging`'s `tip` changed, but for a file of
// git's union merge that both edited: its rule keeps both sides' lines and never stops a hand-in (`carry/ledger.rs`). Reading and
// merging one of many megabytes, `research/source-attempts.jsonl`, took an ask past its limit. None where there is no such path.
fn both_changed(top: &Path, from: &str, tip: &str) -> Result<Option<Changed>, String> {
    let changed = |format: &str, revs: &[&str]| {
        let args = ["diff", "--no-renames", "-z", format];
        let (rc, out, err) = git_apart(top, &[&args[..], revs].concat())?;
        if rc == 0 {
            Ok(out)
        } else {
            Err(format!("git diff said: {}", lines(&err).join(" | ")))
        }
    };
    let theirs = changed("--name-status", &[from, tip])?;
    let theirs: Vec<&str> = theirs.split_terminator('\0').collect();
    if theirs.is_empty() {
        return Ok(None);
    }
    // the index against `from` reads no file of the tree; then only what `staging` changed is looked at on disk
    let staged = changed("--name-status", &["--cached", from])?;
    let staged: Vec<&str> = staged.split_terminator('\0').collect();
    let mut mine: HashSet<&str> = staged.chunks_exact(2).map(|row| row[1]).collect();
    let named: HashSet<&str> = theirs.chunks_exact(2).map(|row| row[1]).collect();
    let held = touched::Held::of(top)?;
    let touched = held.touched(top, &held.records(&|p| named.contains(p)));
    // a time alone may have moved, which git settles by reading: of these files where they are few
    let named = touched::literal(&touched);
    let mut args = vec![from];
    if touched.len() <= NAMED {
        args.push("--");
        args.extend(named.iter().map(String::as_str));
    }
    let edited = if touched.is_empty() {
        String::new()
    } else {
        changed("--name-only", &args)?
    };
    mine.extend(edited.split_terminator('\0'));
    // git's diff of a tree names no new file, so one that `staging` added is looked for on disk
    let met = |row: &&[&str]| mine.contains(row[1]) || (row[0] == "A" && stands(top, row[1]));
    let both: Vec<&[&str]> = theirs.chunks_exact(2).filter(met).collect();
    let edited = both
        .iter()
        .filter(|row| row[0] == "M" && stands(top, row[1]));
    let edited: Vec<String> = edited.map(|row| row[1].to_owned()).collect();
    let union = foresee::unions(top, &edited.iter().collect::<Vec<_>>())?;
    let both = both.iter().map(|row| row[1].to_owned());
    let both: Vec<String> = both.filter(|p| !union.contains(p)).collect();
    let how = |row: &[&str]| (row[0].chars().next().unwrap_or('M'), row[1].to_owned());
    let staged = staged.chunks_exact(2).map(how).collect();
    Ok((!both.is_empty()).then_some(Changed { both, staged, held }))
}

fn stands(top: &Path, path: &str) -> bool {
    top.join(path).symlink_metadata().is_ok()
}

fn refusal(met: &Met) -> String {
    let shown = met.files.iter().take(SHOWN);
    let mut list: String = shown.map(|f| format!("  {f}\n")).collect();
    if met.files.len() > SHOWN {
        list += &format!("  and {} more\n", met.files.len() - SHOWN);
    }
    format!(
        "meets-staging: refused before compiling - this work conflicts with staging's tip {} and its hand-in would stop on it:\n{list}Run: {}\nIt brings the work onto that tip uncommitted and leaves the conflicts in the tree. Resolve them, `git add` those paths, run it again until it says the work stands on that tip, then run the same make again.\nTo compile first all the same: STAGING_CONFLICT_OK=\"<reason, two words or more>\" on that make.\n",
        short(&met.tip),
        onto_staging::command(&met.found)
    )
}

fn documents(met: &Met) -> String {
    let paths: Vec<&str> = met.paths().take(SHOWN).collect();
    let more = match met.files.len() - paths.len() {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    format!("meets-staging: note - the hand-in will stop on a conflict with staging's tip {} in documents alone: {}{more}; this run goes on, since resolving it there asks for no compile\n", short(&met.tip), paths.join(", "))
}

fn notice(met: &Met) -> String {
    let paths: Vec<&str> = met.paths().collect();
    format!("meets-staging: note - staging moved to {} while this tree resolves a conflict, and the work meets it in {}; this run goes on, and make builder-checks will refuse until that is resolved too ({})\n", short(&met.tip), paths.join(", "), onto_staging::command(&met.found))
}

#[cfg(test)]
mod tests;
