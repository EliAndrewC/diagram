// `ledger-hooks` (feature 294, 371; ported from the shell of the same name, feature 449 T027): A `git commit` STAGING THE REVIEW LEDGER WITH A
// ROW SHORT OF ITS CHECK, ITS CLASS OR ITS COST IS REFUSED, so "is the review pulling its weight" is a total, not an impression (the GM,
// 2026-10-01). Every check pass with no row is named at each commit, never refused there. A command that appends its rows and commits is
// judged on the ledger as it will be committed. `LEDGER_LINT_OK` with a reason is the escape.
//
// Plan T027's decisions: (a) the guard's reading of the command in-process; (b) what a row owes and what is owed were phase-3 tools
// asked by path on a `git commit`. Since feature 449 T83 (`ask:449-T83-scope`) the lint and the cost are `l7r_records::ledger`, called in
// process (the one implementation, which the gate's `reviews ledger-lint` and `review-cost` build on), and what is owed is the gate's
// `l7r-gate reviews ledger-owed`, asked by command as the pair guard asks `l7r-gate reviews` (the guard crate cannot depend on the gate's).

use std::path::{Path, PathBuf};

use crate::guards::discard_hooks::shlex;
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::spelled::names;
use l7r_base::state::field;
use l7r_base::tool::{ask, ask_gate_built, ask_git_private};
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_records::ledger::cost::last_cells;
use l7r_records::ledger::problems;

// The guard.
pub const GUARD: Guard = Guard {
    name: "ledger-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// The review ledger's folder of month files (484 T04, `l7r_records::ledger::folder`); a staged path under it is one of them.
const LEDGER: &str = l7r_records::ledger::folder::DIR;
// A path under the folder, so `docs/records/review-ledger-r0.json` beside it is no match.
const UNDER: &str = "docs/records/review-ledger/";

// What one decision reads.
pub(crate) struct Ctx {
    pub here: PathBuf,
    pub tree: PathBuf,
    // Where the agents' transcripts are (`~/.claude/projects`), for a row's cost cells.
    pub projects: PathBuf,
}

impl Ctx {
    // The gate's wrapper: the repository's own copy, else this tree's (as the Python tools it runs were found).
    fn gate(&self, root: &str) -> PathBuf {
        let name = "scripts/gates/l7r-gate.sh";
        let own = Path::new(root).join(name);
        if own.is_file() {
            own
        } else {
            self.tree.join(name)
        }
    }

    fn git(&self, root: &str, args: &[&str]) -> String {
        let all: Vec<&str> = ["-C", root]
            .into_iter()
            .chain(args.iter().copied())
            .collect();
        ask(&self.here, "git", &all, "").out
    }

    // [`Ctx::git`] on a private index, for a read of the work tree: a work-tree `git diff` takes the tree's index lock where an
    // entry is stale, and a commit of another call's in the tree dies on it (451 T446).
    fn git_private(&self, root: &str, args: &[&str]) -> String {
        ask_git_private(&self.here, root, args).out
    }
}

// The directory a `git commit` in this command runs in, `.` for none named; None when the command commits nothing.
pub(crate) fn commit_root(cmd: &str) -> Option<String> {
    let words = shlex(cmd).unwrap_or_default();
    for (i, _) in words.iter().enumerate().filter(|(_, w)| names(w, "git")) {
        let (mut j, mut place) = (i + 1, String::new());
        while j < words.len() && words[j].starts_with('-') {
            if words[j] == "-C" && j + 1 < words.len() {
                place.clone_from(&words[j + 1]);
                j += 2;
            } else if words[j] == "-c" && j + 1 < words.len() {
                j += 2;
            } else {
                j += 1;
            }
        }
        if words.get(j).map(String::as_str) == Some("commit") {
            return Some(if place.is_empty() {
                ".".to_owned()
            } else {
                place
            });
        }
    }
    None
}

// The row a `make append` in this command will write to the ledger, cost cells included for `AGENT=`.
fn appended(cmd: &str, c: &Ctx) -> Option<String> {
    let words = shlex(cmd).unwrap_or_default();
    let at = words
        .windows(2)
        .position(|w| w[0] == "make" && w[1] == "append")?;
    let args: Vec<(&str, &str)> = words[at + 2..]
        .iter()
        .take(4)
        .filter_map(|a| a.split_once('='))
        .collect();
    let value = |k: &str| args.iter().find(|(n, _)| *n == k).map_or("", |(_, v)| *v);
    let line = value("LINE");
    let file = value("FILE").trim_end_matches('/');
    // the folder, or the one file's old name, which `make append` routes into it (484 T04)
    if line.is_empty()
        || !(file.ends_with(LEDGER) || file.ends_with("docs/records/review-ledger.md"))
    {
        return None;
    }
    let mut row = line.to_owned();
    if !value("AGENT").is_empty() {
        if let Ok(cost) = last_cells(value("AGENT"), &c.projects) {
            let head = line.trim_end();
            row = format!(
                "{head}{} {cost} |",
                if head.ends_with('|') { "" } else { " |" }
            );
        }
    }
    Some(row)
}

// Each measured row short of a cell, named by its month file and line, then the row this command appends (484 T04: a line number of
// the joined folder would point at no file). A file that cannot be read is an error, naming no row.
fn short_rows(folder: &Path, row: Option<&str>) -> std::io::Result<Vec<String>> {
    // each named by its path from the clone's root, so its reader opens the row without searching
    let mut out: Vec<String> = l7r_records::ledger::folder::problems(folder)?
        .into_iter()
        .map(|p| format!("{LEDGER}/{p}"))
        .collect();
    if let Some(r) = row {
        let text = format!("{}\n{r}\n", l7r_records::ledger::MEASURED_HEADING);
        out.extend(problems(&text).into_iter().map(|p| {
            format!(
                "the row appended: {}",
                p.split_once(": ").map_or(p.as_str(), |(_, w)| w)
            )
        }));
    }
    Ok(out)
}

// Whether this commit stages the ledger: what is staged, what `-a` takes, what the command's own `git add` names.
fn stages_ledger(cmd: &str, root: &str, row: bool, c: &Ctx) -> bool {
    let spaced = format!(" {cmd} ");
    let has = |w: &[&str]| w.iter().any(|x| spaced.contains(x));
    let mut staged = c.git(root, &["diff", "--cached", "--name-only"]);
    if has(&[" -a ", " -am ", " --all "]) {
        staged.push(' ');
        staged += &c.git_private(root, &["diff", "--name-only"]);
    }
    if spaced.contains(" add ")
        && (spaced.contains(LEDGER)
            || has(&[
                " -A ",
                " --all ",
                " -u ",
                " . ",
                " docs ",
                " docs/ ",
                " docs/records ",
                " docs/records/ ",
            ]))
    {
        staged.push(' ');
        staged += &c.git_private(root, &["diff", "--name-only"]);
        if row {
            staged.push(' ');
            staged += UNDER;
        }
    }
    staged.contains(UNDER)
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree = std::env::var("L7R_GUARD_TREE").map_or_else(|_| here.clone(), PathBuf::from);
    let projects = Path::new(&std::env::var("HOME").unwrap_or_default()).join(".claude/projects");
    judge(
        event,
        session,
        &Ctx {
            here,
            tree,
            projects,
        },
    )
}

// The escape's verdict, where it decides the call.
fn escaped(cmd: &str, shown: &str, event: &Event, session: &Session) -> Option<Vec<Answer>> {
    match escape_or_refuse(cmd, "LEDGER_LINT_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "ledger",
                "escaped",
                &why,
                "ledger-lint-ok",
                &event.input,
                session,
            );
            return Some(Vec::new());
        }
        Escape::Refused(text) => {
            log::fire(
                "ledger",
                "blocked",
                shown,
                "LEDGER_LINT_OK-no-reason",
                &event.input,
                session,
            );
            return Some(vec![Answer::Refuse(text)]);
        }
        Escape::None => {}
    }
    None
}

pub(crate) fn judge(event: &Event, session: &Session, c: &Ctx) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    let shown: String = cmd.chars().take(200).collect();
    if !cmd.split("git").skip(1).any(|rest| rest.contains("commit")) {
        return Vec::new();
    }
    if let Some(answers) = escaped(cmd, &shown, event, session) {
        return answers;
    }
    let Some(place) = commit_root(cmd) else {
        return Vec::new();
    };
    let place = if place == "." {
        c.here.to_string_lossy().into_owned()
    } else {
        place
    };
    let root = c.git(&place, &["rev-parse", "--show-toplevel"]);
    if root.is_empty() || !Path::new(&root).join(LEDGER).is_dir() {
        return Vec::new();
    }
    let row = appended(cmd, c);
    let judged = Path::new(&root).join(LEDGER);
    // the ledger as it will read, the month files joined with the row after them, judged from a copy removed when this returns
    // (feature 449 T101)
    let dir = l7r_base::tempdir::TempDir::new("ledger");
    let scratch = dir.join("review-ledger.md");
    let ledger = row.as_ref().map_or(judged.clone(), |r| {
        let body = l7r_records::ledger::folder::read(&judged).unwrap_or_default();
        let _ = std::fs::write(&scratch, format!("{body}{r}\n"));
        scratch.clone()
    });
    let path = ledger.to_string_lossy().into_owned();
    // PROCESS: GUARD_MESSAGE_TERSE.list_capped
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.commit_told
    // a commit's notice: the count, the first row and the command for the rest (451 T170). Asked of the binary there is, never a
    // build (477 T284, `ask_gate_built`): a tree whose gate was stale rebuilt it inside the commit's hook, 45.0 and 49.9 s
    // (2026-12-09), for a notice a stale binary words as well; with no binary the notice is left out
    let owed = ask_gate_built(
        Path::new(&root),
        &c.gate(&root),
        &["reviews", "ledger-owed", "--ledger", &path, "--brief"],
    )
    .out;
    let mut out = Vec::new();
    if !owed.is_empty() {
        out.push(Answer::Notice(owed));
    }
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_complete
    if stages_ledger(cmd, &root, row.is_some(), c) {
        // an unreadable ledger refuses naming no row, as the Python lint's traceback did
        let found = short_rows(&judged, row.as_deref());
        if !found.as_ref().is_ok_and(Vec::is_empty) {
            log::fire(
                "ledger",
                "blocked",
                &shown,
                "ledger-row-short",
                &event.input,
                session,
            );
            let bad = found
                .unwrap_or_default()
                .iter()
                .map(|l| format!("  {l}"))
                .collect::<Vec<_>>()
                .join("\n");
            out = vec![Answer::Refuse(format!(
                "\n\u{1b}[1mBLOCKED: the review ledger's measured table has a row short of a cell.\u{1b}[0m\n{bad}\n\n\
Each row needs CHECK, CLASS (geometric | judgment | paperwork | nothing), whether the author missed it, and WALL\n\
and TOKENS from:\n\n    make review-cost AGENT=<the agent id>\n\n\
A row that genuinely cannot carry a cell: LEDGER_LINT_OK=\"<reason>\" in the command.\n"
            ))];
        }
    }
    let _ = std::fs::remove_file(&scratch);
    out
}

#[cfg(test)]
mod tests;
