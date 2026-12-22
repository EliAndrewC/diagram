// A filing's task id (moved out of `task_add.rs` whole by 484 T59, past the file bar): the next free id of a feature, and the
// reservation every tree of the clone shares, so two trees never hand out one id.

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

// Python's `\s` (its whitespace) and `\d` read as ASCII digits, which every task id is
static ID: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?m)^(?:[{SPACE_CLASS}]*- \[[ xX]\]|##) T([0-9]+)[a-z]?\b"
    ))
});

// One more than the highest id of the feature's own tasks - its boxes and its plan's `## T<n>` sections - zero-padded as its ids are.
// Never an id a title or a section merely QUOTES (feature 405 T31, D3): 405's moved titles name "(385 T147)", and reading every
// `T<n>` gave its new tasks T148 on.
//
// ONE WRITER ACROSS TREES (feature 451 T255; the parallel trials of 2026-11-25: builders in two worktrees each filed T247, then
// T248, renumbered by hand): the id is also past every id of the same four files on `main` and `origin/main` as last fetched
// (`git show <ref>:./<file>`, no fetch under the lock), and past every id [`RESERVED`] records for the feature - the file every
// worktree of the clone shares, written under the filing lock ([`super::lock`], already in the git common directory) before the box goes
// in ([`reserve`]). A filing withdrawn gives its id back ([`release`]), so the next filing takes it, as before.
//
// STAGING AND DEVELOP TOO (477 T393): since 477 T355 `make file-staged` never moves the coordinator's tree to `staging`'s tip, so an id a
// builder filed and handed in onto `staging` - or one `develop` took - is in the tree only once its sync-in merges `develop`; a
// filing there took such an id and the next `make file-staged` stopped on it as taken. The id is past every id of [`REFS`].
pub(super) fn next_id(d: &Path) -> Result<String, String> {
    let (digits, reserved) = held(d)?;
    let top = digits
        .iter()
        .filter_map(|n| n.parse::<u128>().ok())
        .chain(reserved)
        .max()
        .unwrap_or(0);
    // the feature's own width (474 T23): its widest zero-padded id, two digits where it has none
    let width = digits
        .iter()
        .filter(|n| n.len() > 1 && n.starts_with('0'))
        .map(String::len)
        .max()
        .unwrap_or(2);
    Ok(format!("T{:0width$}", top + 1))
}

// How many tasks the feature of `d` holds (489 D2, FR-001): the distinct ids [`next_id`] reads - its boxes open, done or withdrawn,
// its plan's sections, here and on [`REFS`] - with the ids [`RESERVED`] holds for it; a box in two files is one id - less the ids
// the task map (`specs/task-map.tsv`, D5) records as moved out of it (D2's last clause, 489 T05): a moved task's withdrawn box
// stays, but the task is its successor's. A map that does not read moves nothing here, as [`moved::resolve`] reads it.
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
    // a split archive's ids from its index alone, never its parts (451 T537): here and on [`REFS`]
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
    // ...and the open tasks' rolled-over parts (477 T330), here and on [`REFS`]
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
    // ...and the tasks that are files of their own (498 T06), here and on [`REFS`]
    let (root, _) = lookup::place_of(d);
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    for id in filed(&root, Some(&name)) {
        let _ = writeln!(text, "- [x] {id}");
    }
    let digits: Vec<String> = ID
        .captures_iter(&text)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    Ok((digits, reserved(d)))
}

// The ids of the tasks that are files of their own (498 T06, plan D2), in the tree `root` and on each of [`REFS`]: the feature `name`'s,
// each `T<n>`, or with none the standalone ones, each `S<n>`. A ref the clone lacks, or one with no such feature, has none.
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

// The next standalone id (498 T06, plan D2): one past every one that stands in the tree `root` or on [`REFS`], open or closed, and past
// those [`RESERVED`] holds for `d`, the folder they are written in.
pub(super) fn next_standalone(root: &Path, d: &Path) -> String {
    let stand = filed(root, None);
    let top = stand
        .iter()
        .filter_map(|id| id[1..].parse::<u128>().ok())
        .chain(reserved(d))
        .max()
        .unwrap_or(0);
    format!("S{}", top + 1)
}

// `id` (`S12`, `F498.T06`) free to file (498 T06, plan D2): refused where a task already stands under it, as a file or a line, in the
// tree `root` or on `develop` or `staging`.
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

// The refs whose files' ids are taken beside the tree's own: `main` and `origin/main` as last fetched (451 T255), and the lane's
// `staging` and `develop` (477 T393), each read where the clone has it.
// PROCESS: NONE - the refs a filed id can already stand on (the lane's branches, `docs/process/worktrees.md`), no decision's choice.
const REFS: [&str; 4] = [
    "main",
    "origin/main",
    "refs/heads/staging",
    "refs/heads/develop",
];

// The files whose ids are taken: the feature's tasks, its ticked ones (feature 449 T142) and its plan's sections.
const FILES: [&str; 4] = [
    "tasks.md",
    l7r_records::features::tasks::DONE,
    "plan.md",
    "plan-done.md",
];

// `tid` recorded as handed out for `d`'s feature, under the filing lock.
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

// `tid` given back: a withdrawn filing's id is the next filing's again. A file that cannot be rewritten leaves a gap, never a clash.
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
