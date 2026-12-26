// The rows of the landing's first pass that read the whole tree, asked of a move of `staging` or `develop` that can turn one red: the
// process idents, the GM attributions, the record's money and, for `develop`, the audit register ([`Row`]). Unasked, a filing that takes
// away a file a page points at, or a row a check wants, would refuse every batch after it.
//
// Each is the check itself, run in a standing scratch tree of the commit, so it reads what the lane will. The checks take from under a
// second to some fifteen CPU-seconds and most filings write task lines alone, so a row is asked only where the move's own diff holds
// something that can trip it ([`Change::asks`]). What the check says of the commit the move starts from is no part of the refusal: it is
// refused there whatever this move does, and the move may be its cure.
// PROCESS: LANDING_TAKES_FINISHED_WORK.filing_holds_back

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_checks::checks::introduced;
use l7r_gate_core::{delta_base, spec_dir, Reply};
use l7r_records::features::archive::backfill_parts;
use l7r_records::features::numbered::{numbered, Reader};
use l7r_text::measurements;
use serde_json::Value;

use super::super::scratch_tree::standing;
use super::super::unfinished::git;
use super::must_raw;
use super::objects::Files;

// A rule of a process decision, by its decision and its own name, in a line written outside `specs/`.
static RULE: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"\b([A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+)\.([a-z][a-z0-9_]*)"));
// The marker of a task that changes or adds a rule, which the rule's history.md must name.
static MARKER: LazyLock<Regex> =
    LazyLock::new(|| compiled(r"\b(?:changes|adds) `?[A-Z][A-Z0-9_]*\.[a-z]"));

fn compiled(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    Idents,
    Attributions,
    Money,
    Register,
}

// What a move changes: every path, those it removes, and the lines it adds under `specs/` and outside it.
struct Change {
    paths: Vec<String>,
    removed: Vec<String>,
    in_specs: String,
    outside: String,
    // a line of the money backfill, which passes an amount over, gone from the file and its parts alike
    passed_over_lost: bool,
}

// Of `paths`, the files of the tasks a move finishes: each in a folder of closed tasks, the task's open file among those `removed`. A
// feature moved whole finishes none of the tasks that were closed before it moved.
fn finished<'p>(paths: &'p [String], removed: &[String]) -> Vec<&'p str> {
    let closed =
        |p: &str| p.contains("/tasks/closed/") || p.starts_with("specs/closed/standalone-tasks/");
    let name = |p: &'_ str| p.rsplit('/').next().unwrap_or_default().to_owned();
    let was_open: BTreeSet<String> = removed
        .iter()
        .filter(|p| p.contains("/tasks/") || p.contains("/standalone-tasks/"))
        .filter(|p| !closed(p))
        .map(|p| name(p))
        .collect();
    let all = paths.iter().map(String::as_str);
    all.filter(|p| closed(p) && was_open.contains(&name(p)))
        .collect()
}

impl Change {
    fn read(tree: &Path, from: &str, to: &str) -> Result<Self, String> {
        let listed = |filter: &str| -> Result<Vec<String>, String> {
            let args = [
                "diff",
                "--no-renames",
                "--name-only",
                "-z",
                filter,
                from,
                to,
            ];
            let names = must_raw(tree, &args)?;
            let names = names.split('\0').filter(|p| !p.is_empty());
            Ok(names.map(str::to_owned).collect())
        };
        let lines = |sign: char, at: &str, renames: &str| -> Result<Vec<String>, String> {
            let args = ["diff", renames, "--no-color", "-U0", from, to, "--", at];
            let diff = must_raw(tree, &args)?;
            Ok(diff
                .lines()
                .filter_map(|l| l.strip_prefix(sign).map(str::to_owned))
                .collect())
        };
        let backfill = l7r_gate_core::spec_dir::rel_at(tree, to, backfill_parts::FEATURE);
        let (paths, removed) = (
            listed("--diff-filter=ACDMRTUXB")?,
            listed("--diff-filter=D")?,
        );
        // a file moved adds no line but those its move changed, and the title and rule of a task whose file it closed
        let mut in_specs = lines('+', "specs", "-M")?;
        for path in finished(&paths, &removed) {
            let text = must_raw(tree, &["show", &format!("{to}:{path}")])?;
            let said = |l: &&str| l.starts_with("title: ") || l.starts_with("rule: ");
            in_specs.extend(text.lines().filter(said).map(str::to_owned));
        }
        let kept = lines('+', &backfill, "--no-renames")?;
        let lost = lines('-', &backfill, "--no-renames")?;
        Ok(Self {
            paths,
            removed,
            in_specs: in_specs.join("\n"),
            outside: lines('+', ":(exclude)specs", "-M")?.join("\n"),
            passed_over_lost: lost
                .iter()
                .any(|l| l.starts_with("- ") && !kept.contains(l)),
        })
    }

    // Whether a line the move adds outside `specs/` names an ident of a coverage row that `to` has no directory of, or a rule that its
    // ident's card there does not name. The check reads the whole tree for some fifteen CPU-seconds, and the session files a ledger row
    // for most notes it keeps, so the names are looked up first.
    fn unnamed(&self, tree: &Path, to: &str) -> Result<bool, String> {
        let named: BTreeSet<String> = self.outside.lines().flat_map(covering).collect();
        for name in named {
            let dir = format!("{to}:{}", ident_dir(&name));
            if git(tree, &["cat-file", "-e", &dir])?.0 != 0 {
                return Ok(true);
            }
        }
        for found in RULE.captures_iter(&self.outside).map_while(Result::ok) {
            let card = format!("{to}:{}/CLAUDE.md", ident_dir(&found[1]));
            let (rc, text) = git(tree, &["show", &card])?;
            if rc == 0 && !text.contains(&format!("`{}`", &found[2])) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    // Whether the move, to commit `to`, can turn `row` red.
    fn asks(&self, row: Row, tree: &Path, to: &str) -> Result<bool, String> {
        // what a page points at is asked to stand, whatever its words
        let gone =
            |found: Moved<'_>, within: &[&str]| named(tree, to, &self.removed, found, within);
        let edited = BTreeSet::new();
        let has = |of: &dyn Fn(&str) -> bool| self.paths.iter().any(|p| of(p));
        Ok(match row {
            Row::Idents => {
                has(&|p| p.ends_with("self-assessment.md"))
                    || MARKER.is_match(&self.in_specs).unwrap_or(true)
                    || self.outside.contains("PROCESS:")
                    || self.unnamed(tree, to)?
                    || gone(Moved::ByNumber(&edited), &["docs/process"])?
            }
            Row::Attributions => gone(Moved::ByPath, &["research", "rust", "docs"])?,
            Row::Money => self.passed_over_lost,
            Row::Register => has(&|p| {
                p.starts_with("docs/process/audits/")
                    || p.starts_with(measurements::OLD)
                    || measurements::unit(p).is_some()
            }),
        })
    }
}

// A process decision's directory, from the root.
fn ident_dir(name: &str) -> String {
    format!("docs/process/{name}")
}

// The idents a ledger row says its item is covered by; none for a line that is no row.
fn covering(line: &str) -> Vec<String> {
    let row: Value = serde_json::from_str(line).unwrap_or_default();
    let by = row["by"].as_array().into_iter().flatten();
    by.filter_map(Value::as_str).map(str::to_owned).collect()
}

// How a check finds a feature's file that only moved, its feature closed or reopened, by what a page wrote before: such words are not
// looked for ([`sought`]).
#[derive(Clone, Copy)]
pub(super) enum Moved<'a> {
    // By its feature's number (`F498/request.md`) alone, its old path finding nothing. A file of the set is looked for all the same: its
    // words are others where it stands now, and the check reads them.
    ByNumber(&'a BTreeSet<String>),
    // By its old path as well (`spec_dir::found`), and only its being there is asked.
    ByPath,
}

// Whether a file `at` holds under one of `within` names one of `paths`, or a directory above one that `at` no longer has, by its path
// or by its feature's number, `moved` saying which of them the check finds where they stand now.
pub(super) fn named(
    tree: &Path,
    at: &str,
    paths: &[String],
    moved: Moved<'_>,
    within: &[&str],
) -> Result<bool, String> {
    if paths.is_empty() {
        return Ok(false);
    }
    let words = sought(paths, moved, &Files::of(tree, at)?);
    // every path only moved and is found where it stands; and git, given no words, would look for `at` itself in the work tree
    if words.is_empty() {
        return Ok(false);
    }
    let mut args = vec!["grep", "-q", "-I", "-F"];
    args.extend(words.iter().flat_map(|w| ["-e", w]));
    args.extend([at, "--"]);
    args.extend(within);
    // 1 is no match; anything else is git's own failure, on which the check is asked
    Ok(git(tree, &args)?.0 != 1)
}

// The words [`named`] looks for, `files` those of its commit. A word that another stands at the head of is left out, since git looks for each
// anywhere in a line: a feature moved whole is its directory's name alone, not its hundreds of files, which took git 40 s.
fn sought(paths: &[String], moved: Moved<'_>, files: &Files) -> BTreeSet<String> {
    let mut names: BTreeSet<&str> = paths.iter().map(String::as_str).collect();
    for path in paths {
        for (cut, _) in path.rmatch_indices('/') {
            let dir = &path[..cut];
            if names.contains(dir) || files.holds(dir) {
                break;
            }
            names.insert(dir);
        }
    }
    let stands = |n: &str| {
        spec_dir::feature_of(n).is_some_and(|(feature, file)| {
            let places = spec_dir::places(feature, file);
            places.iter().any(|p| files.holds(p.trim_end_matches('/')))
        })
    };
    let mut all = BTreeSet::new();
    for name in names {
        let found = stands(name);
        if !(found && matches!(moved, Moved::ByPath)) {
            all.insert(name.to_owned());
        }
        if !found || matches!(moved, Moved::ByNumber(edited) if edited.contains(name)) {
            all.insert(numbered(name, Reader::Human, &|_| false));
        }
    }
    let headed = |w: &String| w.match_indices('/').any(|(cut, _)| all.contains(&w[..cut]));
    all.iter().filter(|w| !headed(w)).cloned().collect()
}

// What `row`'s check refuses of the tree at `at`, its delta read against `base`; `tree` the clone whose gate answers.
fn said(row: Row, tree: &Path, at: &Path, base: &str) -> Result<Vec<String>, String> {
    let root = at.to_string_lossy().into_owned();
    let check = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        delta_base::with(base, || l7r_gate_checks::checks::cli(&args, at))
    };
    Ok(match row {
        // An ident's generated `refs.json` is left out: `staging`'s is written by the filing's own door and `develop`'s by the lay
        // (`fast_track/refs.rs`), and a close-out's fix round must start on `develop` whatever a list there says.
        Row::Idents => refused(&check(&["process-idents", &root]), &|l| {
            !l.contains(" problem(s); ") && !l.contains("make process-refs IDENT=")
        }),
        Row::Attributions => refused(&check(&["gm-attributions", &root]), &|_| true),
        // its refusals and each entry malformed, not the skeleton of an entry it prints beside them
        Row::Register => refused(&check(&["audit-register", "--delta", &root]), &|l| {
            l.contains("REFUSED") || l.starts_with("audit-register: docs/process/audits/")
        }),
        Row::Money => money(tree, at)?,
    })
}

// A check's refusals, a line each, those `own` takes for its count left out; none where it passed.
fn refused(reply: &Reply, own: &dyn Fn(&str) -> bool) -> Vec<String> {
    if reply.code == 0 {
        return Vec::new();
    }
    let lines = reply.stderr.lines().filter(|l| !l.is_empty() && own(l));
    lines.map(str::to_owned).collect()
}

// The record's amounts of money owed a decision at `at`. The command stands in another program of the gate, so the launcher of `tree`
// is asked for it.
fn money(tree: &Path, at: &Path) -> Result<Vec<String>, String> {
    let launcher = tree.join("scripts/gates/l7r-gate.sh");
    let done = l7r_gate_core::spawn::output(
        Command::new(&launcher)
            .args(["record", "money-candidates", "--check"])
            .current_dir(at),
    )
    .map_err(|e| format!("{}: {e}", launcher.display()))?;
    if done.status.success() {
        return Ok(Vec::new());
    }
    let amounts = String::from_utf8_lossy(&done.stdout).into_owned();
    if amounts.is_empty() {
        let why = String::from_utf8_lossy(&done.stderr).trim().to_owned();
        return Err(format!("the record's money check did not run: {why}"));
    }
    let owed = "neither marked for the tooltip nor passed over: mark it, or keep its line in feature 413's backfill.md";
    let rows = amounts.lines().filter(|l| !l.is_empty());
    Ok(rows
        .map(|l| format!("money-candidates: {l} - {owed}"))
        .collect())
}

// What the move `from` -> `to` of `staging` brings one of these rows to refuse, a line each; none where it can trip none. The audit
// register is asked of the filing already (`register.rs`).
pub(super) fn brought(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    of(
        &[Row::Idents, Row::Attributions, Row::Money],
        tree,
        from,
        to,
    )
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.filing_asked
// [`brought`] of a move of `develop`, the audit register asked too: an entry may stand on `staging` alone.
pub(super) fn brought_to_develop(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let rows = [Row::Idents, Row::Attributions, Row::Money, Row::Register];
    of(&rows, tree, from, to)
}

fn of(rows: &[Row], tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let change = Change::read(tree, from, to)?;
    let mut asked = Vec::new();
    for row in rows {
        if change.asks(*row, tree, to)? {
            asked.push(*row);
        }
    }
    let found = asked_at(&asked, tree, to, from)?;
    let red: Vec<Row> = found.iter().map(|(row, _)| *row).collect();
    let stood = asked_at(&red, tree, from, from)?;
    Ok(found
        .into_iter()
        .flat_map(|(row, lines)| {
            let was = stood.iter().find(|(r, _)| *r == row);
            introduced(lines, was.map_or(&[], |(_, lines)| lines))
        })
        .collect())
}

// Each of `rows` that refuses commit `commit`, with its lines, in one scratch tree; no tree made where `rows` is empty.
fn asked_at(
    rows: &[Row],
    tree: &Path,
    commit: &str,
    base: &str,
) -> Result<Vec<(Row, Vec<String>)>, String> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let aside = standing(tree, commit)?;
    let mut out = Vec::new();
    for row in rows {
        let lines = said(*row, tree, aside.at(), base)?;
        if !lines.is_empty() {
            out.push((*row, lines));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
