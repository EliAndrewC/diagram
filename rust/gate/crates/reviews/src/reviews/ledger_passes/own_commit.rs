//! `ledger-owed --write ... --commit "<message>"` (467 T42): A WRITE COMMITS ITS OWN ROWS ALONE. Two `spec-cycle`s side by side in one
//! clone each append rows to the one working-tree ledger, so a cycle's `git commit -- dev/review-ledger.md` carried the other's
//! uncommitted rows too: a pathspec commit takes the path's whole working-tree text, and a staged hunk is not what it commits. So the
//! write commits HEAD's ledger with only the rows it wrote appended, built in a private index (the shared one, and every other path,
//! untouched) and moved onto HEAD only where HEAD has not moved since it was read (`update-ref`'s old value; a moved HEAD is read again).
//! The shared index's ledger entry follows the commit where it held HEAD's, and the working tree keeps the other rows after the
//! committed text, so they stay the other cycle's to commit.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// How many times a HEAD moved under the commit is read again before the commit is given up.
const TRIES: usize = 5;

/// `git -C dir args` with `stdin` fed and `env` set: its stdout, or why it failed.
fn git(dir: &Path, args: &[&str], stdin: &str, env: &[(&str, &Path)]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if let Some(mut input) = child.stdin.take() {
        input
            .write_all(stdin.as_bytes())
            .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    }
    let done = child
        .wait_with_output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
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

/// `text` with `rows` appended, one a line.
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

/// The working tree's ledger after the commit: the committed text, then the lines the tree held past `head` that are not the rows
/// committed (each row taken once). None where the tree does not open with `head` - it is left as it is.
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

/// Commit `rows` onto HEAD's `ledger` with `message`, in the ledger's repository: the commit's short id.
///
/// # Errors
///
/// Where the ledger is in no repository, git refuses a step, or HEAD kept moving through every try.
#[expect(
    clippy::too_many_lines,
    reason = "one compare-and-swap commit through a private index, its steps in order; 467 T42 landed it at 102 lines"
)]
pub(super) fn commit(ledger: &Path, rows: &[String], message: &str) -> Result<String, String> {
    let dir = ledger.parent().unwrap_or_else(|| Path::new("."));
    let name = ledger
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let rel = format!(
        "{}{name}",
        git(dir, &["rev-parse", "--show-prefix"], "", &[])?.trim()
    );
    let top =
        std::path::PathBuf::from(git(dir, &["rev-parse", "--show-toplevel"], "", &[])?.trim());
    let gitdir = git(&top, &["rev-parse", "--absolute-git-dir"], "", &[])?;
    let index =
        Path::new(gitdir.trim()).join(format!("l7r-ledger-commit-{}.index", std::process::id()));
    for _ in 0..TRIES {
        let head = git(&top, &["rev-parse", "--verify", "HEAD"], "", &[])?
            .trim()
            .to_owned();
        let at_head = git(&top, &["show", &format!("{head}:{rel}")], "", &[]).unwrap_or_default();
        let committed = with_rows(&at_head, rows);
        let blob = git(&top, &["hash-object", "-w", "--stdin"], &committed, &[])?
            .trim()
            .to_owned();
        let private = [("GIT_INDEX_FILE", index.as_path())];
        let tree = git(&top, &["read-tree", &head], "", &private)
            .and_then(|_| {
                git(
                    &top,
                    &[
                        "update-index",
                        "--add",
                        "--cacheinfo",
                        &format!("100644,{blob},{rel}"),
                    ],
                    "",
                    &private,
                )
            })
            .and_then(|_| git(&top, &["write-tree"], "", &private));
        let _ = std::fs::remove_file(&index);
        let tree = tree?.trim().to_owned();
        let made = git(
            &top,
            &["commit-tree", &tree, "-p", &head, "-F", "-"],
            message,
            &[],
        )?
        .trim()
        .to_owned();
        if git(
            &top,
            &[
                "update-ref",
                "-m",
                "ledger-owed: its own rows (467 T42)",
                "HEAD",
                &made,
                &head,
            ],
            "",
            &[],
        )
        .is_err()
        {
            continue;
        }
        // the shared index follows where it held HEAD's ledger; a ledger someone staged stays theirs
        let staged = git(
            &top,
            &["rev-parse", "--verify", "-q", &format!(":{rel}")],
            "",
            &[],
        )
        .unwrap_or_default();
        let before = git(
            &top,
            &["rev-parse", "--verify", "-q", &format!("{head}:{rel}")],
            "",
            &[],
        )
        .unwrap_or_default();
        if staged.trim() == before.trim() {
            git(
                &top,
                &[
                    "update-index",
                    "--add",
                    "--cacheinfo",
                    &format!("100644,{blob},{rel}"),
                ],
                "",
                &[],
            )?;
        }
        let now = std::fs::read_to_string(ledger).unwrap_or_default();
        if let Some(after) = tree_after(&now, &at_head, &committed, rows).filter(|a| *a != now) {
            std::fs::write(ledger, after).map_err(|e| format!("{}: {e}", ledger.display()))?;
        }
        return git(&top, &["rev-parse", "--short", &made], "", &[]).map(|s| s.trim().to_owned());
    }
    Err(format!(
        "HEAD moved under each of {TRIES} tries; the rows are written, uncommitted - run it again"
    ))
}

#[cfg(test)]
mod tests;
