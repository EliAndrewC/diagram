// A FILING IN FLIGHT IN A BUILDER'S TREE. A hand-in commits its tree whole, so a `make task-add` still running in the background there
// would have its half-checked box swept into the task's commit, and could not take it back out if its own checks then failed. A hand-in
// carries the task's work and the filings that ENDED in its tree, never one still being written.
//
// So a filing keeps a MARK while it runs, `<the tree's own git directory>/l7r-filing/<spec directory>-<id>.json`, with its pid and
// the text it puts in, written before that text and removed at its end. A hand-in reads the marks ([`left_out`]): the text of a live
// one is taken out of the working tree for the hand-in's whole run, named in its output, and put back when it ends ([`LeftOut`]'s
// drop), for the filing's own end to keep or withdraw. A mark whose writer is gone is stale: it is removed, and its text is carried
// as a filing that ended. One lock of the tree (`l7r-filing.lock`) is held by the hand-in for that run and by the filing around each
// write and at its end, so that neither meets the other's text half moved. A filing kept in a tree that its hand-in released
// meanwhile is filed onto `staging` by its own end ([`super::released`]).
//
// The hand-in neither refuses nor waits for the filing to end, since a filing's checks can run long.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The marks' directory in a tree's own git directory.
const DIR: &str = "l7r-filing";
// The per-tree lock a filing's writes and a hand-in's run share.
const LOCK: &str = "l7r-filing.lock";
// How long either waits for the other's hold of [`LOCK`], in seconds (GUESS, a knob, unmeasured). The longest hold is a hand-in's whole
// run, which is seconds at `hand-in-base` `staged` and takes in the landing's first pass at `origin`.
const WAIT_S: f64 = 900.0;

// The tree's own git directory, none outside git.
fn git_dir(tree: &Path) -> Option<PathBuf> {
    let (code, out) = crate::git(tree, &["rev-parse", "--absolute-git-dir"]);
    let text = String::from_utf8_lossy(&out).trim().to_owned();
    (code == Some(0) && !text.is_empty()).then(|| PathBuf::from(text))
}

// The tree's lock held, none outside git; an error where it could not be had in [`WAIT_S`].
pub(crate) fn hold(tree: &Path) -> Result<Option<std::fs::File>, String> {
    let Some(dir) = git_dir(tree) else {
        return Ok(None);
    };
    let path = dir.join(LOCK);
    let held = l7r_base::tool::flock_within(&path, WAIT_S)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    // made whether or not it is needed: a test that had to reach it would wait out the whole of [`WAIT_S`]
    let still = format!("{} is still held after {WAIT_S} s: a make task-add or a make builder-done in this tree has not ended (its process: fuser -v {})", path.display(), path.display());
    held.map(Some).ok_or(still)
}

// One filing's mark: where its text goes and what it is.
struct Mark {
    pid: u32,
    spec: String,
    tid: String,
    boxed: String,
    section: String,
    // The open task whose box a folded note goes under, "" for a filing's own box.
    under: String,
}

fn mark_path(tree: &Path, d: &Path, tid: &str) -> Option<PathBuf> {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    git_dir(tree).map(|g| g.join(DIR).join(format!("{name}-{tid}.json")))
}

// The mark of `d`'s filing `tid` written for this process, the tree's lock held by the caller.
pub(super) fn mark(
    tree: &Path,
    d: &Path,
    tid: &str,
    boxed: &str,
    section: &str,
    under: &str,
) -> Result<(), String> {
    let Some(path) = mark_path(tree, d, tid) else {
        return Ok(());
    };
    let spec = d
        .strip_prefix(tree)
        .unwrap_or(d)
        .to_string_lossy()
        .into_owned();
    let body = json!({"pid": std::process::id(), "spec": spec, "tid": tid, "box": boxed, "section": section, "under": under});
    std::fs::create_dir_all(path.parent().unwrap_or(tree))
        .and_then(|()| std::fs::write(&path, body.to_string()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub(super) fn unmark(tree: &Path, d: &Path, tid: &str) {
    if let Some(path) = mark_path(tree, d, tid) {
        let _ = std::fs::remove_file(path);
    }
}

fn alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

// Every live mark of `tree`; a stale one, its writer gone or the file unreadable, is removed.
fn marks(tree: &Path) -> Vec<Mark> {
    let Some(dir) = git_dir(tree).map(|g| g.join(DIR)) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    files.sort();
    files
        .into_iter()
        .filter_map(|file| {
            let v: Value = std::fs::read_to_string(&file)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or(Value::Null);
            let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
            let pid = v["pid"].as_u64().and_then(|p| u32::try_from(p).ok());
            match pid {
                Some(pid) if alive(pid) && !text("spec").is_empty() => Some(Mark {
                    pid,
                    spec: text("spec"),
                    tid: text("tid"),
                    boxed: text("box"),
                    section: text("section"),
                    under: text("under"),
                }),
                _ => {
                    let _ = std::fs::remove_file(&file);
                    None
                }
            }
        })
        .collect()
}

// The first copy of `text` taken out of the file at `path`; whether it was there.
fn take(path: &Path, text: &str) -> bool {
    let Ok(now) = std::fs::read_to_string(path) else {
        return false;
    };
    let Some(at) = now.find(text).filter(|_| !text.is_empty()) else {
        return false;
    };
    let left = format!("{}{}", &now[..at], &now[at + text.len()..]);
    // a plan.md that the filing made holds nothing else: it is removed, so that no empty file is staged, and `put` makes it again
    if left.is_empty() {
        return std::fs::remove_file(path).is_ok();
    }
    std::fs::write(path, left).is_ok()
}

// `text` put back into `path` where a filing puts it: under open `under`'s box for a folded note, else before the match of `anchor`, and
// at the end where neither is found.
fn put(path: &Path, text: &str, anchor: &fancy_regex::Regex, under: &str) {
    let now = std::fs::read_to_string(path).unwrap_or_default();
    let at = if under.is_empty() {
        anchor.find(&now).ok().flatten().map(|m| m.start())
    } else {
        l7r_gate_plan::plan::folded::at(&now, under)
    };
    let back = match at {
        Some(at) => format!("{}{text}{}", &now[..at], &now[at..]),
        None if now.is_empty() || now.ends_with('\n') => format!("{now}{text}"),
        None => format!("{now}\n{text}"),
    };
    let _ = std::fs::write(path, back);
}

// One live filing's text set aside for a hand-in.
struct Aside {
    mark: Mark,
    boxed: bool,
    section: bool,
}

// The live filings of a tree set aside for its hand-in: the tree's lock held and each one's text out of the working tree, until drop
// puts it back.
pub struct LeftOut {
    tree: PathBuf,
    aside: Vec<Aside>,
    _held: Option<std::fs::File>,
}

// The file a filing's box went into: tasks.md, or for a note folded `under` a task, the file that holds that task's box, which may be a
// rolled-over part.
fn boxed_in(d: &Path, under: &str) -> PathBuf {
    if under.is_empty() {
        return d.join("tasks.md");
    }
    l7r_records::features::archive::tasks_parts::holding(d, under)
}

// The live filings of `tree` set aside until the value is dropped.
//
// # Errors
// The tree's lock not had in its wait.
pub fn left_out(tree: &Path) -> Result<LeftOut, String> {
    let held = hold(tree)?;
    let aside = marks(tree)
        .into_iter()
        .filter_map(|mark| {
            let d = tree.join(&mark.spec);
            let boxed = take(&boxed_in(&d, &mark.under), &mark.boxed);
            let section = take(&d.join("plan.md"), &mark.section);
            (boxed || section).then_some(Aside {
                mark,
                boxed,
                section,
            })
        })
        .collect();
    Ok(LeftOut {
        tree: tree.to_path_buf(),
        aside,
        _held: held,
    })
}

impl LeftOut {
    // What the hand-in says of the text it left out, "" where none.
    #[must_use]
    pub fn said(&self) -> String {
        self.aside.iter().fold(String::new(), |mut out, a| {
                let m = &a.mark;
                let name = Path::new(&m.spec).file_name().unwrap_or_default().to_string_lossy();
                let mut what = Vec::new();
                if a.boxed && m.under.is_empty() {
                    what.push(format!("box in {}/tasks.md", m.spec));
                } else if a.boxed {
                    what.push(format!("folded note in {}/tasks.md", m.spec));
                }
                if a.section {
                    what.push(format!("section in {}/plan.md", m.spec));
                }
                let _ = writeln!(out, "hand-in: left out of the hand-in: {name} {}'s {} - a make task-add still running in this tree (pid {}) is writing them, no line of this task's work; put back in the tree uncommitted, for that filing's own end to keep (committed and filed onto staging from the released tree) or withdraw (468 T36)", m.tid, what.join(" and its "), m.pid);
                out
            })
    }
}

impl Drop for LeftOut {
    fn drop(&mut self) {
        for a in &self.aside {
            let d = self.tree.join(&a.mark.spec);
            if a.boxed {
                put(
                    &boxed_in(&d, &a.mark.under),
                    &a.mark.boxed,
                    &super::GM_BOX,
                    &a.mark.under,
                );
            }
            if a.section {
                put(&d.join("plan.md"), &a.mark.section, &super::CLOSE, "");
            }
            // the mark stays: its filing still runs, and its end removes it
        }
    }
}

#[cfg(test)]
mod tests;
