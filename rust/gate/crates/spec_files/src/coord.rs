// A coordination file read and written by line - `make lines` and `make append`:
//
// ```text
// karo-gate coord lines <file> <regex>   the matching lines, numbered, at most MAX, then how many were shown of how many
// karo-gate coord append <file>          appends $LINE as one line (the file made if needed); prints only where
// ```
//
// WHY. A group's handoff or a checks report grows long, and every read of one stays in the session's context and is paid
// for again on every later turn, mostly to add one line. So a session reads only its own lines and appends without reading.
//
// The line to append comes from the ENVIRONMENT (`make` exports its command-line variables to the recipe), not from an argument pasted
// into the recipe, so quotes and `$` in it survive. A relative FILE is taken from the directory `make` ran in, else from the repository
// root, so the same command works from the root or a subdirectory.
//
// A ledger row's lint (`karo_records::ledger`) and its cost cells (the `reviews` crate) are asked in process. KEY is read by
// `fancy_regex`, and a pattern it refuses is refused in its own words; [`py_pattern`] mends one spelling, `\Z`.

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

use karo_gate_core::record::reply;
use karo_gate_core::Reply;
use karo_records::features::{py_name, py_parent, py_path, splitlines};
use karo_text::py_text::strip;

mod handoff;

// Lines shown at most: a KEY that matches more is too wide, and the count says so.
// PROCESS: GUESS
pub const MAX: usize = 80;
// The review ledger's measured table, under whose heading a row is linted.
const MEASURED_HEADING: &str = "## Review checks, measured (feature 294 on)";

// What a run reads of its process, handed in so a test runs in a scratch tree.
pub struct Env<'a> {
    // The directory `make` ran in.
    pub cwd: PathBuf,
    // A variable of the environment (`LINE`, `AGENT`, `HOME`).
    pub var: &'a dyn Fn(&str) -> Option<String>,
}

// FILE as given: absolute; else under the directory make ran in if it (or its parent directory) is there; else under the repository
// root.
#[must_use]
pub fn resolve(name: &str, cwd: &Path) -> PathBuf {
    let p = py_path(name);
    if p.is_absolute() {
        return p;
    }
    let here = cwd.join(&p);
    if here.exists() || py_parent(&here).is_dir() {
        return here;
    }
    let top = karo_gate_core::record::repo::git(cwd, &["rev-parse", "--show-toplevel"]);
    let top = strip(&top);
    if top.is_empty() {
        here
    } else {
        Path::new(top).join(p)
    }
}

// KEY in the regex crate's spelling where Python's differs: `\Z`, Python's end of the text, is `\z`, and the crate refuses `\Z`. An
// escaped backslash is kept as it is.
fn py_pattern(key: &str) -> String {
    let mut out = String::new();
    let mut chars = key.chars();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '\\' {
            match chars.next() {
                Some('Z') => out.push('z'),
                Some(n) => out.push(n),
                None => {}
            }
        }
    }
    out
}

// The output of `make lines`: each matching line as `<number>: <text>`, then the count line.
//
// # Errors
//
// The file cannot be read (`Err(Ok(why))`), or KEY is no regular expression (`Err(Err(why))`).
pub fn lines(path: &Path, key: &str) -> Result<Vec<String>, Result<String, String>> {
    let text = karo_records::features::read_text(path).map_err(Ok)?;
    let all = splitlines(&text);
    let rx = karo_text::regex::build(&py_pattern(key)).map_err(|e| Err(e.to_string()))?;
    let hits: Vec<String> = all
        .iter()
        .enumerate()
        .filter(|(_, ln)| rx.is_match(ln).unwrap_or(false))
        .map(|(n, ln)| format!("{}: {ln}", n + 1))
        .collect();
    let mut out: Vec<String> = hits.iter().take(MAX).cloned().collect();
    out.push(format!(
        "({} of {} lines shown)",
        hits.len().min(MAX),
        all.len()
    ));
    if hits.len() > MAX {
        out.push(format!("({} more matched - narrow KEY)", hits.len() - MAX));
    }
    Ok(out)
}

// Append ONE line, never reading the file but its last byte; a newline first only if the file does not already end with one.
//
// # Errors
//
// What the directory's making, the open or the write raised.
pub fn append(path: &Path, line: &str) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    std::fs::create_dir_all(py_parent(path)).map_err(fail)?;
    let mut fh = std::fs::OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)
        .map_err(fail)?;
    let end = fh.seek(SeekFrom::End(0)).map_err(fail)?;
    let mut lead = "";
    if end > 0 {
        let mut last = [0u8];
        fh.seek(SeekFrom::End(-1)).map_err(fail)?;
        fh.read_exact(&mut last).map_err(fail)?;
        lead = if last[0] == b'\n' { "" } else { "\n" };
    }
    fh.write_all(format!("{lead}{}\n", line.trim_end_matches('\n')).as_bytes())
        .map_err(fail)
}

// The tree's top where `path` names the review ledger in it: its folder `.tooling/logs/review-ledger`, `docs/records/review-ledger`
// where the folder stood before 503 T67, or `review-ledger.md` beside either, names an append routes into the folder.
fn ledger_root(path: &Path) -> Option<PathBuf> {
    let logs = py_parent(path);
    let above = py_parent(&logs);
    let within = [(".tooling", "logs"), ("docs", "records")]
        .contains(&(py_name(&above).as_str(), py_name(&logs).as_str()));
    (within && matches!(py_name(path).as_str(), "review-ledger" | "review-ledger.md"))
        .then(|| py_parent(&above))
}

#[must_use]
pub fn is_ledger(path: &Path) -> bool {
    ledger_root(path).is_some()
}

// A review-ledger row judged by the ledger's own lint BEFORE it is appended: in `make append ... && git commit` the commit's ledger hook
// judges the ledger before the row exists, so a wrong row would be committed unseen. Any other file: nothing to judge. The row is judged
// under the measured table's heading, since the lint reads the rows under it alone.
#[must_use]
pub fn ledger_row_problems(path: &Path, line: &str) -> Vec<String> {
    if !is_ledger(path) {
        return Vec::new();
    }
    karo_records::ledger::problems(&format!("{MEASURED_HEADING}\n{line}\n"))
        .iter()
        .map(|p| p.split_once(": ").map_or(p.as_str(), |(_, r)| r).to_owned())
        .collect()
}

// A ledger row closed with its cost cells: `line` (its cells up to `acted on`) then `wall | tokens |`.
#[must_use]
pub fn with_cost(line: &str, cells: &str) -> String {
    let head = line.trim_end_matches(karo_text::py_text::is_space);
    let bar = if head.ends_with('|') { "" } else { " |" };
    format!("{head}{bar} {cells} |")
}

// The cost cells of the latest return of review agent `agent`, as `karo-gate reviews review-cost --last` gives them, asked in process.
//
// WHY: a session that composed the cells through a shell variable (`C=$(make review-cost ...)`, then `LINE="... $C |"`) would have its
// row judged by the ledger hook before the shell expands it. The hook would refuse the whole command, and everything else in it would go
// undone.
//
// # Errors
//
// The cost's own message, or that there is none.
pub fn agent_cells(agent: &str, home: &str) -> Result<String, String> {
    let args = ["--agent", agent, "--last"].map(str::to_owned);
    let out = karo_gate_review_ledger::reviews::ledger::cost_cli(&args, home);
    let last = splitlines(strip(&out.stdout))
        .last()
        .map_or_else(String::new, |l| (*l).to_owned());
    if out.code != 0 || last.is_empty() {
        // the cost's own words, else that there is none
        let (why, fallback) = (strip(&out.stderr), format!("no cost for agent {agent}"));
        return Err(Some(why)
            .filter(|w| !w.is_empty())
            .map_or(fallback, str::to_owned));
    }
    Ok(last)
}

const USAGE: &str =
    "usage: karo-gate coord lines <file> <regex> | karo-gate coord append <file>  (the line in $LINE)\n";

// `karo-gate coord lines <file> <regex>` and `coord append <file>`: exit 2 on a refusal (no file, a KEY that is no pattern, no LINE or
// more than one, no cost for AGENT, a ledger row the lint refuses), its words opening `make lines:` or `make append:`, the commands a
// session types.
#[must_use]
pub fn cli(args: &[String], env: &Env) -> Reply {
    match (args.first().map(String::as_str), args.len()) {
        (Some("lines"), 3) => lines_cli(&args[1], &args[2], env),
        (Some("append"), 2) => append_cli(&args[1], env),
        _ => reply(String::new(), USAGE.to_owned(), 2),
    }
}

// An error that ends the command: its message after a `Traceback` line, exit 1.
fn raised(why: &str) -> Reply {
    reply(
        String::new(),
        format!("Traceback (most recent call last):\n  karo-gate coord\n{why}\n"),
        1,
    )
}

fn lines_cli(file: &str, key: &str, env: &Env) -> Reply {
    let path = resolve(file, &env.cwd);
    if !path.is_file() {
        return reply(
            String::new(),
            format!("make lines: no file {}\n", path.display()),
            2,
        );
    }
    match lines(&path, key) {
        Ok(out) => reply(format!("{}\n", out.join("\n")), String::new(), 0),
        Err(Ok(why)) => raised(&why),
        Err(Err(why)) => reply(
            String::new(),
            format!("make lines: KEY is not a regular expression - {why}\n"),
            2,
        ),
    }
}

fn append_cli(file: &str, env: &Env) -> Reply {
    let mut line = (env.var)("LINE").unwrap_or_default();
    if strip(&line).is_empty() || line.trim_matches('\n').contains('\n') {
        return reply(
            String::new(),
            "make append: LINE=<text> is required, and it is ONE line\n".to_owned(),
            2,
        );
    }
    let path = resolve(file, &env.cwd);
    // `make append ... AGENT=<id>`: the row's cost cells filled from the agent's own transcript
    if let Some(agent) = (env.var)("AGENT").filter(|a| !a.is_empty()) {
        match agent_cells(&agent, &(env.var)("HOME").unwrap_or_default()) {
            Ok(cells) => line = with_cost(&line, &cells),
            Err(why) => {
                return reply(
                    String::new(),
                    format!("make append: AGENT={agent} - {why}\n"),
                    2,
                )
            }
        }
    }
    let bad = ledger_row_problems(&path, &line);
    if !bad.is_empty() {
        return reply(
            String::new(),
            format!(
                "make append: the ledger row was NOT appended - {}\n",
                bad.join("; ")
            ),
            2,
        );
    }
    // the review ledger's row goes to the last file of its month (`karo_records::ledger::folder`)
    let written = if let Some(root) = ledger_root(&path) {
        let dir = root.join(karo_records::ledger::folder::DIR);
        let today = karo_os::tool::ask(Path::new("/"), "date", &["+%Y-%m-%d"], "").out;
        karo_records::ledger::folder::append(&dir, &line, &today)
            .map_err(|e| format!("{}: {e}", dir.display()))
            .map(|to| (to, String::new()))
    } else {
        // a feature's handoff rolls its earlier sessions into a part first, where the line would take it to the bar
        handoff::roll(&path, &line)
            .and_then(|part| {
                append(&path, &line)?;
                Ok(part.map_or_else(String::new, |p| {
                    format!("; its earlier sessions rolled into {}", p.display())
                }))
            })
            .map(|rolled| (path.clone(), rolled))
    };
    match written {
        Ok((to, rolled)) => reply(
            format!("appended to {}{rolled}\n", to.display()),
            String::new(),
            0,
        ),
        Err(why) => raised(&why),
    }
}

#[cfg(test)]
mod tests;
