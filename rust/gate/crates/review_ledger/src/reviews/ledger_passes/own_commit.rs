// PROCESS: WHO_MAY_WRITE_WHERE.ledger_by_tool
//
// `ledger-owed --write ... --commit "<message>"`: a write commits its own rows alone. Two agents side by side in one clone each
// append rows to the one ledger in the working tree, and `git commit -- <the ledger>` takes a path's whole text, so it would carry
// the other's uncommitted rows too. This commit is instead HEAD's ledger with only the rows this write made appended.
//
// It is built in a private index, so the shared one and every other path stay as they are, and it is moved onto HEAD only where
// HEAD has not moved since it was read; a moved HEAD is read again. The shared index's ledger entry follows the commit where it
// held HEAD's. The working tree keeps the other rows after the committed text, still uncommitted.

use std::path::Path;
use std::process::Command;

use crate::reviews::{clone_kept, clone_lock};

// PROCESS: GUESS
// How many times a HEAD moved under the commit is read again before the commit is given up.
const TRIES: usize = 5;

// An I/O step of `git args`: its value, or why it failed.
fn io<T>(args: &[&str], r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("git {}: {e}", args.join(" ")))
}

// `git -C dir args` with `stdin` fed and `env` set: its stdout, or why it failed.
fn git(dir: &Path, args: &[&str], stdin: &str, env: &[(&str, &Path)]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let done = io(args, karo_os::spawn::fed_bytes(&mut cmd, stdin.into()))?;
    if done.status.success() {
        Ok(String::from_utf8_lossy(&done.stdout).into_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&done.stderr).trim()
        ))
    }
}

// `text` with `rows` appended, one a line.
fn with_rows(text: &str, rows: &[String]) -> String {
    let mut out = text.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    for r in rows {
        out.push_str(r);
        out.push('\n');
    }
    out
}

// The working tree's ledger after the commit: the committed text, then the lines the tree held past `head` that are not the rows
// committed (each row taken once). None where the tree does not open with `head` - it is left as it is.
pub(super) fn tree_after(
    tree: &str,
    head: &str,
    committed: &str,
    rows: &[String],
) -> Option<String> {
    let tail = tree.strip_prefix(head)?;
    let mut mine: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut out = committed.to_owned();
    for line in tail.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if let Some(at) = mine.iter().position(|r| *r == bare) {
            mine.remove(at);
        } else {
            out.push_str(line);
        }
    }
    Some(out)
}

// The shared index follows the commit where it held HEAD's ledger; a ledger someone staged stays theirs.
fn follow_index(top: &Path, head: &str, rel: &str, blob: &str) -> Result<(), String> {
    let staged = git(
        top,
        &["rev-parse", "--verify", "-q", &format!(":{rel}")],
        "",
        &[],
    )
    .unwrap_or_default();
    let before = git(
        top,
        &["rev-parse", "--verify", "-q", &format!("{head}:{rel}")],
        "",
        &[],
    )
    .unwrap_or_default();
    let info = format!("100644,{blob},{rel}");
    let add = ["update-index", "--add", "--cacheinfo", &info];
    (staged.trim() == before.trim())
        .then(|| git(top, &add, "", &[]))
        .transpose()
        .map(|_| ())
}

// `once` asked up to [`TRIES`] times while it answers None (HEAD moved under it): its first answer, else the refusal.
fn tries(mut once: impl FnMut() -> Result<Option<String>, String>) -> Result<String, String> {
    for _ in 0..TRIES {
        if let Some(made) = once()? {
            return Ok(made);
        }
    }
    Err(format!(
        "HEAD moved under each of {TRIES} tries; the rows are written, uncommitted - run it again"
    ))
}

// `text` written to `path`, or why not.
fn written(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

// The ledger's place: its repository's top, its path there, and the private index the commit builds in.
struct At<'a> {
    ledger: &'a Path,
    // The text that opens a month file HEAD does not have yet ([`karo_records::ledger::folder::head`]), a part of the commit.
    opening: String,
    top: std::path::PathBuf,
    rel: String,
    index: std::path::PathBuf,
}

// One try of [`commit`] at `head`: the commit's short id, or None where HEAD moved from `head` before the swap.
fn attempt(
    at: &At<'_>,
    head: &str,
    rows: &[String],
    message: &str,
) -> Result<Option<String>, String> {
    let (top, rel) = (&at.top, at.rel.as_str());
    let at_head = git(top, &["show", &format!("{head}:{rel}")], "", &[])
        .unwrap_or_else(|_| at.opening.clone());
    let committed = with_rows(&at_head, rows);
    let blob = git(top, &["hash-object", "-w", "--stdin"], &committed, &[])?
        .trim()
        .to_owned();
    let private = [("GIT_INDEX_FILE", at.index.as_path())];
    let info = format!("100644,{blob},{rel}");
    let tree = git(top, &["read-tree", head], "", &private)
        .and_then(|_| {
            git(
                top,
                &["update-index", "--add", "--cacheinfo", &info],
                "",
                &private,
            )
        })
        .and_then(|_| git(top, &["write-tree"], "", &private));
    let _ = std::fs::remove_file(&at.index);
    let tree = tree?.trim().to_owned();
    let parent = ["commit-tree", &tree, "-p", head, "-F", "-"];
    let made = git(top, &parent, message, &[])?.trim().to_owned();
    let swap = [
        "update-ref",
        "-m",
        "ledger-owed: its own rows (467 T42)",
        "HEAD",
        &made,
        head,
    ];
    if git(top, &swap, "", &[]).is_err() {
        return Ok(None);
    }
    clone_kept::keep(top, &made); // on a ref until a filing takes it (526 T37)
    follow_index(top, head, rel, &blob)?;
    let now = std::fs::read_to_string(at.ledger).unwrap_or_default();
    tree_after(&now, &at_head, &committed, rows)
        .filter(|a| *a != now)
        .map_or(Ok(()), |after| written(at.ledger, &after))?;
    git(top, &["rev-parse", "--short", &made], "", &[]).map(|s| Some(s.trim().to_owned()))
}

// Commit `rows` onto HEAD's `ledger` with `message`, in the ledger's repository: the commit's short id.
//
// # Errors
//
// Where the ledger is in no repository, git refuses a step, or HEAD kept moving through every try.
pub(super) fn commit(ledger: &Path, rows: &[String], message: &str) -> Result<String, String> {
    commit_under(ledger, rows, message, |top| {
        clone_lock::held(top, "make ledger-owed COMMIT=", clone_lock::WAIT)
    })
}

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time
// [`commit`] with the tree's commit lock taken by `take`, given the tree's top.
fn commit_under<L>(
    ledger: &Path,
    rows: &[String],
    message: &str,
    take: impl FnOnce(&Path) -> Result<L, String>,
) -> Result<String, String> {
    let dir = ledger.parent().unwrap_or(Path::new("."));
    let name = ledger
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let prefix = git(dir, &["rev-parse", "--show-prefix"], "", &[])?;
    let top =
        std::path::PathBuf::from(git(dir, &["rev-parse", "--show-toplevel"], "", &[])?.trim());
    let gitdir = git(&top, &["rev-parse", "--absolute-git-dir"], "", &[])?;
    let index =
        Path::new(gitdir.trim()).join(format!("karo-ledger-commit-{}.index", std::process::id()));
    let opening = karo_records::ledger::folder::part(&name)
        .filter(|_| {
            ledger
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|d| d == "review-ledger")
        })
        .map(|(month, n)| karo_records::ledger::folder::head(&month, n))
        .unwrap_or_default();
    let at = At {
        ledger,
        opening,
        rel: format!("{}{name}", prefix.trim()),
        top,
        index,
    };
    // the tree's commit lock, held until the rows are committed: a filing may be merging in this tree, and a commit made on its
    // merge could end on no ref
    let lock = take(&at.top)?;
    let made = tries(|| {
        let head = git(&at.top, &["rev-parse", "--verify", "HEAD"], "", &[])?;
        attempt(&at, head.trim(), rows, message)
    });
    drop(lock);
    made
}

// The rows of `written` (each the file it went to and the row) committed by [`commit`], one commit for each month file, in the
// order the files were first written: the commits' short ids.
//
// # Errors
//
// [`commit`]'s, at the first file it refuses.
pub(super) fn commit_each(
    written: &[(std::path::PathBuf, String)],
    message: &str,
) -> Result<String, String> {
    let mut files: Vec<&std::path::PathBuf> = Vec::new();
    for (f, _) in written {
        if !files.contains(&f) {
            files.push(f);
        }
    }
    let mut made = Vec::new();
    for f in files {
        let rows: Vec<String> = written
            .iter()
            .filter(|(g, _)| g == f)
            .map(|(_, r)| r.clone())
            .collect();
        made.push(commit(f, &rows, message)?);
    }
    Ok(made.join(", "))
}

#[cfg(test)]
mod tests;
