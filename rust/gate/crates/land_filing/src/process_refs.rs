// The idents' `refs.json` regenerated with the change that moved them. The file is stored, and regenerated only for the idents a change
// touches, since a scan of every ident at each check would be slow. Three callers, each for its own commit:
// - the hand-in, before its first pass reads the tree ([`written`], from `rust/gate/crates/land_hand_in/src/hand_in/generated.rs`);
// - `make file-staged` in both its forms and `make tick`, against `staging` ([`filed`]): a commit on the clone's HEAD before the filing
//   takes that HEAD by ref;
// - the filing beside a `develop` handout (`land --file-beside`), in its scratch tree ([`handed`]).
//
// A landing writes none. Which idents a change touches is told by
// `rust/gate/crates/process_checks/src/checks/process_idents/refs/refresh.rs`. A conflict in one (two hand-ins, or a hand-in and a filing,
// both regenerating it) is settled by regenerating it, never by merging (`rust/gate/crates/land_carry/src/carry/resolve.rs`).

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_process_checks::checks::process_idents::{refresh_since, refs_reached};

use super::must;

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone
// What changed between `base` and `tree`'s HEAD (since the commit both come from, a rename as its two paths): each new-layout ident it
// touches is given its `refs.json` again where it differs, and those are committed on HEAD alone (`git commit -- <paths>`: nothing else
// staged or changed in the tree is taken), the commit's subject naming them and `why`. Each list is told from the one `base` holds and the
// changed files, not from the whole tree (S1582). The line to say, none where nothing was written.
//
// It is written from the tree where that is HEAD alone, else in a clean checkout of HEAD ([`from_head`]).
// PROCESS: LANDING_WRITES_NO_TRACKED_FILE.compared_file_by_hand_in
pub fn refreshed(tree: &Path, base: &str, why: &str) -> Result<Option<String>, String> {
    let from = must(tree, &["merge-base", base, "HEAD"])?;
    let drafts = Drafts::of(tree)?;
    let written = match drafts {
        Drafts::None => refresh_since(tree, &from)?,
        // no file of the commit differs in the tree, so what the change reaches is told there, and most reach no ident
        Drafts::Untracked if !refs_reached(tree, &from)? => Vec::new(),
        _ => from_head(tree, &from)?,
    };
    if written.is_empty() {
        return Ok(None);
    }
    let paths: Vec<&str> = written.iter().map(String::as_str).collect();
    let mut subject = format!("{} regenerated {why} (483 T32)", paths.join(", "));
    if !matches!(drafts, Drafts::None) {
        subject.push_str(
            " from a clean checkout of HEAD, the tree's uncommitted change left out (483 T35)",
        );
    }
    let mut add = vec!["add", "--"];
    add.extend(&paths);
    let mut commit = vec!["commit", "-q", "-m", &subject, "--"];
    commit.extend(&paths);
    must(tree, &add)?;
    must(tree, &commit)?;
    Ok(Some(subject))
}

// What a tree holds beyond its HEAD: nothing, untracked files alone, or a change to a file git tracks.
enum Drafts {
    None,
    Untracked,
    Tracked,
}

impl Drafts {
    fn of(tree: &Path) -> Result<Self, String> {
        let said = must(tree, &["status", "--porcelain", "--no-renames"])?;
        Ok(match said.lines().find(|l| !l.starts_with("??")) {
            Some(_) => Self::Tracked,
            None if said.is_empty() => Self::None,
            None => Self::Untracked,
        })
    }
}

// The lists written in a standing scratch tree, a clean detached checkout of `tree`'s HEAD ([`super::scratch_tree::standing`]), each
// `refs.json` that differs copied into `tree` and returned for [`refreshed`]'s commit.
//
// Written from the working tree, another agent's draft there - in an ident's directory, a path its files name, or a line naming it -
// would enter the committed lists: `staging`'s check would refuse the ident as stale once filed, or an entry for a line nobody
// committed would stay, since no later change would hold that file.
fn from_head(tree: &Path, from: &str) -> Result<Vec<String>, String> {
    let aside = super::scratch_tree::standing(tree, "HEAD")?;
    let written = refresh_since(aside.at(), from)?;
    for rel in &written {
        copy_in(aside.at(), tree, rel)?;
    }
    Ok(written)
}

// `rel` copied from the scratch tree `aside` into `tree`; the error names `rel`.
fn copy_in(aside: &Path, tree: &Path, rel: &str) -> Result<(), String> {
    std::fs::copy(aside.join(rel), tree.join(rel))
        .map(drop)
        .map_err(|e| format!("{rel}: {e}"))
}

// [`refreshed`] against `staging` in the clone `tree`, then `steps` - the by-ref filing of its HEAD - with the refreshed files' line first
// in their reply.
pub fn filed(tree: &Path, steps: impl FnOnce() -> Result<Reply, String>) -> Result<Reply, String> {
    let refs = refreshed(tree, super::branches::STAGING, "by make file-staged")?;
    let mut reply = steps()?;
    if let Some(subject) = refs {
        let said = format!("file-staged: {subject}, committed on the clone's HEAD\n");
        reply.stdout.insert_str(0, &said);
    }
    Ok(reply)
}

// The door of the filing beside a `develop` handout: `filing`, the commit it files (the clone's HEAD, merged with its kept ref), checked
// out in the clean scratch `tree` and [`refreshed`] there against `staging`, never in the clone, which that door leaves untouched. Without it a commit of the clone
// that moved an ident's references would reach `staging` with its `refs.json` stale. Returns the commit to file, which is the refs' commit
// atop `filing` where one was made, and the line to say. The tree is left at that commit: a scratch tree is brought to
// `staging`'s tip at its next use, and a released pool tree filing its own HEAD stands on what it filed.
pub fn handed(tree: &Path, filing: &str) -> Result<(String, Option<String>), String> {
    must(tree, &["checkout", "-q", "--detach", filing])?;
    let Some(subject) = refreshed(
        tree,
        super::branches::STAGING,
        "by the develop handout's filing",
    )?
    else {
        return Ok((filing.to_owned(), None));
    };
    let at = must(tree, &["rev-parse", "HEAD"])?;
    let said = format!(
        "file-staged: {subject}, committed atop the clone's {} in {}, the clone untouched\n",
        super::branches::short(filing),
        tree.display()
    );
    Ok((at, Some(said)))
}

// The hand-in's own. At a hand-in the tree is the commit: the work applied uncommitted on `base`, every file of it taken by the hand-in's
// one commit. So each ident the work touches (the tree against `base`, its untracked files too) has its `refs.json` written from the
// working tree, none held back, with each further list that a written one moves, and all are left uncommitted for that commit to carry. The
// files written. A hand-in whose work changes this writer asks the same of the tree's own build instead
// (`rust/gate/crates/land_hand_in/src/hand_in/generated.rs`).
pub fn written(tree: &Path, base: &str) -> Result<Vec<String>, String> {
    refresh_since(tree, base)
}

#[cfg(test)]
mod tests {
    // A refs file the scratch tree does not hold is an error naming it, never a silent skip.
    #[test]
    fn a_copy_that_fails_names_its_file() {
        let t = l7r_os::tempdir::TempDir::new("process-refs-copy");
        let got = super::copy_in(&t.join("aside"), &t, "docs/process/X/refs.json");
        assert!(got.unwrap_err().starts_with("docs/process/X/refs.json: "));
    }

    // Catches a hand-in's refs written from the commit alone: the work against the base and its untracked files are read, and
    // a change touching no ident writes nothing; a base git cannot read is the error.
    // Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
    #[test]
    fn a_hand_in_touching_no_ident_writes_no_refs() {
        use l7r_gate_core::ci::fixtures::{commit, put};
        let t = l7r_os::tempdir::TempDir::new("process-refs-written");
        l7r_gate_land_base::testkit::held::init(&t);
        commit(&t, "a.md", "a\n");
        put(&t, "a.md", "b\n");
        put(&t, "new.md", "n\n");
        assert_eq!(super::written(&t, "HEAD"), Ok(Vec::new()));
        assert!(super::written(&t, "no-such-base").is_err());
    }
}
