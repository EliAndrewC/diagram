// What a feature leaves to check later, held by a standalone task, so that it never keeps the feature open (the GM, 2026-12-25: "we should
// turn those into standalone tasks instead of blockers for closing out the feature"). A task holds a check by a line of its text,
//
//     - Holds: `F385 question 0018` - <what is owed>
//
// whose key is an implementation check's ([`question_key`]) or an `UNRESEARCHED` decision's, as `make research-backlog` prints it. While
// the task is open the closing check passes over what it holds; what is owed is still counted by `make impl-check`, `make claims-owed`
// and `make research-backlog`, which name the task.
//
// TWO KINDS (the GM, the same day): only a follow-up that must look up or read a source is of the type Research, and waits while research
// is off. One that compares our page with our code is documentation, and runs meanwhile ([`Kind`]).
//
// The writer stands here, below every route that closes a feature, and `task_add` takes a standalone task's id from here too
// ([`next_standalone`], [`reserve`]), so one id is never given twice.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.follow_up_held

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::lookup::{self, At};
use l7r_records::features::tasks::{reserved, reserved_path};
use l7r_records::features::{moved, task_file};

// The refs whose files' ids are taken beside the tree's own: `main` and `origin/main` as last fetched, and the lane's `staging` and
// `develop`, which hold ids that builders handed in and the filing tree has not merged yet. Each is read where the clone has it.
// PROCESS: TASK_ID_FROM_ONE_WRITER.id_past_every_branch
pub const REFS: [&str; 4] = [
    "main",
    "origin/main",
    "refs/heads/staging",
    "refs/heads/develop",
];

// How long a filing waits for another's lock, in seconds: as long as `make task-add` waits for the same one.
// PROCESS: TASK_ID_FROM_ONE_WRITER.one_filing_at_a_time
const LOCK_WAIT_S: f64 = 120.0;

// The words between a feature and what its implementation check is missing, as `claims::impl_check::missing_each` writes them.
const IMPL_OWED: &str = " owes its implementation check (feature 378): ";

// What opens the way out of such a reason that [`or_held`] adds.
const OR_HELD: &str = "; or leave it to a standalone task: ";

static HOLDS: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"(?m)^- Holds: `([^`\n]+)`")
        .unwrap_or_else(|_| unreachable!("the holds pattern compiles"))
});

// One thing left to check: its key, and what is owed in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub key: String,
    pub said: String,
}

// What sort of work a follow-up is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    // Our page beside our code: documentation, which runs while research is off.
    Documentation,
    // A source looked up or read: research, which waits for the research switch.
    Research,
}

impl Kind {
    // Its header's `type`, `kind` and `research`.
    fn fields(self) -> [(&'static str, &'static str); 3] {
        let of = match self {
            Self::Documentation => ["Rule text", "docs/tooling", "rendering"],
            Self::Research => ["Research", "docs/map", "sources"],
        };
        [
            (task_file::TYPE, of[0]),
            ("kind", of[1]),
            ("research", of[2]),
        ]
    }
}

// The key of the implementation check of question `question` in the feature numbered `feature`.
#[must_use]
pub fn question_key(feature: &str, question: &str) -> String {
    format!("F{feature} question {question}")
}

// The follow-up that `reason`, one of the closing check's, is: an implementation check owed on a question. None for any other reason,
// which no task can hold.
#[must_use]
pub fn of_reason(reason: &str) -> Option<Item> {
    let (feature, owed) = reason.split_once(IMPL_OWED)?;
    let owed = owed.split(OR_HELD).next().unwrap_or(owed);
    let (question, said) = owed.split_once(": ")?;
    let number = feature.split('-').next()?;
    let digits = question.len() == 4 && question.bytes().all(|b| b.is_ascii_digit());
    digits.then(|| Item {
        key: question_key(number, question),
        said: said.to_owned(),
    })
}

// `reason`, the follow-up `item`, with the command that has a task hold it: for the routes that only read (the push, a promotion, a
// filing), which cannot write the task themselves.
#[must_use]
pub fn or_held(reason: &str, item: &Item) -> String {
    let feature = item.key.split(' ').next().unwrap_or_default();
    let number = feature.trim_start_matches('F');
    format!("{reason}{OR_HELD}make impl-check F={number} FILE=1")
}

// Each key an open standalone task of the tree at `root` holds, with that task's id, the first by path where two hold one. A malformed
// file holds nothing.
//
// # Errors
// The tasks' folder cannot be read.
pub fn held(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    for file in task_file::listed(At::Tree(root), None)? {
        let Some(task) = file.task.as_ref().ok().filter(|_| file.open) else {
            continue;
        };
        if task.finished() {
            continue;
        }
        for c in HOLDS.captures_iter(&task.text).map_while(Result::ok) {
            out.entry(c[1].to_owned())
                .or_insert_with(|| task.id.clone());
        }
    }
    Ok(out)
}

// The ids of the tasks that are files of their own, in the tree `root` and on each of [`REFS`]: the feature `name`'s, each `T<n>`, or
// with no name the standalone ones, each `S<n>`. A ref the clone lacks, or one with no such feature, has none.
#[must_use]
pub fn filed(root: &Path, name: Option<&str>) -> Vec<String> {
    let mut found = Vec::new();
    for at in std::iter::once(At::Tree(root)).chain(REFS.map(|r| At::Rev(root, r))) {
        let home = name.map(|n| lookup::feature(at, n)).transpose();
        let ids = home.map(|home| task_file::ids(at, home.as_ref()).unwrap_or_default());
        found.extend(ids.unwrap_or_default().into_iter().map(|id| {
            let own = id.split_once('.').map(|(_, own)| own.to_owned());
            own.unwrap_or(id)
        }));
    }
    found
}

// The ids the task map records as moved out of the feature numbered `number`, "" for the standalone tasks.
// PROCESS: TASK_ID_FROM_ONE_WRITER.id_past_every_branch
#[must_use]
pub fn left(root: &Path, number: &str) -> Vec<String> {
    let moves = moved::read(root).unwrap_or_default().into_iter();
    moves
        .filter(|m| m.from.0 == number)
        .map(|m| m.from.1)
        .collect()
}

// The next standalone id: one past every one that stands, open or closed, in the tree `root` or on [`REFS`], past those moved out, and
// past those reserved for `d`, the folder they are written in.
// PROCESS: TASK_ID_FROM_ONE_WRITER.id_past_every_branch
#[must_use]
pub fn next_standalone(root: &Path, d: &Path) -> String {
    let mut stand = filed(root, None);
    stand.extend(left(root, ""));
    let top = stand
        .iter()
        .filter_map(|id| id[1..].parse::<u128>().ok())
        .chain(reserved(d))
        .max()
        .unwrap_or(0);
    format!("S{}", top + 1)
}

// `tid` recorded as handed out for `d`'s feature, under the filing lock.
//
// # Errors
// The record cannot be written.
// PROCESS: TASK_ID_FROM_ONE_WRITER.reserved_before_written
pub fn reserve(d: &Path, tid: &str) -> Result<(), String> {
    let Some(path) = reserved_path(d) else {
        return Ok(());
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .and_then(|mut f| writeln!(f, "{name} {tid}"))
        .map_err(|e| format!("{}: {e}", path.display()))
}

// One standalone task written into the tree at `root` that holds `items`: `title` its title, `call` the paragraph saying what was decided
// meanwhile and what would show it wrong. Its id, taken under the lock `make task-add` takes for the standalone tasks. The file is put in
// git's index, since a filing takes no untracked file unnamed.
//
// # Errors
// The folder, the lock or the file cannot be had.
pub fn file(
    root: &Path,
    kind: Kind,
    title: &str,
    call: &str,
    items: &[Item],
) -> Result<String, String> {
    let rel = lookup::home(At::Tree(root), lookup::Kind::Standalone)?;
    let dir = root.join(&rel);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let common = l7r_base::layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    let lock = common.join(format!("task-add-{name}.lock"));
    let _held = l7r_base::tool::flock_within(&lock, LOCK_WAIT_S)
        .map_err(|e| format!("{}: {e}", lock.display()))?
        .ok_or_else(|| {
            let at = lock.display();
            format!("another filing still holds {at} after {LOCK_WAIT_S} s: run this again")
        })?;
    let id = next_standalone(root, &dir);
    let text = written(&id, kind, title, call, items);
    task_file::read(&id, &text).map_err(|faults| faults.join("; "))?;
    reserve(&dir, &id)?;
    let path = dir.join(format!("{id}.md"));
    // the folder may not stand yet, where this is the first standalone task
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::File::create_new(&path))
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut git = Command::new("git");
    let _ = l7r_base::spawn::output(git.arg("-C").arg(root).args(["add", "--"]).arg(&path));
    Ok(id)
}

// The task's file.
fn written(id: &str, kind: Kind, title: &str, call: &str, items: &[Item]) -> String {
    let mut fields = vec![("id", id), ("title", title)];
    fields.extend(kind.fields());
    let one_line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let held: String = items
        .iter()
        .map(|i| format!("- Holds: `{}` - {}\n", i.key, one_line(&i.said)))
        .collect();
    task_file::written(&fields, &format!("{call}\n\n{held}"))
}

// The implementation checks `items` of the feature directory named `feature`, filed as one documentation task of the tree at `root`: the
// line that says so.
//
// # Errors
// As [`file`].
pub fn checks_filed(root: &Path, feature: &str, items: &[Item]) -> Result<String, String> {
    let number = feature.split('-').next().unwrap_or_default();
    let n = items.len();
    let title = format!("the implementation check that F{number} closed without: {n} question(s) it changed, each read beside the code that decides it");
    let call = format!("Feature {feature} closed with its findings on these questions not yet compared with our code. It is documentation, not research: it reads our own pages beside our own code and looks up no source. For each, `make impl-check F={number}` says what is owed: the code that decides it cites the page and that claim is checked, or, where none does, a line in the feature's `implementation-check.md` says so with what was searched. The call made meanwhile is that the code stands as it is. A page whose finding the code departs from shows it wrong: that is a task on the map, and never reopens the feature.");
    let id = file(root, Kind::Documentation, &title, &call, items)?;
    Ok(format!("{id} filed: it holds the implementation check of {n} question(s) that {feature} closes without"))
}

#[cfg(test)]
mod tests;
