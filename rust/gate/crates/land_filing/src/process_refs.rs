// The idents' `refs.json` regenerated with the change that moved them. The file is stored, and regenerated only for the idents a change
// touches, since a scan of every ident at each check would be slow. Three callers, each for its own commit:
// - the hand-in, before its first pass reads the tree ([`written`], from `rust/gate/crates/land_hand_in/src/hand_in/generated.rs`);
// - `make file-staged` in both its forms and `make tick`, against `staging` ([`filed`]): a commit on the clone's HEAD before the filing
//   takes that HEAD by ref;
// - the `develop` handout's `land --file-onto-staging`, in its held tree ([`handed`]).
//
// A landing writes none. Which idents a change touches is told by
// `rust/gate/crates/process_checks/src/checks/process_idents/refs/refresh.rs`. A conflict in one (two hand-ins, or a hand-in and a filing,
// both regenerating it) is settled by regenerating it, never by merging (`rust/gate/crates/land_carry/src/carry/resolve.rs`).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_process_checks::checks::process_idents::{
    refresh_refs, refresh_since, regenerate_refs, Refreshed,
};

use super::common_dir;
use super::must;
use super::unfinished::lines;

// What changed between `base` and `tree`'s HEAD (`base...HEAD`, a rename as its two paths): each new-layout ident it touches is given its
// `refs.json` again where it differs, and those are committed on HEAD alone (`git commit -- <paths>`: nothing else staged or changed in the
// tree is taken), the commit's subject naming them and `why`. An ident whose references an uncommitted or untracked change of the tree
// would move is written from a clean checkout of HEAD ([`from_head`]). The line to say, none where nothing was written.
pub fn refreshed(tree: &Path, base: &str, why: &str) -> Result<Option<String>, String> {
    let range = format!("{base}...HEAD");
    let out = must(tree, &["diff", "--name-only", "--no-renames", &range])?;
    let Refreshed { mut written, held } = refresh_refs(tree, &lines(&out))?;
    let clean = from_head(tree, &held)?;
    written.extend(clean.iter().cloned());
    if written.is_empty() {
        return Ok(None);
    }
    let paths: Vec<&str> = written.iter().map(String::as_str).collect();
    let mut subject = format!("{} regenerated {why} (483 T32)", paths.join(", "));
    if !clean.is_empty() {
        let _ = write!(
            subject,
            ", {} from a clean checkout of HEAD, the tree's uncommitted change left out (483 T35)",
            clean.join(", ")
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

// `held` regenerated in a scratch tree of `tree`'s common git directory, a clean detached checkout of its HEAD, each `refs.json` that
// differs copied into `tree` and returned for [`refreshed`]'s commit; the scratch tree removed. No checkout where none is held.
//
// Written from the working tree, another agent's draft there - in an ident's directory, or a path its files name - would enter the
// committed `names`, and `staging`'s check would refuse the ident as stale once filed; skipping the ident would file it stale where the
// commit moved it.
fn from_head(tree: &Path, held: &[String]) -> Result<Vec<String>, String> {
    if held.is_empty() {
        return Ok(Vec::new());
    }
    let aside = common_dir(tree)?.join(format!("l7r-refs-{}", std::process::id()));
    let place = aside.to_string_lossy().into_owned();
    must(tree, &["worktree", "add", "-q", "--detach", &place, "HEAD"])?;
    let names: Vec<&str> = held.iter().map(String::as_str).collect();
    let done = regenerate_refs(&aside, &names).and_then(|written| {
        for rel in &written {
            copy_in(&aside, tree, rel)?;
        }
        Ok(written)
    });
    super::scratch_tree::gone(tree, &aside);
    done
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

// The `develop` handout's door: `filing`, the commit it files (the clone's HEAD, merged with its kept ref), checked out in the clean held
// `tree` and [`refreshed`] there against `staging`, never in the clone, which that door leaves untouched. Without it a commit of the clone
// that moved an ident's references would reach `staging` with its `refs.json` stale. Returns the commit to file, which is the refs' commit
// atop `filing` where one was made, and the line to say. The tree is left at that commit: the handout checks it out at `staging`'s tip
// next, and a released pool tree filing its own HEAD stands on what it filed.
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
        let t = l7r_base::tempdir::TempDir::new("process-refs-copy");
        let got = super::copy_in(&t.join("aside"), &t, "docs/process/X/refs.json");
        assert!(got.unwrap_err().starts_with("docs/process/X/refs.json: "));
    }

    // Catches a hand-in's refs written from the commit alone: the work against the base and its untracked files are read, and
    // a change touching no ident writes nothing; a base git cannot read is the error.
    #[test]
    fn a_hand_in_touching_no_ident_writes_no_refs() {
        use l7r_gate_core::ci::fixtures::{git, put};
        let t = l7r_base::tempdir::TempDir::new("process-refs-written");
        git(&t, &["init", "-q"]);
        put(&t, "a.md", "a\n");
        git(&t, &["add", "-A"]);
        git(
            &t,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-qm",
                "a",
            ],
        );
        put(&t, "a.md", "b\n");
        put(&t, "new.md", "n\n");
        assert_eq!(super::written(&t, "HEAD"), Ok(Vec::new()));
        assert!(super::written(&t, "no-such-base").is_err());
    }
}
