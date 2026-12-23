// `l7r-gate check process-idents [--owed | --delta | --prune | --seed | --view | --cite IDENT | --cite-all | --refs IDENT | --refresh-work BASE | --history-gaps IDENT | --fold-untested IDENT | --rule "IDENT[.rule] ..."] [ROOT]` (feature 479 T05; spec FR-007 to FR-012, FR-018, FR-019, SC-004, SC-011,
// SC-012; plan D8 to D12, D16): the process decisions' idents, their directories and every citation of them.
//
// WHY: a process decision has a stable name, an ident, and a directory of predictable files under `docs/process/<IDENT>/`; code
// cites the name. This check says when a citation is dangling, a directory is incomplete or its `ident.json` malformed, and when a
// decision is due to be measured again. The convention whole is `docs/process/process-idents.md`.
//
// What is read: each directory of `docs/process/` whose name is of D8's form, an ident (`ident.rs`) - one of another name holding an
// `ident.json` refused, the rest (the coverage ledger's files at the top, D1) no ident; every citation under `CITED`
// (`cite.rs`); each `COVERED` row's `by` idents of the coverage ledger; and what is owed (`owed.rs`): a `date` or `landings`
// trigger due and each citer of a retired ident, on every run, and with `--owed` (`make process-owed`) each `figure` trigger's
// make target run and read and each `event` trigger named, never due. What is owed is listed, never refused. In `make quick` and
// the push's table. The settings rule (479 T06, plan D13): every tooling setting cites, or stands in the baseline, which `--prune`
// shrinks and `--seed` writes where none exists, and an ident's value matches the setting its `at` names (`settings.rs`). A run
// is recorded by `usage_log` under `USAGE_LOG_TOOL`. `--view` (`make guards`, 481 T17, plan D20) prints what is enforced, each citing
// file with its idents and what each `ident.json` gives, and judges nothing (`view.rs`); `--refs <IDENT>` (`make process-refs`, 483 T06, T07,
// plan D10) writes one ident's generated `refs.json` - its citers, the files naming it and what its own files name - which the check refuses missing or stale for a new-layout ident (`refs.rs`);
// `--refresh-work BASE` writes those a hand-in's work moves ([`refresh_since`], 497 T20).
// The GM's format standards (483 T14, plan D13), each a named rule of `docs/process/process-format.md`: the checked ones refused
// (`format.rs`), the judged ones bundled for the `process-format` agent by `--format-owed` and `--format-bundle` (`review.rs`).
// The capture rules (483 T29, plan D16): a ticked task line marked `changes <IDENT>.<rule>` refused where the ident's history.md
// does not name its task, and each bundle carrying the text its history.md's entries name (`capture.rs`).
// A change under `specs/` alone is judged by what reads `specs/`, no other file read (`specs_alone.rs`, 511 T26).
// A changed exit is written into its decision (483 T19): the delta form refuses its bare citation, the hand-in asks its rule (`exits.rs`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::Outcome;

mod capture;
mod checklist;
mod cite;
pub mod criteria;
mod exits;
mod expand;
mod format;
pub(in crate::checks) mod history;
mod history_gaps;
mod ident;
mod landed;
mod later;
mod measurement;
mod owed;
mod refs;
mod replaced;
mod review;
mod rewrite;
mod rules;
mod settings;
mod specs_alone;
mod summary;
mod tested;
mod untested;
mod view;

pub use exits::owed as exits_owed;
pub use landed::landed;
pub use refs::Refreshed;
pub use untested::merged as merge_ident_json;

pub const USAGE_LOG_TOOL: &str = "check-process-idents";
// Where the idents' directories live, beside the coverage ledger's files (plan D1, D10).
pub const DIR: &str = "docs/process";
// The coverage ledger, whose `COVERED` rows name the idents that cover them (479 T03).
const LEDGER: &str = super::process_coverage::LEDGER;

#[cfg(test)]
thread_local! {
    // The tree-wide git calls a run asked - each `git grep` of the whole tree and each `git log origin/main` - counted for the tests
    // that pin how often a run asks them (477 T363): a run's cost was a grep per list per new-layout ident.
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
}

// A figure trigger's reader: a make target's output, none where it did not run clean.
pub type Figure<'a> = &'a dyn Fn(&str) -> Option<String>;

// `make process-refs IDENT=`'s write, for a tool that adds files to an ident's directory (483 T16's decision quiz): its `refs.json`
// lists what the ident's own files name, so it is written again after them; an old-layout ident exits 2 and is left as it stands.
pub(crate) fn write_refs(root: &Path, name: &str) -> Outcome {
    refs::run(root, name)
}

// THE REFERENCES REGENERATED WHERE A CHANGE MOVED THEM (483 T32, the GM's settling of T09 on 2026-12-12): the `refs.json` of each
// new-layout ident `changed` (paths from the tree's top) touches written again where it differs, each file written returned - the
// lane's landing and `make file-staged` commit them (`land`'s `process_refs`). Which idents, and why no full scan: `refs/refresh.rs`;
// an ident whose references the tree's uncommitted or untracked change would move is held, not written (483 T35).
//
// # Errors
// A `refs.json` that could not be written.
pub fn refresh_refs(root: &Path, changed: &[String]) -> Result<Refreshed, String> {
    refs::refresh(root, changed, true)
}

// [`refresh_refs`] where the tree IS the commit - a hand-in's work, applied uncommitted, every file of it taken by its one commit
// (486 T10) - so none is held (495 T50: each list a written one moves is written too, a held one's among them); the files written.
//
// # Errors
// A `refs.json` that could not be written.
pub fn refresh_work(root: &Path, changed: &[String]) -> Result<Vec<String>, String> {
    Ok(refs::refresh(root, changed, false)?.written)
}

// Whether a new-layout ident is touched both by a hand-in's `work` and by `moved`, what its base gained since its lists were written,
// `placed` the paths of it added or deleted (501 T75, `refs/refresh.rs`'s `shared`): where none is, the lists written stand.
#[must_use]
pub fn refs_shared(root: &Path, work: &[String], moved: &[String], placed: &[String]) -> bool {
    refs::shared(root, work, moved, placed)
}

// What `--refresh-work` says of each `refs.json` it wrote, one a line, the path after it.
pub const WRITTEN: &str = "check-process-idents: written: ";

// THE HAND-IN'S LISTS (486 T10; 497 T20): [`refresh_work`] over what `root` changes against `base` - its uncommitted work and its
// untracked files, the tree being the hand-in's commit - and the files written. `land_filing`'s `process_refs::written` asks it in
// process; a hand-in whose work changes this crate or one it links asks it of the tree's own build by `--refresh-work BASE`, so the
// lists are written by the code the work carries, not the coordinator's older build (495 T45's hand-in, 2026-12-19: 797 lines naming
// a `specs/` file put back into 19 lists, no check refusing it).
//
// # Errors
// A base git cannot read, or a `refs.json` that could not be written.
pub fn refresh_since(root: &Path, base: &str) -> Result<Vec<String>, String> {
    let mut changed = git_lines(root, &["diff", "--name-only", "--no-renames", base])?;
    changed
        .extend(l7r_base::untracked::files(root).ok_or("git could not list the untracked files")?);
    refresh_work(root, &changed)
}

// `git <args>` in `root`, its output's lines; a failure is the error, git's own words in it.
fn git_lines(root: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("git {}: {}", args.join(" "), why.trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect())
}

// `--refresh-work BASE [ROOT]`: [`refresh_since`], each file written said as a [`WRITTEN`] line.
fn refreshed_since(root: &Path, base: &str) -> Outcome {
    match refresh_since(root, base) {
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
// merge that met a conflict in one (`land`'s carry rules, 483 T32); each file written returned.
//
// # Errors
// A `refs.json` that could not be written.
pub fn regenerate_refs(root: &Path, names: &[&str]) -> Result<Vec<String>, String> {
    refs::regenerate(root, names)
}

// Whether `name` is a new-layout ident whose `refs.json` stands as [`regenerate_refs`] would write it, nothing written - for the
// carry's end, which holds such a list though its text is the base's own (497 T24).
#[must_use]
pub fn refs_stand(root: &Path, name: &str) -> bool {
    refs::stands(root, name)
}

// `ident`'s directory, as a problem's text names it.
fn place(ident: &str) -> String {
    format!("{DIR}/{ident}/")
}

// Every `COVERED` row's `by` ident of D8's form with no directory (the form itself is `check process-coverage`'s).
fn ledger(root: &Path, idents: &BTreeMap<String, ident::Ident>, problems: &mut Vec<String>) {
    let text = std::fs::read_to_string(root.join(LEDGER)).unwrap_or_default();
    for (n, line) in text.lines().enumerate() {
        let Ok(row) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if row.get("status").and_then(serde_json::Value::as_str) != Some("COVERED") {
            continue;
        }
        let id = row
            .get("id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("?");
        let by = row.get("by").and_then(serde_json::Value::as_array);
        for name in by
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
        {
            if super::process_coverage::ledger::ident_form(name) && !idents.contains_key(name) {
                problems.push(format!(
                    "{LEDGER}:{}: {id} is COVERED by {name}, which has no directory {} - write the ident's directory (docs/process/process-idents.md) or name the ident that covers it",
                    n + 1,
                    place(name)
                ));
            }
        }
    }
}

// The check over the tree at `root` on `today` (`YYYY-MM-DD`); `figure` given, each figure trigger read and each event named.
#[must_use]
pub fn judge(root: &Path, today: &str, figure: Option<Figure<'_>>) -> Verdict {
    let mut problems = Vec::new();
    // read once, the new-layout idents' references reading the same (477 T363)
    let mut cited = cite::read(root);
    let idents = ident::read(root, &cited, &mut problems);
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
                        if let Some(r) = &i.retired {
                            owed.push(format!(
                                "{}:{} cites {name}, retired {} for {} - check the citation against the new rule",
                                c.path,
                                c.line,
                                r.date,
                                r.replaced_by.as_deref().unwrap_or("no ident")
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
    capture::check(root, &mut problems);
    ledger(root, &idents, &mut problems);
    let found = settings::read(root);
    settings::judge(root, &found, &mut problems);
    settings::values(
        root,
        &idents.keys().collect::<Vec<_>>(),
        &found,
        &mut problems,
    );
    let mut events = Vec::new();
    let main = owed::Main::new(root);
    for (name, i) in &idents {
        if i.retired.is_none() {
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
        .collect::<std::collections::BTreeSet<_>>()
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
// own problems name it, not its file (`SOME_RULE's summary is empty`). Its `refs.json` alone in the delta names only itself, not the
// ident: the hand-in writes it wherever the work names the ident, so another task's red of that ident would be this work's (489 T85).
#[must_use]
pub fn named(problem: &str, delta: &[String]) -> bool {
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
                .is_some_and(|(id, file)| file != refs::FILE && whole(id, word))
    })
}

// `--delta [ROOT]` (477 T292, `make builder-checks`): THE CHECK ASKED OF THE BUILDER'S OWN DELTA. A new setting with no `PROCESS:`
// citation, a citation without its summary or the stale baseline row a removal leaves first met the lane's gate: on 2026-12-09 it
// ejected 477 T241, T249 and T273 and left T283's for T291, each a red batch and a repair brief. The same judge runs, and only the
// problems naming a file of the tree's delta (file-scale's: the hand-in's base, else the merge base, and the untracked) or an ident
// whose directory holds one refuse; the rest are counted, the landing's, and nothing owed is listed. A `tested_behaviors_stated`
// problem names the test file, not the code whose citation owes it, so it is read against the test files of the delta's files too
// (489 T85): a citation added to a file, or taken out of one, is the delta's whichever test file it leaves unstated or unlisted.
// Of the delta alone (483 T19, `exits.rs`): an exit or setting it changes citing a new-layout ident bare is refused, and a clean run
// says which decisions the hand-in will ask a rule of.
fn delta(root: &Path) -> Outcome {
    let files = super::delta_files(root);
    let verdict = specs_alone::judged(root, &super::delta_base(root))
        .unwrap_or_else(|| judge(root, &l7r_gate_core::record::bundle::today(), None));
    // 483 T19: an exit or setting the delta changes citing a new-layout ident bare
    let exits = exits::changed(root);
    let bare = exits::bare(root, &exits);
    let tests = l7r_gate_core::test_files::of(root, &files);
    let stated = format::rule("tested_behaviors_stated");
    let (mut mine, rest): (Vec<&String>, Vec<&String>) = verdict
        .problems
        .iter()
        .partition(|p| named(p, &files) || (p.contains(&stated) && named(p, &tests)));
    mine.extend(&bare);
    let counts = format!(
        "in the delta's {} file(s); {} elsewhere, the landing's",
        files.len(),
        rest.len()
    );
    if mine.is_empty() {
        return Outcome::out(format!(
            "check-process-idents: no problem {counts}\n{}",
            exits::notice(root, &exits)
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
    Outcome::refuse(refused.join("\n") + "\n")
}

// The modes `cli` takes as its first argument (beside the review's `--format-owed` and `--format-bundle`).
const MODES: [&str; 12] = [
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
];

// The modes that take a name (an ident, a rule or a base) as their second argument.
const NAMED: [&str; 6] = [
    "--cite",
    "--refs",
    "--refresh-work",
    "--history-gaps",
    "--fold-untested",
    "--rule",
];

// `check process-idents [--owed | --delta | ...] [ROOT]`: its arguments read, then the mode run.
#[must_use]
pub fn cli(args: &[String]) -> Outcome {
    if let Some(m @ ("--format-owed" | "--format-bundle")) = args.first().map(String::as_str) {
        return review::cli(m, &args[1..]);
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
            "usage: l7r-gate check process-idents [--owed | --delta | --prune | --seed | --view | --cite IDENT | --cite-all | --refs IDENT | --refresh-work BASE | --history-gaps IDENT | --fold-untested IDENT | --rule \"IDENT[.rule] ...\"] [ROOT]\n",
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
        // it writes nothing, so its seven asks for the untracked files are one scan (502 T21)
        "--delta" => l7r_base::untracked::held(|| delta(root)),
        _ => return None,
    })
}

// The check itself: what is owed and never due said, each problem refused; `owed_flag` runs the figure triggers' targets too.
fn judged(root: &Path, owed_flag: bool) -> Outcome {
    let figure = |target: &str| run_target(root, target);
    let today = l7r_gate_core::record::bundle::today();
    // one scan of the untracked files, but where a figure trigger's make target may write one (502 T21)
    let verdict = if owed_flag {
        judge(root, &today, Some(&figure))
    } else {
        l7r_base::untracked::held(|| {
            l7r_gate_core::delta_base::named(root)
                .and_then(|base| specs_alone::judged(root, &base))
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
                .map(|e| format!("check-process-idents: never due: {e}")),
        )
        .collect();
    let owed = if !verdict.owed_read {
        "what is owed not read".to_owned()
    } else if verdict.owed.is_empty() {
        "none owed".to_owned()
    } else {
        format!("{} owed", verdict.owed.len())
    };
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
