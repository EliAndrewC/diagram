// The clone's tree moved to a filing's commit, its uncommitted edits kept, or stopped where a file moved under the filing.

use karo_gate_core::blobs;

use super::*;

// What [`under`]'s note says, which the filing's reply reads to name where the clone stands.
pub(super) const UNDER: &str = "moved under the filing";

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.hand_commit_unheld
// Where the tree's HEAD no longer stands at `from`, the commit the filing read, because another writer committed there while the filing
// ran, the note that it is left there; else none. Without this the filing's checkout would move the clone off that writer's commit,
// leaving the commit on no ref.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout
pub(super) fn under(tree: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    let now = must(tree, &["rev-parse", "HEAD"])?;
    Ok((now != from).then(|| {
        format!(
            "file-staged: the clone's HEAD {UNDER}, {} -> {} (a commit made in it while the filing ran), so it was left there, not moved to {} - the next make file-staged files it\n",
            short(from),
            short(&now),
            short(to)
        )
    }))
}

// The tree moved from `from` to `to` where [`under`] finds its HEAD still at `from`; else left, the note said.
pub fn onto(tree: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    let note = under(tree, from, to)?;
    if note.is_none() {
        over_its_own(tree, to)?;
    }
    Ok(note)
}

// `tree` checked out at `to`. Where the checkout stops only on untracked files that hold `to`'s own text byte for byte, those are
// removed first and the checkout is run again. A stopped filing can leave such files behind, and without this the tree could not go
// back to its own commit, whose work would then stand on no ref. A file in the way that differs is another writer's: it is kept, and
// the checkout's refusal is returned.
fn over_its_own(tree: &Path, to: &str) -> Result<(), String> {
    let args = ["checkout", "-q", "--detach", to];
    let (rc, out) = git(tree, &args)?;
    if rc == 0 {
        return Ok(());
    }
    let others = must_raw(tree, &["ls-files", "--others", "-z"])?;
    let mut cleared = false;
    // a name with a line end cannot be asked in the list: such a file is kept, as another writer's
    let others: Vec<&str> = others
        .split('\0')
        .filter(|p| !p.is_empty() && !p.contains('\n'))
        .collect();
    let theirs = blobs::at(tree, to, &others)?;
    let (others, theirs): (Vec<&str>, Vec<Option<String>>) = others
        .into_iter()
        .zip(theirs)
        .filter(|(_, t)| t.is_some())
        .unzip();
    let ours = blobs::here(tree, &others)?;
    for ((p, ours), theirs) in others.into_iter().zip(ours).zip(theirs) {
        if ours == theirs {
            std::fs::remove_file(tree.join(p)).map_err(|e| format!("{p}: {e}"))?;
            cleared = true;
        }
    }
    if cleared && git(tree, &args)?.0 == 0 {
        return Ok(());
    }
    Err(format!("git {} failed: {}", args.join(" "), out.trim()))
}

// The tree `tree`, one the project files by its own command, moved from `head` to `to` by a plain checkout, which carries its uncommitted work, its edits of a file `to`
// changed too laid onto that text ([`carried`]). Where they do not lay, the tree is left at `head` and the note returned names the
// checkout to run once that work is committed. `kept_back` is whether the filing held something back: `staging` then lacks `head`, and
// the tree's place is `to`, its own merge. (The clone is moved by [`replay::moved_plain`], which lays no edits.)
pub(super) fn moved(
    tree: &Path,
    head: &str,
    to: &str,
    kept_back: bool,
) -> Result<Option<String>, String> {
    if let Some(note) = under(tree, head, to)? {
        return Ok(Some(note));
    }
    let (rc, out) = git(tree, &["checkout", "-q", "--detach", to])?;
    if rc == 0 || carried::carried(tree, head, to)? {
        return Ok(None);
    }
    let (holds, then) = if kept_back {
        (String::new(), short(to))
    } else {
        (format!(", which {STAGING} holds"), STAGING.to_owned())
    };
    Ok(Some(format!(
        "file-staged: the clone left at its commit {}{holds}: its checkout of {} stops on another agent's uncommitted work ({}) - once that is committed: git -C {} checkout --detach {then}\n",
        short(head),
        short(to),
        lines(&out).join(" | "),
        tree.display(),
    )))
}

// Whether `tip`, an ancestor of `head`, stands on `head`'s first-parent line: `head`'s first parents are walked until they enter `tip`'s
// ancestry, and the last one's first parent is `tip` itself, or `head` is `tip`.
pub(super) fn on_first_parent_line(tree: &Path, head: &str, tip: &str) -> Result<bool, String> {
    let walk = must(
        tree,
        &[
            "rev-list",
            "--first-parent",
            "--parents",
            head,
            &format!("^{tip}"),
        ],
    )?;
    Ok(walk
        .lines()
        .last()
        .is_none_or(|l| l.split_whitespace().nth(1) == Some(tip)))
}

// `head` brought onto `tip`, and how: itself where `tip` is on its first-parent line (a fast-forward), a merge that keeps the tip as its
// first parent where `head` holds `tip` off that line, else `head`'s own commits replayed onto `tip`. Where the replay stops, a clean
// merge of a tree that merged `staging` in itself ([`own_merge::merged`]), else the files that stop it, the tree put back at `head`.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_commits_replayed
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_merge_taken
pub(super) fn brought(
    tree: &Path,
    head: &str,
    tip: &str,
) -> Result<Result<(String, String), Stop>, String> {
    let subject = format!(
        "file-staged: the clone's {} filed onto staging {}",
        short(head),
        short(tip)
    );
    if git(tree, &["merge-base", "--is-ancestor", tip, head])?.0 == 0 {
        if on_first_parent_line(tree, head, tip)? {
            return Ok(Ok((head.to_owned(), "a fast-forward".to_owned())));
        }
        // HEAD holds the tip only off its first-parent line, as a hand `git merge staging` in the clone makes it. A fast-forward would
        // make the clone's line `staging`'s first-parent line, and the correctness tier would then walk `develop..S` over commits that
        // lack `develop`'s own.
        let of = format!("{head}^{{tree}}");
        let m = must(
            tree,
            &["commit-tree", &of, "-p", tip, "-p", head, "-m", &subject],
        )?;
        return Ok(Ok((m, "merged, staging's tip kept first".to_owned())));
    }
    // a clone off the tip's line is replayed onto it, commit by commit, never merged
    match replay::replayed(tree, head, tip)? {
        Ok((to, n, kept)) if kept.is_empty() => Ok(Ok((to, format!("replayed, {n} commit(s)")))),
        Ok((to, n, kept)) => Ok(Ok((
            to,
            format!("replayed, {n} commit(s), resolved: {}", kept.join(", ")),
        ))),
        Err(stop) => {
            onto(tree, tip, head)?;
            Ok(own_merge::merged(tree, head, tip, &subject)?.map_or(Err(stop), Ok))
        }
    }
}
