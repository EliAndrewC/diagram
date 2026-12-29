// `ledger-hooks`: A `git commit` STAGING THE REVIEW LEDGER WITH A ROW SHORT OF ITS CHECK, ITS CLASS OR ITS COST IS REFUSED, so "is the
// review pulling its weight" is answered by a total, not an impression. Check passes with no row are told of at a commit, never refused
// there. A command that appends a row and commits is judged on the ledger as it will be committed. `LEDGER_LINT_OK` with a reason is the
// escape.
//
// The lint and the cost are `karo_records::ledger`, called in process, the one implementation the gate's commands build on too. What is
// owed is asked of the gate by command (`reviews ledger-owed`), since the guard crate cannot depend on the gate's. That listing refuses
// nothing and takes many seconds under load, so a commit waits for it a moment at most and a later one shows its words ([`owed`]).

use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{notice_once, Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_os::tool::{ask, ask_git_private};
use karo_records::ledger::cost::last_cells;
use karo_records::ledger::problems;
use karo_text::shape::shlex;
use karo_text::spelled::{names, GIT_VALUED};

mod apart;
use apart::ask_gate_apart;

// The guard.
pub const GUARD: Guard = Guard {
    name: "ledger-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// The review ledger's folder of month files; a staged path under it is one of them.
const LEDGER: &str = karo_records::ledger::folder::DIR;
// A path under the folder, so `.tooling/logs/review-ledger-r0.json` beside it is no match.
const UNDER: &str = ".tooling/logs/review-ledger/";
// The other names `make append` takes for the ledger and routes into the folder: where the folder stood before 503 T67, and the single
// file it once was.
const ONCE: [&str; 3] = [
    ".tooling/logs/review-ledger.md",
    "docs/records/review-ledger",
    "docs/records/review-ledger.md",
];

// The last words of a listing that was slow, in the git common directory, so that a commit in any tree shows them.
const KEPT: &str = "ledger-owed.kept";
// A knob, a GUESS: how long those words are the notice and no listing runs. Under load a listing took 6 to 21 s, and an hour
// is short beside the days a row is owed.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.slow_listing_told_late
const KEPT_FOR: Duration = Duration::from_secs(3600);
// A knob, a GUESS: how long a commit waits for a listing. Enough for one on an idle machine, little for whoever waits.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.slow_listing_told_late
const WAIT: Duration = Duration::from_secs(1);

// What one decision reads.
pub(crate) struct Ctx {
    pub here: PathBuf,
    pub tree: PathBuf,
    // Where the agents' transcripts are (`~/.claude/projects`), for a row's cost cells.
    pub projects: PathBuf,
    // How long the listing of what is owed is waited for.
    pub wait: Duration,
}

impl Ctx {
    // The gate's wrapper: the repository's own copy, else this tree's, else the running build's.
    fn gate(&self, root: &str) -> PathBuf {
        let name = "scripts/gates/karo-gate.sh";
        let own = Path::new(root).join(name);
        if own.is_file() {
            own
        } else {
            karo_os::kept_build::launcher(&self.tree)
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
    // entry is stale, and another call's commit in the tree dies on that lock.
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
            } else if GIT_VALUED.contains(&words[j].as_str()) && j + 1 < words.len() {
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
    if line.is_empty() || !(file.ends_with(LEDGER) || ONCE.iter().any(|f| file.ends_with(f))) {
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

// Each measured row short of a cell, named by its month file and line - a line number of the joined folder would point at no file -
// then the row this command appends. A month file that cannot be read is an error naming it.
fn short_rows(folder: &Path, row: Option<&str>) -> std::io::Result<Vec<String>> {
    // each named by its path from the clone's root, so its reader opens the row without searching
    let mut out: Vec<String> = karo_records::ledger::folder::problems(folder)?
        .into_iter()
        .map(|p| format!("{LEDGER}/{p}"))
        .collect();
    if let Some(r) = row {
        let text = format!("{}\n{r}\n", karo_records::ledger::MEASURED_HEADING);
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
            || has(&ONCE)
            || has(&[
                " -A ",
                " --all ",
                " -u ",
                " . ",
                " .tooling ",
                " .tooling/ ",
                " .tooling/logs ",
                " .tooling/logs/ ",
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

// The git directory that every tree of `root`'s repository shares.
fn common_of(root: &Path) -> PathBuf {
    karo_text::layout::common_dir(root).unwrap_or_else(|| root.join(".git"))
}

// What the commit is told is owed: the count and the commands; empty where it is told nothing.
//
// The listing runs in a child that outlives the hook. One that ends in time is shown and leaves nothing kept. For one that does not,
// the file it will write its words into stands empty meanwhile, so the commits until then start no second one. A stale binary words the
// notice as well as a fresh one, so none is built for it.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.commit_told, CHECK_PASS_OWES_LEDGER_ROW.slow_listing_told_late
fn owed(root: &Path, ledger: &Path, c: &Ctx) -> String {
    let kept = common_of(root).join(KEPT);
    let written = std::fs::metadata(&kept).and_then(|m| m.modified());
    if written.is_ok_and(|t| t.elapsed().is_ok_and(|age| age < KEPT_FOR)) {
        let words = std::fs::read_to_string(&kept).unwrap_or_default();
        return words.trim_end().to_owned();
    }
    let _ = std::fs::write(&kept, "");
    let gate = c.gate(&root.to_string_lossy());
    let path = ledger.to_string_lossy();
    let args = ["reviews", "ledger-owed", "--ledger", &path, "--brief"];
    let Some(words) = ask_gate_apart(root, &gate, &args, &kept, c.wait) else {
        return String::new();
    };
    let _ = std::fs::remove_file(&kept);
    words
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    let tree =
        std::env::var("KARO_GUARD_TREE").map_or_else(|_| here.clone(), karo_base::kept_tree::files);
    let projects = Path::new(&std::env::var("HOME").unwrap_or_default()).join(".claude/projects");
    judge(
        event,
        session,
        &Ctx {
            here,
            tree,
            projects,
            // a hook suite's own, since its cases read the words of the listing at the commit itself, whatever the load
            wait: karo_text::env::opt("KARO_LEDGER_OWED_WAIT_SECS")
                .and_then(|s| s.parse().ok())
                .map_or(WAIT, Duration::from_secs),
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

// The refusal of a ledger whose rows `bad` are short.
fn short_text(bad: &[String]) -> String {
    let bad: Vec<String> = bad.iter().map(|l| format!("  {l}")).collect();
    let bad = bad.join("\n");
    format!(
        "\nBLOCKED: the review ledger's measured table has a row short of a cell.\n{bad}\n\n\
Each row needs CHECK, CLASS (geometric | judgment | paperwork | nothing), whether the author missed it, and WALL\n\
and TOKENS from:\n\n    make review-cost AGENT=<the agent id>\n\n\
A row that genuinely cannot carry a cell: LEDGER_LINT_OK=\"<reason: 2+ words, 8+ characters>\" in the command.\n"
    )
}

// The refusal of a ledger with a month file that could not be read, which `e` names.
fn unread_text(e: &std::io::Error) -> String {
    format!(
        "\nBLOCKED: a file of the review ledger could not be read, so its rows were not checked.\n  {LEDGER}/{e}\n\n\
Mend the file and commit again. To commit it unread: LEDGER_LINT_OK=\"<reason: 2+ words, 8+ characters>\" in the command.\n"
    )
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
    let mut out = Vec::new();
    // a command that appends a row is told nothing: the ledger on disk lacks that row still, so its pass would be named as owed. The
    // next commit is told of any other
    let told = if row.is_none() {
        owed(Path::new(&root), &judged, c)
    } else {
        String::new()
    };
    if !told.is_empty() {
        // once a session while its words are unchanged; an agent's commits share its session's id, and are told apart by its own
        // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.notice_once_unchanged
        let said = karo_base::once::file(&common_of(Path::new(&root)), &event.input);
        let key = format!("ledger-owed {}", field(&event.input, "agent_id"));
        out = notice_once(said.as_deref(), key.trim_end(), &told, told.clone());
    }
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_complete
    if stages_ledger(cmd, &root, row.is_some(), c) {
        let refusal = match short_rows(&judged, row.as_deref()) {
            Ok(bad) if bad.is_empty() => None,
            Ok(bad) => Some(("ledger-row-short", short_text(&bad))),
            // whether its rows are whole cannot be told, so it is refused as unread, never as a short row
            Err(e) => Some(("ledger-unreadable", unread_text(&e))),
        };
        if let Some((rule, text)) = refusal {
            log::fire("ledger", "blocked", &shown, rule, &event.input, session);
            out = vec![Answer::Refuse(text)];
        }
    }
    out
}

#[cfg(test)]
mod tests;
