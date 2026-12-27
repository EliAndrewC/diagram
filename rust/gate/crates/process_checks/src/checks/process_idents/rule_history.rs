// WHAT WAS TRIED BEFORE AT A PROCESS RULE: `make rule-history RULE=<IDENT>.<rule> [FILES="<paths>"]`. It prints the heading and the
// `Reopens` line of each history entry to look at, newest first, so that a further attempt at a rule is told from a first one, and learns
// why the one before was not enough. It judges nothing.
//
// TWO PARTS. To read first: each entry that names the rule, in its own decision or another's, and each of any decision that shares a
// reviewer note (`RN-253`) or a task with one of those, since an attempt at the same trouble often stands in another decision's history
// under a rule of its own. Near: the decision's other entries, and those that name a rule cited in the files named.
//
// An entry's notes and tasks are those its heading names. Read from its whole text, they gave 24 entries for one
// rule in place of 14, the rest by tasks that an entry names only in passing.
//
// A shared note counts the tasks its own text names: without that, an attempt the note itself tells of is missed. ONE STEP is taken and no
// more: two reach entries that have nothing to do with the rule.
//
// A rule that no card names is looked for all the same, since a new one is asked about before it is written.
//
// WHAT AN ANSWER LEFT OUT (`left_out.rs`): asked by `make decide`, it prints of the same entries those that the answers do not name.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_plan::plan::rule::{card, card_path, cited, split};

use super::{capture, history, named, DIR};
use crate::checks::{git_text, Outcome};

mod left_out;

const USAGE: &str =
    "usage: make rule-history RULE=<IDENT>.<rule> [FILES=\"<the files the task names>\"] [HISTORIES=<a bundle's copy of the cards and histories>]\n";

static NOTE: LazyLock<Regex> =
    LazyLock::new(|| l7r_text::regex::build(r"\bRN-\d+\b").unwrap_or_else(|e| unreachable!("{e}")));
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\b20\d\d-\d\d-\d\d\b").unwrap_or_else(|e| unreachable!("{e}"))
});

// One entry of a decision's history: its decision, where it stands, its heading, its text whole on one line, and its `Reopens` lines.
struct Entry {
    ident: String,
    at: String,
    heading: String,
    text: String,
    reopens: Vec<String>,
}

impl Entry {
    // The last day its heading gives, "" where it gives none.
    fn day(&self) -> &str {
        let days = DATE.find_iter(&self.heading).map_while(Result::ok);
        days.map(|m| m.as_str()).max().unwrap_or_default()
    }

    // Does it name `rule` of `ident`: cited whole anywhere, or bare in backticks in the decision's own history?
    fn names(&self, ident: &str, rule: &str) -> bool {
        let whole = format!("{ident}.{rule}");
        super::rules::in_line(ident, &self.text).contains(&whole)
            || (self.ident == ident && self.text.contains(&format!("`{rule}`")))
    }

    // The reviewer notes and the tasks its heading names, which are those it came from; its text names others in passing.
    fn sources(&self) -> BTreeSet<String> {
        let mut all = tasks(&self.heading);
        let notes = NOTE.find_iter(&self.heading).map_while(Result::ok);
        all.extend(notes.map(|m| m.as_str().to_owned()));
        all
    }
}

// The tasks `text` names, `477 T486` or `S1509`.
fn tasks(text: &str) -> BTreeSet<String> {
    let all = capture::ids(text).into_iter();
    all.map(|(_, _, id)| id.trim_start_matches("standalone ").to_owned())
        .collect()
}

// The entries of the text of the file `at`, each from its `## ` heading to the next.
fn entries(ident: &str, at: &str, text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    // whether the line before is of a `Reopens` bullet, which a wrapped line goes on
    let mut open = false;
    for (n, line) in text.lines().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            open = false;
            out.push(Entry {
                ident: ident.to_owned(),
                at: format!("{at}:{}", n + 1),
                heading: heading.trim().to_owned(),
                text: heading.trim().to_owned(),
                reopens: Vec::new(),
            });
            continue;
        }
        let Some(entry) = out.last_mut() else {
            continue;
        };
        let words = line.trim();
        entry.text.push(' ');
        entry.text.push_str(words);
        if let Some(case) = words.strip_prefix("- **Reopens**:") {
            entry.reopens.push(case.trim().to_owned());
            open = true;
        } else if words.is_empty() || words.starts_with("- ") {
            open = false;
        } else if let Some(case) = entry.reopens.last_mut().filter(|_| open) {
            case.push(' ');
            case.push_str(words);
        }
    }
    out
}

// Every entry of every decision, newest first; of one day, as their files have them.
fn all(root: &Path) -> Vec<Entry> {
    let mut idents: Vec<String> = std::fs::read_dir(root.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    idents.sort();
    let mut out = Vec::new();
    for ident in idents {
        for (rel, text) in history::files(&root.join(DIR).join(&ident)) {
            out.extend(entries(&ident, &format!("{DIR}/{ident}/{rel}"), &text));
        }
    }
    out.sort_by(|a, b| b.day().cmp(a.day()));
    out
}

// The rules that `files`, paths or folders of `root`, cite on a `PROCESS:` line.
fn beside(root: &Path, files: &[String]) -> BTreeSet<(String, String)> {
    if files.is_empty() {
        return BTreeSet::new();
    }
    let mut args = vec!["grep", "-h", "-I", "--untracked", "PROCESS:", "--"];
    args.extend(files.iter().map(String::as_str));
    cited(&git_text(root, &args))
}

// The notes and tasks of the entries that name the rule, with the tasks those notes' own texts name.
fn shared(root: &Path, naming: &[&Entry]) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = naming.iter().flat_map(|e| e.sources()).collect();
    let told: Vec<String> = out
        .iter()
        .filter(|id| id.starts_with("RN-"))
        .filter_map(|id| named::note(root, id))
        .map(|(_, text)| text)
        .collect();
    for text in told {
        out.extend(tasks(&text));
    }
    out
}

// Why an entry of the rule's own decision is near.
const SAME: &str = "the same decision";

// One entry as it is printed, with why it is there.
fn printed(e: &Entry, why: &str) -> String {
    let mut md = format!("- {}: {} [{why}] {}\n", e.ident, e.heading, e.at);
    for case in &e.reopens {
        let _ = writeln!(md, "  Reopens: {case}");
    }
    md
}

// `--rule-history --left-out TASK ANSWERS <IDENT>.<rule> ROOT [FILE ...]`: `left_out.rs`.
//
// `--rule-history [--histories DIR] <IDENT>.<rule> ROOT [FILE ...]`. The cards and histories are read under DIR where one is given, a copy
// that a review's bundle holds; the reviewer notes and the files' citations are the root's all the same.
pub(super) fn cli(args: &[String]) -> Outcome {
    let (answered, args) = match args {
        [flag, task, said, rest @ ..] if flag == left_out::FLAG => (Some((task, said)), rest),
        _ => (None, args),
    };
    let (from, args) = match args {
        [flag, dir, rest @ ..] if flag == "--histories" => (Some(Path::new(dir)), rest),
        _ => (None, args),
    };
    let [cite, root, files @ ..] = args else {
        return Outcome::usage(USAGE);
    };
    let Some((ident, rule)) = split(cite) else {
        return Outcome::usage(USAGE);
    };
    let root = Path::new(root);
    let from = from.unwrap_or(root);
    Outcome::out(match answered {
        Some((task, said)) => left_out::report(root, (ident, rule), files, (task, said)),
        None => report(root, from, (ident, rule), files),
    })
}

// The entries to read first and those near, each with why it is there.
type Parts<'e> = (Vec<(&'e Entry, String)>, Vec<(&'e Entry, String)>);

// `entries` parted for the rule: those to read first and those near.
fn parted<'e>(
    root: &Path,
    entries: &'e [Entry],
    (ident, rule): (&str, &str),
    files: &[String],
) -> Parts<'e> {
    let naming: Vec<&Entry> = entries.iter().filter(|e| e.names(ident, rule)).collect();
    let shared = shared(root, &naming);
    let beside = beside(root, files);
    let (mut first, mut near) = (Vec::new(), Vec::new());
    for e in entries {
        let of: Vec<String> = e.sources().intersection(&shared).cloned().collect();
        if e.names(ident, rule) {
            first.push((e, "names the rule".to_owned()));
        } else if !of.is_empty() {
            first.push((e, format!("shares {}", of.join(", "))));
        } else if e.ident == ident {
            near.push((e, SAME.to_owned()));
        } else if let Some((i, r)) = beside.iter().find(|(i, r)| e.names(i, r)) {
            near.push((e, format!("names {i}.{r}, cited in the files")));
        }
    }
    (first, near)
}

fn report(root: &Path, from: &Path, (ident, rule): (&str, &str), files: &[String]) -> String {
    let entries = all(from);
    let (first, near) = parted(root, &entries, (ident, rule), files);
    let mut md = format!("rule-history: {ident}.{rule}\n{}", place(from, ident, rule));
    if !entries.iter().any(|e| e.names(ident, rule)) {
        md.push_str("No history entry names it.\n");
    }
    for (title, of) in [
        ("TO READ FIRST, the entries that name the rule or share a reviewer note or a task with one that does", first),
        ("NEAR, the decision's other entries and those naming a rule the files cite", near),
    ] {
        let _ = write!(md, "\n{title}: {}\n{}", of.len(), shown(&of));
    }
    md
}

// `of` as it is printed.
fn shown(of: &[(&Entry, String)]) -> String {
    of.iter().map(|(e, why)| printed(e, why)).collect()
}

// What is said of a rule that stands on no card, "" for one that does.
fn place(root: &Path, ident: &str, rule: &str) -> String {
    let path = card_path(ident);
    match std::fs::read_to_string(root.join(&path)) {
        Err(_) => format!("No decision {DIR}/{ident}/ stands: a new one, or a wrong name.\n"),
        Ok(text) if !card(&text).iter().any(|(name, _)| name == rule) => {
            format!("{path} names no such rule: a new one, or a wrong name.\n")
        }
        Ok(_) => String::new(),
    }
}

#[cfg(test)]
mod tests;
