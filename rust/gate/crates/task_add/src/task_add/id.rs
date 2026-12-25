// A filing's task id: the next free one of a feature, or of the standalone tasks, and the reservation that every tree of the clone
// shares, so that two trees never hand out one id.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::py_text::SPACE_CLASS;
use l7r_records::features::lookup::{self, At};
#[cfg(test)]
pub(super) use l7r_records::features::tasks::RESERVED;
use l7r_records::features::tasks::{reserved, reserved_path};
use l7r_records::features::{archive, moved, task_file};

use crate::re;
use crate::read_strict;

// A line that takes an id: a box, or a plan's `## T<n>` section; its digits are ASCII alone, as every task id's are
static ID: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?m)^(?:[{SPACE_CLASS}]*- \[[ xX]\]|##) T([0-9]+)[a-z]?\b"
    ))
});

// One more than the highest id of the feature's own tasks, at the width its ids are padded to. An id that a title or a section only
// QUOTES does not count: a moved task's title names its old id, and counting that would send the feature's numbers far past its own.
//
// ONE WRITER ACROSS TREES. Builders file in several worktrees at once, and a tree lags what others have filed. So the id is also past
// every id on [`REFS`], read as they stand with no fetch under the lock, and past every id [`RESERVED`] records for the feature: a file
// in the git common directory, written under the filing lock before the box goes in ([`reserve`]). A withdrawn filing gives its id back
// ([`release`]).
// PROCESS: TASK_ID_FROM_ONE_WRITER.id_past_every_branch
pub(super) fn next_id(d: &Path) -> Result<String, String> {
    let (digits, reserved) = held(d)?;
    let top = digits
        .iter()
        .filter_map(|n| n.parse::<u128>().ok())
        .chain(reserved)
        .max()
        .unwrap_or(0);
    // the feature's own width: its widest zero-padded id, two digits where it has none
    let width = digits
        .iter()
        .filter(|n| n.len() > 1 && n.starts_with('0'))
        .map(String::len)
        .max()
        .unwrap_or(2);
    Ok(format!("T{:0width$}", top + 1))
}

// How many tasks the feature of `d` holds, for the cap: the distinct ids [`next_id`] reads, open, done or withdrawn, less those the task
// map (`specs/task-map.tsv`) records as moved out of it. A moved task's withdrawn box stays, but the task is its successor's. A map
// that does not read moves nothing here.
// PROCESS: FEATURE_TASK_CAP.task_cap
pub(super) fn count(d: &Path) -> Result<usize, String> {
    let (digits, reserved) = held(d)?;
    let mut ids: std::collections::BTreeSet<u128> = digits
        .iter()
        .filter_map(|n| n.parse().ok())
        .chain(reserved)
        .collect();
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let num = name.split('-').next().unwrap_or_default();
    let (root, _) = lookup::place_of(d);
    for m in moved::read(&root).unwrap_or_default() {
        if m.from.0 == num {
            let digits: String = m.from.1[1..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            ids.remove(&digits.parse().unwrap_or(0));
        }
    }
    Ok(ids.len())
}

// The ids the feature of `d` holds, as written (their digits), and those [`RESERVED`] records for it.
fn held(d: &Path) -> Result<(Vec<String>, Vec<u128>), String> {
    let mut text = String::new();
    for name in FILES {
        if d.join(name).is_file() {
            text += &read_strict(&d.join(name))?;
        }
        for r in REFS {
            let (code, out) = crate::git(d, &["show", &format!("{r}:./{name}")]);
            if code == Some(0) {
                text += &String::from_utf8_lossy(&out);
            }
        }
    }
    // a split archive's ids come from its index alone, so that its parts are never read: here and on [`REFS`]
    let index = |r: Option<&str>| {
        let at = |rel: &str| match r {
            None => std::fs::read_to_string(d.join(rel)).ok(),
            Some(r) => {
                let (code, out) = crate::git(d, &["show", &format!("{r}:./{rel}")]);
                (code == Some(0)).then(|| String::from_utf8_lossy(&out).into_owned())
            }
        };
        archive::RECORDS
            .iter()
            .flat_map(|record| archive::ids(&at, record))
            .fold(String::new(), |mut out, id| {
                _ = writeln!(out, "- [x] {id}");
                out
            })
    };
    // ...and from the open tasks' rolled-over parts, here and on [`REFS`]
    let parts = |r: Option<&str>| {
        let at = |rel: &str| match r {
            None => std::fs::read_to_string(d.join(rel)).ok(),
            Some(r) => {
                let (code, out) = crate::git(d, &["show", &format!("{r}:./{rel}")]);
                (code == Some(0)).then(|| String::from_utf8_lossy(&out).into_owned())
            }
        };
        l7r_records::features::archive::tasks_parts::full_with(&at)
    };
    for r in std::iter::once(None).chain(REFS.map(Some)) {
        text += &index(r);
        text += &parts(r);
    }
    // ...and from the tasks that are files of their own, here and on [`REFS`]
    let (root, _) = lookup::place_of(d);
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    for id in filed(&root, Some(&name)) {
        let _ = writeln!(text, "- [x] {id}");
    }
    // ...and from the task map: a task moved alone leaves no file here, and its id given again would send its old reference to the new task
    for id in left(&root, name.split('-').next().unwrap_or_default()) {
        let _ = writeln!(text, "- [x] {id}");
    }
    let digits: Vec<String> = ID
        .captures_iter(&text)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    Ok((digits, reserved(d)))
}

// The ids of the tasks that are files of their own, in the tree `root` and on each of [`REFS`]: the feature `name`'s, each `T<n>`, or
// with no name the standalone ones, each `S<n>`. A ref the clone lacks, or one with no such feature, has none.
fn filed(root: &Path, name: Option<&str>) -> Vec<String> {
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
fn left(root: &Path, number: &str) -> Vec<String> {
    let moves = moved::read(root).unwrap_or_default().into_iter();
    moves
        .filter(|m| m.from.0 == number)
        .map(|m| m.from.1)
        .collect()
}

// The next standalone id: one past every one that stands, open or closed, in the tree `root` or on [`REFS`], past those moved out, and past those
// [`RESERVED`] holds for `d`, the folder they are written in.
// PROCESS: TASK_ID_FROM_ONE_WRITER.id_past_every_branch
pub(super) fn next_standalone(root: &Path, d: &Path) -> String {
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

// Whether `id` (`S12`, `F498.T06`) is free: refused where a task already stands under it, as a file or a line, in the tree `root` or on
// `develop` or `staging`, since an id is never given twice.
// PROCESS: TASK_ID_FROM_ONE_WRITER.standing_id_refused
pub(super) fn free(root: &Path, id: &str) -> Result<(), String> {
    let refs = ["refs/heads/develop", "refs/heads/staging"].map(|r| At::Rev(root, r));
    for at in std::iter::once(At::Tree(root)).chain(refs) {
        let stands = match lookup::task(at, id) {
            Ok(task) => task.path,
            Err(lookup::Missed::Many(_, why)) => why,
            Err(_) => continue,
        };
        return Err(format!(
            "{id} is taken {at} ({stands}): an id is never given twice (498 D2)"
        ));
    }
    Ok(())
}

// The refs whose files' ids are taken beside the tree's own: `main` and `origin/main` as last fetched, and the lane's `staging` and
// `develop`, which hold ids that builders handed in and the filing tree has not merged yet. Each is read where the clone has it.
// PROCESS: TASK_ID_FROM_ONE_WRITER.id_past_every_branch
const REFS: [&str; 4] = [
    "main",
    "origin/main",
    "refs/heads/staging",
    "refs/heads/develop",
];

// The files whose ids are taken: the feature's tasks and its plan's sections, open and finished.
const FILES: [&str; 4] = [
    "tasks.md",
    l7r_records::features::tasks::DONE,
    "plan.md",
    "plan-done.md",
];

// `tid` recorded as handed out for `d`'s feature, under the filing lock.
// PROCESS: TASK_ID_FROM_ONE_WRITER.reserved_before_written
pub(super) fn reserve(d: &Path, tid: &str) -> Result<(), String> {
    use std::io::Write as _;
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

// `tid` given back, so that a withdrawn filing's id is the next filing's. A file that cannot be rewritten leaves a gap, never a clash.
// PROCESS: TASK_ID_FROM_ONE_WRITER.unfiled_id_given_back
pub(super) fn release(d: &Path, tid: &str) {
    let Some(path) = reserved_path(d) else {
        return;
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let line = format!("{name} {tid}");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let kept: String = text
        .lines()
        .filter(|l| *l != line)
        .flat_map(|l| [l, "\n"])
        .collect();
    let _ = std::fs::write(&path, kept);
}
