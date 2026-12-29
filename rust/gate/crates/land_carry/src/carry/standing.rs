// Whether HEAD holds a commit's change already: an empty pick skipped, and the kept ref of a verified end deleted.

use super::*;

// `path` as `rev` holds it, absent read as empty.
pub(super) fn text_at(root: &Path, rev: &str, path: &str) -> Result<String, String> {
    let (rc, out) = git(root, &["show", &format!("{rev}:{path}")])?;
    Ok(if rc == 0 { out } else { String::new() })
}

// `path` as the end reads it: HEAD's text, or the working tree's in the no-commit form; absent read as empty.
pub(super) fn standing(root: &Path, path: &str, form: Form) -> Result<String, String> {
    match form {
        Form::Commit => text_at(root, "HEAD", path),
        Form::NoCommit => {
            let bytes = std::fs::read(root.join(path)).unwrap_or_default();
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        }
    }
}

// Whether HEAD (the working tree in the no-commit form) already holds the commit's change to `path` among other changes:
// [`holds_change`] over the commit's parent, the commit and the text that stands.
pub(super) fn change_held(root: &Path, sha: &str, path: &str, form: Form) -> Result<bool, String> {
    let held = standing(root, path, form)?;
    let parent = text_at(root, &format!("{sha}^"), path)?;
    let text = text_at(root, sha, path)?;
    if holds_change(&parent, &text, &held) {
        return Ok(true);
    }
    // A state of `path` that HEAD's own history passed through and the commit's parent lacks is the base's, not the commit's: a builder
    // may have picked another task's commit by hand, which the base holds too and has since rewritten. So the change is also held where
    // the commit leaves the file as such a state left it, or where HEAD holds the change past that state. Asked only of a file otherwise
    // lacking; where the commit has no parent, nothing is asked.
    let (rc, states) = git(root, &["rev-list", &format!("{sha}^..HEAD"), "--", path])?;
    if rc != 0 {
        return Ok(false);
    }
    for state in lines(&states) {
        let was = text_at(root, &state, path)?;
        if was == text || holds_change(&was, &text, &held) {
            return Ok(true);
        }
    }
    Ok(false)
}

// Whether `held` holds the commit's change already, by counting lines: every line the commit made more frequent than its parent had it
// is in `held` at least as often as in the commit, every line it made less frequent at most as often, and at least one line's count
// changed (so a commit that only reorders lines is never held).
//
// Counts, and not the patch applied in reverse: a ledger whose added rows the base holds with another row after them no longer matches
// the patch's context. Counts, and not mere presence: a commit that adds a common line (`}`, a blank) is held only where HEAD has as
// many of it as the commit's file.
pub(super) fn holds_change(parent: &str, commit: &str, held: &str) -> bool {
    fn counts(text: &str) -> HashMap<&str, usize> {
        let mut m = HashMap::new();
        for l in text.lines() {
            *m.entry(l).or_default() += 1;
        }
        m
    }
    let (was, is, has) = (counts(parent), counts(commit), counts(held));
    let n = |m: &HashMap<&str, usize>, l: &str| m.get(l).copied().unwrap_or(0);
    let mut changed = false;
    for l in is.keys().chain(was.keys()) {
        let (before, after, now) = (n(&was, l), n(&is, l), n(&has, l));
        changed |= before != after;
        if (after > before && now < after) || (after < before && now > after) {
            return false;
        }
    }
    changed
}

// Whether the pick standing came out empty, and is now skipped (`git cherry-pick --skip`) so that nothing is left in progress. An empty
// pick is `CHERRY_PICK_HEAD` standing with nothing unmerged and nothing staged: HEAD already holds every change of the commit. Carrying
// a commit a second time comes here, since its first copy has another sha and so the commit is not in HEAD's history. A pick that
// refused to start leaves no marker and is no empty pick.
pub(super) fn skipped_empty(root: &Path) -> Result<bool, String> {
    let empty = git_dir(root)?.join("CHERRY_PICK_HEAD").exists()
        && git(root, &["diff", "--cached", "--quiet"])?.0 == 0;
    Ok(empty && git(root, &["cherry-pick", "--skip"])?.0 == 0)
}

// Deletes the refs `make builder-done` kept `sha` under (`refs/karo/done/<feature>-<task>`, or its handout's task branch), and returns
// the words that say so; empty where it is under none. Such a ref says that the commit waits on its carry, and this is the carry's
// verified end. `make builder-trees` and `make builder-tree` otherwise know a carried commit by its author's time and subject in HEAD,
// which an empty pick never leaves there: the task would be refused its next tree though its work is in HEAD.
//
// Only a carry in the coordinator's tree (the layout's `carry_tree`) deletes them. Every worktree of the repository shares the refs, so a
// carry run in another tree would delete the ref of a commit the coordinator's HEAD still lacks, and `make builder-trees` would list it
// no more; such a carry keeps the ref and says so. The tree is asked, and not whether the coordinator's HEAD holds such a commit,
// because after an empty pick it does not.
//
// A fix-up whose batch the lane has ended waits on no carry into the coordinator's tree: a carry of it from any tree parks its refs at
// `refs/karo/fixup-ended/<batch>` ([`super::super::folded::park`]).
pub(super) fn spent(root: &Path, sha: &str) -> Result<String, String> {
    let mut refs: Vec<String> = kept_at(root, sha)?.into_iter().map(|r| r.refname).collect();
    refs.dedup();
    if refs.is_empty() {
        return Ok(String::new());
    }
    let clone = karo_text::layout::Layout::of(root).map(|l| l.carry_tree());
    // no carry into the coordinator's tree will come for a fix-up whose batch has ended, so this one closes it
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?
    .1;
    if let Some((id, batch)) = super::super::ended_fixup::of_commit(Path::new(common.trim()), sha) {
        let parked = super::super::folded::park(root, sha, &batch);
        if !parked.is_empty() {
            return Ok(format!(
                "; fix-up {id}'s batch {batch} has ended, so this carry closes it: {} parked at {}{batch}",
                parked.join(", "),
                super::super::folded::KEPT
            ));
        }
    }
    if let Some(clone) = clone.filter(|c| !marks::same_tree(c, root)) {
        return Ok(format!(
            "; still waiting on its carry into {}, which this tree is not: {} kept",
            clone.display(),
            refs.join(", ")
        ));
    }
    for name in &refs {
        // deleted only where it still stands at this commit, and never while a tree stands on it or holds its tasks
        karo_lane::task_refs::delete(root, name, sha)?;
    }
    Ok(format!(
        "; no longer waiting on its carry: {}",
        refs.join(", ")
    ))
}
