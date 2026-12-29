// `karo-gate check process-idents [--owed | --delta | --prune | --seed | --view | --cite IDENT | --cite-all | --refs IDENT |
// --refresh-work BASE | --history-gaps IDENT | --fold-untested IDENT | --rule "IDENT[.rule] ..." | --of IDENT | --of-whole IDENT] [ROOT]`: the process decisions'
// idents, their directories and every citation of them.
//
// A process decision has a stable name, an ident, and a directory of predictable files under `docs/process/<IDENT>/`; code cites
// the name. This check says when a citation is dangling, a directory is incomplete or its `ident.json` malformed, and when a
// decision is due to be measured again. The whole convention is `docs/process/process-idents.md`. It runs in `make quick` and the
// push's table, and a run is recorded by `usage_log` under `USAGE_LOG_TOOL`.
//
// What is read:
//
// - each directory of `docs/process/` whose name is of an ident's form (`ident.rs`); one of another name holding an `ident.json` is
//   refused, and any other is no ident;
// - every citation under `CITED` (`cite.rs`);
// - every tooling setting (`settings.rs`): it cites, or stands in the baseline, which `--prune` shrinks and `--seed` writes where
//   none exists, and an ident's value matches the setting its `at` names;
// - the format standards, each a named rule of `docs/process/process-format.md`: the checked ones refused (`format.rs`), the judged
//   ones bundled for the `process-format` agent by `--format-owed` and `--format-bundle` (`review.rs`);
// - the ticked task lines marked `changes <IDENT>.<rule>`, refused where the ident's history.md does not name their task
//   (`capture.rs`);
// - what is owed (`owed.rs`), which is listed and never refused: a `date` or `landings` trigger due and each citer of a retired
//   ident on every run, and with `--owed` (`make process-owed`) each `figure` trigger's make target run and read, and each `event`
//   trigger named, never due.
//
// Under `--delta`, or where a base is named, a change under `specs/` alone is judged without reading the tree's citations and
// settings (`specs_alone.rs`). The delta form also refuses a changed exit's bare citation of its decision, and the hand-in asks
// which rule it changes (`exits.rs`).
//
// `--of` and `--of-whole` ask it of the one ident a close-out writes, any other task's problem passed over (`of_ident.rs`).
//
// The other modes print or write, and judge nothing. `--view` (`make guards`) prints what is enforced, each citing file with its
// idents and what each `ident.json` gives (`view.rs`). `--refs <IDENT>` (`make process-refs`) writes one ident's generated
// `refs.json` - its citers, the files naming it and what its own files name - and that of each other ident its references move; the
// check refuses one missing or stale for a new-layout ident (`refs.rs`). `--refresh-work BASE` writes those a hand-in's work moves
// ([`refresh_since`]).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use super::Outcome;

mod capture;
mod checklist;
mod cite;
pub mod criteria;
mod exits;
mod expand;
mod finished;
mod foretold;
mod format;
pub(in crate::checks) mod history;
mod history_gaps;
mod ident;
mod landed;
mod later;
pub mod looks;
mod measurement;
mod named;
mod of_ident;
mod owed;
mod own_rules;
mod past_cases;
mod refs;
mod replaced;
mod review;
mod rewrite;
mod rules;
mod settings;
mod specs_alone;
mod streamed;
mod summary;
mod tested;
mod untested;
mod view;

pub use exits::owed as exits_owed;
pub use finished::owed as finished_owed;
pub use landed::landed;
pub use untested::merged as merge_ident_json;

pub const USAGE_LOG_TOOL: &str = "check-process-idents";
// Where the idents' directories live, beside the coverage ledger's files.
pub const DIR: &str = "docs/process";

#[cfg(test)]
thread_local! {
    // The tree-wide git calls a run asked - each `git grep` of the whole tree and each `git log origin/main` - counted for the
    // tests that pin how often a run asks them, since a grep for each list of each new-layout ident makes the run's cost grow with
    // the idents.
    static ASKED: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

// One tree-wide git call counted (tests alone).
#[cfg(test)]
fn asked(what: &'static str) {
    ASKED.with(|a| a.borrow_mut().push(what));
}

// What the check found.
pub struct Verdict {
    // Each refusal, its place and its fix.
    pub problems: Vec<String>,
    // Each thing owed: a trigger due, a retired ident's citer.
    pub owed: Vec<String>,
    // Whether what is owed was read at all: a change under `specs/` alone reads none of it (`specs_alone.rs`).
    pub owed_read: bool,
    // Each event trigger, named under `--owed` alone: never due by any tool.
    pub events: Vec<String>,
    // The idents', citations' and files' counts.
    pub summary: String,
    // Each new-layout ident whose `refs.json` is not the text its generator would write now, a list no problem compares included.
    pub unwritten: Vec<String>,
}

// How much of the tree the judge reads.
#[derive(Clone, Copy)]
enum Reach<'a> {
    Tree,
    // what one ident's close-out asks between its rounds (`of_ident.rs`)
    One(&'a of_ident::Only<'a>),
    // what these files' change can move (`refs.rs`'s `Scan::read`), the second the idents it can
    Change(&'a [String], &'a refs::Moves),
}

// A figure trigger's reader: a make target's output, none where it did not run clean.
pub type Figure<'a> = &'a dyn Fn(&str) -> Option<String>;

// `make process-refs IDENT=`'s write, for a tool that adds files to an ident's directory (the decision quiz): its `refs.json` lists
// what the ident's own files name, so it is written again after them; an old-layout ident exits 2 and is left as it stands.
pub(crate) fn write_refs(root: &Path, name: &str) -> Outcome {
    refs::run(root, name)
}

// The `refs.json` of each new-layout ident `changed` (paths from the tree's top) touches, and of each ident a written one moves in
// turn, written again where it differs, from the whole tree. The files written. Which idents: `refs/refresh.rs`.
fn refresh_work(root: &Path, changed: &[String]) -> Result<Vec<String>, String> {
    refs::refresh(root, changed)
}

// Whether a new-layout ident is touched both by a hand-in's `work` and by `moved`, what its base gained since its lists were
// written (`refs/refresh.rs`'s `shared`): where none is, the lists written stand.
#[must_use]
pub fn refs_shared(root: &Path, work: &Change, moved: &Change) -> bool {
    refs::shared(root, work, moved)
}

// The sources that say what a list holds and which change touches one, from the tree's top, one ending in `/` a whole directory. A
// hand-in whose work changes one has its lists written by the tree's own build, from the whole tree ([`refreshed_since`]). `tested.rs`,
// which `refs/` reads too, tells only what a builder's check judges and no list.
pub const WRITER: [&str; 8] = [
    "rust/gate/crates/process_claims/src/process/cite.rs",
    "rust/gate/crates/process_checks/src/checks/decision_quiz/bundles.rs",
    "rust/gate/crates/process_checks/src/checks/process_coverage/ledger.rs",
    "rust/gate/crates/process_checks/src/checks/process_idents.rs",
    "rust/gate/crates/process_checks/src/checks/process_idents/cite.rs",
    "rust/gate/crates/process_checks/src/checks/process_idents/refs.rs",
    "rust/gate/crates/process_checks/src/checks/process_idents/refs/",
    "rust/gate/crates/process_checks/src/checks/process_idents/rules.rs",
];

// What `--refresh-work` says of each `refs.json` it wrote, one a line, the path after it.
pub const WRITTEN: &str = "check-process-idents: written: ";

// The lists of each ident that `root`'s change against `base` touches written again - its uncommitted work and its untracked files, the
// tree being the commit to come, a hand-in's, or the commit filed, with no draft in it - and the files written. `land_filing` asks it in
// process, and it reads the base's lists and the changed files, never the whole tree (`refs/kept.rs`).
//
// # Errors
// A base git cannot read, or a `refs.json` that could not be written.
pub fn refresh_since(root: &Path, base: &str) -> Result<Vec<String>, String> {
    // the untracked files read once for every reader below: each has read before the first list is written
    karo_base::untracked::held(|| refresh_changed(root, base, &changed_since(root, base)?))
}

// [`refresh_since`] for a caller that has asked `change`, [`changed_since`]'s answer, already.
//
// # Errors
// A `refs.json` that could not be written.
pub fn refresh_changed(root: &Path, base: &str, change: &Change) -> Result<Vec<String>, String> {
    refs::since(root, base, &change.0, &change.1)
}

// Whether `root`'s change against `base`, its untracked files too, touches any new-layout ident, so that [`refresh_since`] could write.
//
// # Errors
// A base git cannot read.
pub fn refs_reached(root: &Path, base: &str) -> Result<bool, String> {
    karo_base::untracked::held(|| {
        let (changed, placed) = changed_since(root, base)?;
        Ok(refs::reached(root, &changed, &placed))
    })
}

// The paths a change holds, and those of them it added or deleted.
pub type Change = (Vec<String>, Vec<String>);

// The paths `root` changes against `base`, a renamed file's two among them, and its untracked files.
//
// # Errors
// A base git cannot read.
pub fn changed_since(root: &Path, base: &str) -> Result<Change, String> {
    let since = karo_base::untracked::since(root, base);
    let sides: Vec<&str> = since.iter().map(String::as_str).collect();
    let (mut changed, mut placed) = changed_between(root, &sides)?;
    let new = karo_base::untracked::files(root).ok_or("git could not list the untracked files")?;
    // a diff against a tree read whole names the new files itself
    if since.len() == 1 {
        changed.extend(new.iter().cloned());
        placed.extend(new);
    }
    Ok((changed, placed))
}

// What differs between two commits, or between one and the work tree's tracked files.
//
// # Errors
// A commit git cannot read.
pub fn changed_between(root: &Path, commits: &[&str]) -> Result<Change, String> {
    let ask = ["diff", "-z", "--name-status", "--no-renames"];
    let diff = git_said(root, &[&ask, commits].concat())?;
    let (mut changed, mut placed) = (Vec::new(), Vec::new());
    let mut words = diff.split('\0');
    while let (Some(status), Some(path)) = (words.next(), words.next()) {
        changed.push(path.to_owned());
        if matches!(status, "A" | "D") {
            placed.push(path.to_owned());
        }
    }
    Ok((changed, placed))
}

// What `git <args>` prints in `root`; a failure is the error, git's own words in it.
fn git_said(root: &Path, args: &[&str]) -> Result<String, String> {
    #[cfg(test)]
    asked("diff");
    let out = karo_os::spawn::output(Command::new("git").current_dir(root).args(args))
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("git {}: {}", args.join(" "), why.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

// `--refresh-work BASE [ROOT]`: [`refresh_since`]'s lists, each file written said as a [`WRITTEN`] line. A hand-in whose work changes
// what the lists are written by ([`WRITER`]) asks it of the tree's own build, so that the lists are written by the code the work carries: the
// coordinator's older build would put back what the work takes out of them, and no check would refuse it. The whole tree is read for
// it, since the base's lists were written by the rule the work replaces.
fn refreshed_since(root: &Path, base: &str) -> Outcome {
    let written = karo_base::untracked::held(|| refresh_work(root, &changed_since(root, base)?.0));
    match written {
        Ok(written) => Outcome::out(
            written
                .iter()
                .map(|p| format!("{WRITTEN}{p}\n"))
                .collect::<Vec<_>>()
                .concat(),
        ),
        Err(e) => Outcome::refuse(format!("check-process-idents: {e}\n")),
    }
}

// The `refs.json` of each of `names` that is a new-layout ident written again where it differs, from one scan of the tree - for a
// merge that met a conflict in one (`land_carry`'s rules); each file written returned.
//
// # Errors
// A `refs.json` that could not be written.
pub fn regenerate_refs(root: &Path, names: &[&str]) -> Result<Vec<String>, String> {
    refs::regenerate(root, names)
}

// Whether `name` is a new-layout ident whose `refs.json` stands as [`regenerate_refs`] would write it, nothing written - for the
// end of a carry, which holds such a list though its text is the base's own.
#[must_use]
pub fn refs_stand(root: &Path, name: &str) -> bool {
    refs::stands(root, name)
}

// `ident`'s directory, as a problem's text names it.
fn place(ident: &str) -> String {
    format!("{DIR}/{ident}/")
}

// The check over the tree at `root` on `today` (`YYYY-MM-DD`); `figure` given, each figure trigger read and each event named.
#[must_use]
pub fn judge(root: &Path, today: &str, figure: Option<Figure<'_>>) -> Verdict {
    judge_for(root, today, figure, Reach::Tree)
}

// [`judge`], reading as much of the tree as `reach` says.
fn judge_for(root: &Path, today: &str, figure: Option<Figure<'_>>, reach: Reach<'_>) -> Verdict {
    let (only, change, moves) = match reach {
        Reach::One(only) => (Some(only), None, None),
        Reach::Change(files, moves) => (None, Some(files), Some(moves)),
        Reach::Tree => (None, None, None),
    };
    let mut problems = Vec::new();
    // read once here: the new-layout idents' references read the same citations
    let near = change.zip(moves);
    let mut cited = match near.and_then(|(files, m)| refs::citers(root, files, &m.inside)) {
        Some(files) => cite::in_files(root, &files),
        None => {
            #[cfg(test)]
            asked("citations");
            cite::read(root)
        }
    };
    let idents = ident::read(root, &cited, reach, &mut problems);
    let checklists = checklist::judge(root, &mut problems);
    cited.extend(checklists.cited);
    let mut owed = Vec::new();
    for c in &cited {
        for name in &c.names {
            match name.as_str() {
                "GUESS" | "NONE" => {}
                _ if !super::process_coverage::ledger::ident_form(name) => problems.push(format!(
                    "{}:{} cites {name}, not an ident's form - an ident is upper snake case, two words or more (plan D8), or the citation says GUESS or NONE",
                    c.path, c.line
                )),
                _ => match idents.get(name) {
                    None => problems.push(format!(
                        "{}:{} cites {name}, which has no directory {} - write it (docs/process/process-idents.md), or cite GUESS where no ident stands yet",
                        c.path,
                        c.line,
                        place(name)
                    )),
                    Some(i) => {
                        // PROCESS: IDENT_SPLIT_WHEN_OVERGROWN.citations_moved
                        if let Some(r) = &i.retired {
                            let new = match r.replaced_by.as_slice() {
                                [] => "no ident".to_owned(),
                                names => names.join(", "),
                            };
                            owed.push(format!(
                                "{}:{} cites {name}, retired {} for {new} - check the citation against the new rule",
                                c.path,
                                c.line,
                                r.date
                            ));
                        }
                    }
                },
            }
        }
        if c.names.is_empty() {
            problems.push(format!(
                "{}:{} cites nothing - a citation names its idents after the colon, comma-separated, or GUESS or NONE",
                c.path, c.line
            ));
        }
    }
    summary::citations(&cited, &idents, &mut problems);
    capture::check(root, change, &mut problems);
    // the idents whose stated values are held to the code: a changed file's setting against every ident's, an ident's own where it is asked
    let stated = |n: &&String| only.is_none_or(|o| o.name == n.as_str());
    let found = match (only.filter(|o| !o.settings), change) {
        (Some(o), _) => settings::named_by(root, o.name),
        (None, Some(files)) => {
            let asked = |n: &&String| moves.is_none_or(|m| m.judged.contains(*n));
            let reached: Vec<&String> = idents.keys().filter(asked).collect();
            settings::for_delta(root, files, &reached, &mut problems)
        }
        (None, None) => settings::judged(root, &mut problems),
    };
    settings::values(
        root,
        &idents.keys().filter(stated).collect::<Vec<_>>(),
        &found,
        &mut problems,
    );
    let mut events = Vec::new();
    let main = owed::Main::new(root);
    for (name, i) in &idents {
        // a builder's own check prints nothing owed, and to count what has landed git reads weeks of develop's log
        if i.retired.is_none() && only.is_none() && change.is_none() {
            owed::due(
                &main,
                name,
                &i.triggers,
                today,
                figure,
                &mut owed,
                &mut events,
            );
        }
    }
    let files = cited
        .iter()
        .map(|c| c.path.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    let summary = format!(
        "{} ident(s), {} citation(s) in {files} file(s); {} checklist(s), {} untagged in the baseline; {} setting(s) of which {} cite",
        idents.len(),
        cited.iter().map(|c| c.names.len()).sum::<usize>(),
        checklists.found,
        checklists.baselined,
        found.len(),
        found.iter().filter(|s| s.cited).count()
    );
    Verdict {
        problems,
        owed,
        owed_read: true,
        events,
        summary,
        unwritten: idents
            .into_iter()
            .filter(|(_, i)| i.unwritten)
            .map(|(name, _)| name)
            .collect(),
    }
}

// A figure target run: `make -s <target>` at `root`, its standard output where it exits 0.
fn run_target(root: &Path, target: &str) -> Option<String> {
    let done = Command::new("make")
        .arg("-s")
        .arg("-C")
        .arg(root)
        .arg(target)
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&done.stdout).into_owned())
}

// Whether `problem` names one of `delta`'s files whole, or the ident whose directory `docs/process/<IDENT>/` holds one: an ident's
// own problems name it, not its file (`SOME_RULE's summary is empty`). Its `refs.json` alone in the delta names only itself, not
// the ident: the hand-in writes it wherever the work names the ident, so another task's red of that ident would otherwise be laid
// to this work. A directory there of no ident's form (`process-idents/`, `measurement/`) holds pages, and its name is a common word of
// the problems' own fix commands (`check process-idents --prune`): it is named by its path alone, as a misnamed ident's problem does.
// The command a problem gives as its fix names no file of the work: an edit of the launcher was laid every stale row of the baseline.
#[must_use]
pub fn named(problem: &str, delta: &[String]) -> bool {
    let problem = &problem.replace("scripts/gates/karo-gate.sh check ", "check ");
    // a match whole: no part of a longer name on either side - a sentence's closing period is no part of a path (`rust/a.rs.`),
    // a further extension is (`rust/a.rs.bak`)
    let whole = |word: &str, part: fn(char) -> bool| {
        problem.match_indices(word).any(|(at, _)| {
            let after = &problem[at + word.len()..];
            let tail = after.strip_prefix('.').unwrap_or(after);
            !problem[..at].chars().next_back().is_some_and(part)
                && !tail.chars().next().is_some_and(part)
        })
    };
    let path = |c: char| c.is_alphanumeric() || "_/-".contains(c);
    let word = |c: char| c.is_alphanumeric() || c == '_';
    delta.iter().any(|f| {
        whole(f, path)
            || f.strip_prefix(&format!("{DIR}/"))
                .and_then(|rest| rest.split_once('/'))
                .is_some_and(|(id, file)| {
                    let ident = super::process_coverage::ledger::ident_form(id);
                    file != refs::FILE
                        && (ident && whole(id, word) || whole(&format!("{DIR}/{id}/"), path))
                })
    })
}

// `--delta [ROOT]` (`make builder-checks`): the check asked of the builder's own delta, so that a new setting with no `PROCESS:`
// citation, or the stale baseline row a removal leaves, is refused in the builder's tree and not first at the lane's gate, where it
// turns a whole batch red.
//
// The same judge runs. Only the problems naming a file of the tree's delta (file-scale's: the hand-in's base, else the merge base,
// and the untracked) or an ident whose directory holds one refuse; the rest are for the landing to
// answer, and nothing owed is listed. A `tested_behaviors_stated` problem names the test file, not the code whose citation owes it,
// so it is read against the test files of the delta's files too: a citation added to a file, or taken out of one, is the delta's
// whichever test file it leaves unstated or unlisted, or directory of them an entry names.
//
// Two things are asked of the delta alone (`exits.rs`): an exit or setting it changes citing a new-layout ident bare is refused,
// and a clean run says which decisions the hand-in will ask a rule of, and what it would refuse of the tasks the tree holds
// (`foretold.rs`).
//
// An ident's `refs.json` that the delta left missing or stale is written here and never refused: the hand-in writes the same bytes, so a
// refusal would only send the builder to a command. What is written is what [`refresh_since`] writes - the lists the delta touches, and
// each those move - told from the base's lists and the changed files as the hand-in tells them (`refs/kept.rs`), and only where this
// judgment found one to write, so that the usual run, which moves none, reads for it nothing. `make builder-checks` therefore asks no `--refresh-work` before it. An integrate repair's hand-in writes no
// list, and has its own from this run.
//
// So is a rule named in full in its own decision's files, which it writes bare, and parentheses of task ids alone in a `why.md`, which
// it cuts (`own_rules.rs`).
//
// The references are judged over the files the change can move and no others (`Scan::read`), and an ident's own files, references and
// tests only where the change reaches that ident (`refs::moves`): a builder waits on this at every check. Of an ident the change only
// names, or whose code it edits, the own files are not judged again: they stand as they passed (`Moves::inside`). The settings are
// read so too (`settings::for_delta`). What stands elsewhere is therefore not counted.
//
// The change is asked of git once, one status and one diff, and handed to every reader below, its base named for those that ask.
fn delta(root: &Path) -> Outcome {
    let base = super::delta_base(root);
    match changed_since(root, &base) {
        Ok((changed, placed)) => {
            karo_gate_core::delta_base::with(&base, || delta_of(root, &base, &changed, &placed))
        }
        Err(e) => Outcome::refuse(format!("check-process-idents: {e}\n")),
    }
}

// Each directory above the file `rel`, its closing slash with it.
fn above(rel: &str) -> Vec<String> {
    let ends = rel.match_indices('/');
    ends.map(|(at, _)| rel[..=at].to_owned()).collect()
}

// [`delta`], of the files `changed` against `base`, `placed` those of them added or deleted.
fn delta_of(root: &Path, base: &str, changed: &[String], placed: &[String]) -> Outcome {
    // written before anything is judged, so that every reader below meets the file as it now stands
    let bared = match own_rules::settle(root, changed) {
        Ok(done) => done,
        Err(e) => return Outcome::refuse(format!("check-process-idents: {e}\n")),
    };
    let alone = specs_alone::judged(root, changed, placed);
    let moves = LazyLock::new(|| refs::moves(root, base, changed, placed));
    let verdict = alone.unwrap_or_else(|| {
        let today = karo_gate_core::record::bundle::today();
        judge_for(root, &today, None, Reach::Change(changed, &moves))
    });
    let exits = exits::changed(root, base, changed);
    let bare = exits::bare(root, &exits);
    // the test files of the change and of its code, and each directory above one, which an entry of `untested_by_design` may name
    let mut tests = karo_gate_comments::test_files::of(root, changed);
    let gone = changed
        .iter()
        .filter(|f| karo_gate_comments::test_files::may_be(f));
    let above: BTreeSet<String> = tests.iter().chain(gone).flat_map(|f| above(f)).collect();
    tests.extend(above);
    let stated = format::rule("tested_behaviors_stated");
    let own = match verdict.unwritten.as_slice() {
        [] => Vec::new(),
        unwritten => moves.moved(unwritten),
    };
    let wrote = match refs::settle_since(root, base, own.clone(), changed) {
        Ok(done) => done,
        Err(e) => return Outcome::refuse(format!("check-process-idents: {e}\n")),
    };
    let left = verdict.problems.iter().filter(|p| {
        let written = refs::rewritten(p).is_some_and(|n| own.iter().any(|o| o == n));
        !written
    });
    let mut mine: Vec<&String> = left
        .filter(|p| named(p, changed) || (p.contains(&stated) && named(p, &tests)))
        .collect();
    mine.extend(&bare);
    let wrote: String = bared
        .iter()
        .map(|rel| format!("{WRITTEN}{rel} (its own decision's rules, now bare, or a why.md's task ids in parentheses, cut)\n"))
        .chain(wrote.iter().map(|rel| format!("{WRITTEN}{rel}\n")))
        .collect();
    let counts = format!(
        "in the delta's {} file(s); what stands elsewhere is the landing's",
        changed.len()
    );
    if mine.is_empty() {
        return Outcome::out(format!(
            "{wrote}check-process-idents: no problem {counts}\n{}{}",
            exits::notice(root, changed, &exits),
            foretold::notice(root, changed)
        ));
    }
    let mut refused: Vec<String> = mine
        .iter()
        .map(|p| format!("check-process-idents: {p}"))
        .collect();
    refused.push(format!(
        "check-process-idents: {} problem(s) {counts}",
        mine.len()
    ));
    Outcome::refuse(wrote + &refused.join("\n") + "\n")
}

// What a clean run too says of `lists`, the idents whose stored `refs.json` is not what the whole tree writes; none where all are. No
// problem is made of it where `names`, the compared list, stands: a hand-in and a filing tell the others from their base's
// (`refs/kept.rs`), so a wrong entry there stays until someone is told.
fn out_of_step(lists: &[String]) -> Option<String> {
    (!lists.is_empty()).then(|| {
        format!(
            "check-process-idents: {} stored refs.json not as the whole tree writes it: {} - `make process-refs IDENT=<each>`",
            lists.len(),
            lists.join(", ")
        )
    })
}

// The modes `cli` takes as its first argument (beside the review's `--format-owed` and `--format-bundle`).
const MODES: &[&str] = &[
    "--owed",
    "--prune",
    "--seed",
    "--view",
    "--cite",
    "--cite-all",
    "--delta",
    "--refs",
    "--refresh-work",
    "--history-gaps",
    "--fold-untested",
    "--rule",
    "--of",
    "--of-whole",
];

// The modes that take a name (an ident, a rule or a base) as their second argument.
const NAMED: &[&str] = &[
    "--cite",
    "--refs",
    "--refresh-work",
    "--history-gaps",
    "--fold-untested",
    "--rule",
    "--of",
    "--of-whole",
];

// `check process-idents [--owed | --delta | ...] [ROOT]`: its arguments read, then the mode run.
#[must_use]
pub fn cli(args: &[String]) -> Outcome {
    if let Some(m @ ("--format-owed" | "--format-bundle")) = args.first().map(String::as_str) {
        return review::cli(m, &args[1..]);
    }
    if let [m, tree] = args {
        match m.as_str() {
            "--looks" => return looks::take::cli(Path::new(tree)),
            "--past-cases" => return past_cases::report(Path::new(tree), false),
            "--past-cases-count" => return past_cases::report(Path::new(tree), true),
            "--looks-count" => return looks::take::counted(Path::new(tree)),
            _ => {}
        }
    }
    if args.first().is_some_and(|a| a == "--rule-history") {
        let said = karo_gate_plan::plan::rule_history::cli(&args[1..]);
        return said.map_or_else(
            || Outcome::usage(karo_gate_plan::plan::rule_history::USAGE),
            Outcome::out,
        );
    }
    let (mode, cited, root) = match parsed(args) {
        Ok(p) => p,
        Err(usage) => return usage,
    };
    if let Some(name) = cited {
        return named_mode(mode, &root, name);
    }
    bare_mode(mode, &root).unwrap_or_else(|| judged(&root, mode == Some("--owed")))
}

// The mode, its name where it takes one, and the root; the usage where they do not parse.
fn parsed(args: &[String]) -> Result<(Option<&str>, Option<&str>, PathBuf), Outcome> {
    let mode = args
        .first()
        .map(String::as_str)
        .filter(|a| MODES.contains(a));
    let mut rest = &args[usize::from(mode.is_some())..];
    let named = mode.is_some_and(|m| NAMED.contains(&m));
    let mut cited = None;
    if named {
        cited = rest
            .first()
            .filter(|a| !a.starts_with("--"))
            .map(String::as_str);
        rest = rest.get(1..).unwrap_or_default();
    }
    if rest.len() > 1
        || rest.first().is_some_and(|a| a.starts_with("--"))
        || (named && cited.is_none())
    {
        return Err(Outcome::usage(
            "usage: karo-gate check process-idents [--owed | --delta | --prune | --seed | --view | --cite IDENT | --cite-all | --refs IDENT | --refresh-work BASE | --history-gaps IDENT | --fold-untested IDENT | --rule \"IDENT[.rule] ...\" | --of IDENT | --of-whole IDENT] [ROOT]\n",
        ));
    }
    let root = PathBuf::from(rest.first().map_or(".", String::as_str));
    Ok((mode, cited, root))
}

// A mode that takes a name, run on `name`.
fn named_mode(mode: Option<&str>, root: &Path, name: &str) -> Outcome {
    match mode {
        Some("--refs") => refs::run(root, name),
        Some("--refresh-work") => refreshed_since(root, name),
        Some("--history-gaps") => history_gaps::run(root, name),
        Some("--fold-untested") => untested::run(root, name),
        Some("--rule") => expand::run(root, name),
        // they write nothing, so all their asks for the untracked files can share one scan
        Some(m @ ("--of" | "--of-whole")) => {
            karo_base::untracked::held(|| of_ident::run(root, name, m == "--of-whole"))
        }
        _ => rewrite::run(root, name),
    }
}

// A mode that writes or prints and judges nothing; none for the check itself (no mode, or `--owed`).
fn bare_mode(mode: Option<&str>, root: &Path) -> Option<Outcome> {
    Some(match mode? {
        m @ ("--prune" | "--seed") => match settings::write(root, m == "--seed") {
            Ok(said) => Outcome::out(format!("check-process-idents: {said}\n")),
            Err(e) => Outcome::refuse(format!("check-process-idents: {e}\n")),
        },
        "--cite-all" => rewrite::run_all(root),
        "--view" => Outcome::out(view::print(root)),
        // it writes nothing, so all its asks for the untracked files can share one scan
        "--delta" => karo_base::untracked::held(|| delta(root)),
        _ => return None,
    })
}

// The check itself: what is owed and never due said, each problem refused; `owed_flag` runs the figure triggers' targets too.
fn judged(root: &Path, owed_flag: bool) -> Outcome {
    let figure = |target: &str| run_target(root, target);
    let today = karo_gate_core::record::bundle::today();
    // one scan of the untracked files, but where a figure trigger's make target may write one
    let verdict = if owed_flag {
        judge(root, &today, Some(&figure))
    } else {
        karo_base::untracked::held(|| {
            karo_gate_core::delta_base::named(root)
                .and_then(|base| changed_since(root, &base).ok())
                .and_then(|(changed, placed)| specs_alone::judged(root, &changed, &placed))
                .unwrap_or_else(|| judge(root, &today, None))
        })
    };
    let mut lines: Vec<String> = verdict
        .owed
        .iter()
        .map(|o| format!("check-process-idents: owed: {o}"))
        .chain(
            verdict
                .events
                .iter()
                .map(|e| match e.strip_prefix(owed::LOOKS) {
                    Some(looks) => format!("check-process-idents: looks: {looks}"),
                    None => format!("check-process-idents: never due: {e}"),
                }),
        )
        .collect();
    let owed = if !verdict.owed_read {
        "what is owed not read".to_owned()
    } else if verdict.owed.is_empty() {
        "none owed".to_owned()
    } else {
        format!("{} owed", verdict.owed.len())
    };
    lines.extend(out_of_step(&verdict.unwritten));
    lines.push(format!("check-process-idents: {}; {owed}", verdict.summary));
    let out = lines.join("\n") + "\n";
    if verdict.problems.is_empty() {
        return Outcome::out(out);
    }
    let mut refused: Vec<String> = verdict
        .problems
        .iter()
        .map(|p| format!("check-process-idents: {p}"))
        .collect();
    refused.push(format!(
        "check-process-idents: {} problem(s); {}",
        verdict.problems.len(),
        verdict.summary
    ));
    Outcome {
        stdout: out,
        stderr: refused.join("\n") + "\n",
        code: 1,
    }
}

#[cfg(test)]
mod tests;
