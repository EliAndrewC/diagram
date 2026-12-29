// `karo-gate check split-ties --delta ROOT`, a step of `make builder-checks`: refuses a tie that a change adds to the factory's code, of the
// kinds `dependencies`, `paths` and `words` ([`crate::ties`]), and a new code file that the lists place on no side. The four-hourly look at finished
// tasks asks the same of what landed since the look before (the `pace` crate's `pace/new_ties.rs`), since not every change meets the step.
//
// A TIE THAT STOOD IS NOT REFUSED. The change's removed lines are read for the ties they held, and each of those lets one of the same name
// stand on a line the change adds, wherever among the factory's files: a line that moved, was edited or was wrapped anew holds what it held. A
// line taken from any other file lets nothing stand. A tie whose folder or file the change gave another name is the same tie under it.
//
// The sides and the words are those of the tree judged; the removed lines are read by the base's too, where a file that left still had its side. There is no escape: a wrong side or word is put right in the lists, with its reason.
// PROCESS: MAP_DECISIONS_MARKED_APART.new_tie_refused

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_base::diff::{Reader as Diff, Row};
use karo_base::untracked;
use karo_gate_core::record::repo::git_show;
use karo_gate_core::Reply;
use karo_gate_tree::checks::{delta_base, git_z};

use crate::sides::{Lists, Side, DIR};
use crate::source::Source;
use crate::ties::paths::holds;
use crate::ties::place::document;
use crate::ties::{Kind, Reader, Text, Tie};

const USAGE: &str = "usage: karo-gate check split-ties --delta ROOT\n";
// The name its runs are recorded under in the `usage_log`.
pub const USAGE_LOG_TOOL: &str = "check-split-ties";
const KINDS: [Kind; 3] = [Kind::Dependencies, Kind::Paths, Kind::Words];

// A code file that a change touches: the lines it adds, by their numbers in the file as it stands, and those it takes out, by the old
// file's.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Touched {
    added: BTreeSet<usize>,
    removed: BTreeSet<usize>,
    new: bool,
    gone: bool,
}

pub type Change = BTreeMap<String, Touched>;
// A tie and its file.
type Held = (String, Tie);

// What a change adds: ties, each with its file, and new code files on no side.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Added {
    pub ties: Vec<Held>,
    pub unplaced: Vec<String>,
}

// The code files that the diff `text` touches, the documents left out: they hold no tie of the three kinds.
fn touched(text: &str) -> Change {
    let mut diff = Diff::default();
    let mut out = Change::new();
    let mut at = String::new();
    for line in text.split('\n') {
        let row = diff.read(line);
        if let Row::File(both) = row {
            // `a/<path> b/<path>`: with no renames told, the two are one
            at = both.get(2..both.len() / 2).unwrap_or_default().to_owned();
            if !document(&at) {
                out.insert(at.clone(), Touched::default());
            }
        }
        let Some(file) = out.get_mut(&at) else {
            continue;
        };
        match row {
            Row::Added(n, _) => drop(file.added.insert(n)),
            Row::Removed(n, _) => drop(file.removed.insert(n)),
            Row::Other(said) => {
                file.new |= said.starts_with("new file mode");
                file.gone |= said.starts_with("deleted file mode");
            }
            _ => {}
        }
    }
    out
}

// The change of the code files of `repo` between `sides`, one or two of git's trees; none where git cannot say.
#[must_use]
pub fn change(repo: &Path, sides: &[String]) -> Option<Change> {
    let mut args = vec!["-c", "core.quotePath=false", "diff", "--no-renames"];
    args.extend(["--no-color", "--no-ext-diff", "-U0"]);
    args.extend(sides.iter().map(String::as_str));
    args.extend(["--", ".", ":(exclude)docs", ":(exclude)specs"]);
    Some(touched(&git_z(repo, &args)?.concat()))
}

// The ties of the three kinds that `lines` of the file at `path`, whose text is `text`, hold.
fn held(
    reader: &mut Reader,
    path: &str,
    text: &str,
    which: Text,
    lines: &BTreeSet<usize>,
) -> Vec<Held> {
    let ties = reader.ties_on(path, text, which, &|n| lines.contains(&n));
    let ties = ties.into_iter().filter(|t| KINDS.contains(&t.kind));
    ties.map(|t| (path.to_owned(), t)).collect()
}

// What `change`, which begins at the commit `base` of `repo`, adds to the tree that `source` reads.
//
// # Errors
// A list or the names of the tracked files could not be read.
pub fn found(repo: &Path, base: &str, change: &Change, source: &Source) -> Result<Added, String> {
    let mut out = Added::default();
    if change.is_empty() {
        return Ok(out);
    }
    let lists = Lists::from(source)?;
    let new = change
        .iter()
        .filter(|(p, t)| t.new && lists.side(p).is_none());
    out.unplaced = new.map(|(p, _)| p.clone()).collect();
    let ours = |t: &(&String, &Touched)| lists.side(t.0) == Some(Side::Factory);
    let ours: Vec<(&String, &Touched)> = change.iter().filter(ours).collect();
    if ours.iter().all(|(_, t)| t.added.is_empty()) {
        return Ok(out);
    }
    let tracked = source.tracked().ok_or("git lists no files")?;
    // a file that is gone is still what an old line named, and one that git does not track yet what a new line does
    let mut tracked = tracked;
    // git lists them in order
    let more = change.keys().filter(|p| tracked.binary_search(p).is_err());
    let more: Vec<String> = more.cloned().collect();
    tracked.extend(more);
    let mut reader = Reader::of(source, &tracked, &lists)?;
    for (path, t) in ours.iter().filter(|(_, t)| !t.added.is_empty()) {
        let text = source.text(path).unwrap_or_default();
        out.ties
            .extend(held(&mut reader, path, &text, Text::Stands, &t.added));
    }
    // the old text is asked for only where a tie is there to be let stand
    let mut stood = Vec::new();
    let gone = ours.iter().filter(|(_, t)| !t.removed.is_empty());
    let gone: Vec<_> = gone
        .filter(|_| !out.ties.is_empty())
        .map(|(p, t)| (*p, &t.removed, git_show(repo, base, p).unwrap_or_default()))
        .collect();
    for (path, lines, text) in &gone {
        stood.extend(held(&mut reader, path, text, Text::Gone, lines));
    }
    // and read again as the base had its lists and modules: a file that left its crate is on no list now, and no module leads to it
    if !gone.is_empty() {
        let before = Source::Commit(repo.to_owned(), base.to_owned());
        let lists = Lists::from(&before)?;
        let tracked = before.tracked().ok_or("git lists no files at the base")?;
        let mut reader = Reader::of(&before, &tracked, &lists)?;
        for (path, lines, text) in &gone {
            let mut old = held(&mut reader, path, text, Text::Stands, lines);
            // a line lets one tie of a kind stand, however the two readings name it
            old.retain(|(at, t)| {
                let told = |(p, s): &Held| p == at && s.line == t.line && s.kind == t.kind;
                !stood.iter().any(told)
            });
            stood.extend(old);
        }
    }
    let mut left_by = |allowed: &dyn Fn(&Held, &Held) -> bool| {
        out.ties.retain(|tie| {
            let at = stood.iter().position(|old| allowed(old, tie));
            at.map(|at| stood.swap_remove(at)).is_none()
        });
    };
    let same = |old: &Held, tie: &Held| old.1.kind == tie.1.kind && old.1.name == tie.1.name;
    // a file's own come first, so that what is left is told at the line that is new
    left_by(&|old, tie| old.0 == tie.0 && same(old, tie));
    left_by(&same);
    let named = |tie: &Tie, is: fn(&Touched) -> bool| {
        let name = tie.name.trim_matches(['.', '/']);
        change.iter().any(|(p, t)| is(t) && holds(p, name))
    };
    left_by(&|(_, old), (_, tie)| {
        old.kind == tie.kind && named(old, |t| t.gone) && named(tie, |t| t.new)
    });
    Ok(out)
}

// What the work tree at `root` adds since the base of its change: the tree already read where one was handed on, else the disk.
fn judged(root: &Path) -> Result<(usize, Added), String> {
    let base = delta_base(root);
    let sides = untracked::since(root, &base);
    let why = || format!("git could not say what the change since {base} adds");
    let mut change = change(root, &sides).ok_or_else(why)?;
    if sides.len() == 1 {
        for path in untracked::under(root, &[]) {
            let text = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
            let file = Touched {
                added: (1..=text.lines().count()).collect(),
                new: true,
                ..Touched::default()
            };
            if !document(&path) {
                change.insert(path, file);
            }
        }
    }
    let added = found(root, &base, &change, &Source::Tree(root.to_owned()))?;
    Ok((change.len(), added))
}

impl Added {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ties.is_empty() && self.unplaced.is_empty()
    }

    // A line for each thing added.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let ties = self.ties.iter().map(|(path, tie)| {
            let what = match tie.kind {
                Kind::Dependencies => "is built on the project's",
                Kind::Paths => "names the project's folder or file",
                _ => "names the project's",
            };
            format!("{path}:{}: {what} `{}`", tie.line, tie.name)
        });
        let unplaced = self.unplaced.iter();
        let unplaced =
            unplaced.map(|p| format!("{p}: a new code file that {DIR}/ puts on no side"));
        ties.chain(unplaced).collect()
    }
}

// `karo-gate check split-ties --delta ROOT`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let root = match args {
        [flag, root] if flag == "--delta" => Path::new(root),
        _ => return reply(String::new(), USAGE.to_owned(), 2),
    };
    let (files, added) = match judged(root) {
        Ok(judged) => judged,
        Err(why) => return reply(String::new(), format!("check-split-ties: {why}\n"), 1),
    };
    if added.is_empty() {
        let said = format!("check-split-ties: {files} code file(s) changed, no new tie of the factory to the project it works on\n");
        return reply(said, String::new(), 0);
    }
    let mut said = String::new();
    for line in added.lines() {
        let _ = writeln!(said, "check-split-ties: {line}");
    }
    if !added.ties.is_empty() {
        said.push_str("check-split-ties: the factory is to work for any project (F532): the name belongs in the project's settings, read from there, and the project's own code on the project's side\n");
    }
    let _ = writeln!(said, "check-split-ties: a side or a word that is wrong or missing is put right in {DIR}/, with its reason, in this change ({DIR}/CLAUDE.md)");
    reply(String::new(), said, 1)
}

const fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
