//! A STAGED INTEGRATE REPAIR'S HANDOUT (feature 464 T03; 461 T95's conflict-kept form): `take <tasks> <feature> at=<ref>
//! keep=merge:<main>|revert:<change>` hands the tree out at `<ref>` (`staging`, as `make builder-brief` asks it for a `why` `main` or
//! `revert` entry), builds on no done commit - for a revert the failing change's done commit would be applied, the opposite of the
//! repair - and then runs the gate binary's `land --keep <form> <sha>` door in it: main merged in uncommitted, the taking's rules
//! first, or the change reverted uncommitted with the record put back, and what stops LEFT unmerged for the builder (exit 3, said);
//! a refusal releases the hold. The land crate builds on this one, so the door is a program (`Env::land`), as `base.rs`'s are.
//!
//! A STAGED REPAIR'S EJECTED CHANGES (464 T139): `keep=pick:<sha>[,<sha>...]`, which `make builder-brief` asks for any other repair
//! of ejected changes at `staged`, applies each onto the tree at `staging` uncommitted, in order, each after the first `--stacked`,
//! by the no-commit carry's door (`Env::apply`, as `build_on` applies done commits), each logged `builds-on`. The tree stands at the
//! hand-in base with the change whole in it, so the hand-in carries the change and its fix. WHY: repair r77 (464 T129, 2026-11-30)
//! was handed out at `develop`'s tip, which held the ejected c6aeed6c54 committed while `staging` held it reverted; nothing was
//! applied, and its first hand-in carried only the fix onto `staging`, where it did not build. An apply that does not end verified
//! refuses the handout, the tree put back (the easier route, as `build_on`'s: the record is silent on a handout's conflict).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::builder_pool;

use super::base::door;
use super::{git, refused, release, text, Env, Pool};
use crate::builder_done::{apply_one, builds_on};

/// The form that applies a repair's ejected changes (the module's doc).
pub(crate) const PICK: &str = "pick";

/// `keep`'s door run in the held `tree`, held for `holder`: what was said, or why the handout is refused. None asked, nothing done.
pub(super) fn keep_in(
    p: &Pool,
    tree: &Path,
    holder: &str,
    keep: Option<&str>,
    env: &Env,
) -> Result<String, String> {
    let Some(asked) = keep else {
        return Ok(String::new());
    };
    if let Some(shas) = asked.strip_prefix(PICK).and_then(|s| s.strip_prefix(':')) {
        return picked(p, tree, holder, shas, env);
    }
    let Some((form, sha)) = asked
        .split_once(':')
        .filter(|(f, s)| !f.is_empty() && !s.is_empty())
    else {
        return Err(format!("builder-tree: refused - no tree handed out: keep={asked} is no form: keep=merge:<sha>, keep=revert:<sha> or keep=pick:<sha>[,<sha>...]\n"));
    };
    let (code, out, err) = door(env, tree, &["--keep", form, sha]);
    let mut said = String::new();
    match code {
        0 => {
            let _ = write!(said, "builder-tree: {err}");
        }
        3 => {
            let paths = out.split_whitespace().collect::<Vec<_>>().join(" ");
            let _ = writeln!(said, "builder-tree: {err}builder-tree: left unmerged for the builder: {paths} (resolve each, `git add` it; the builder's done hands it in)");
        }
        _ => {
            return Err(format!(
                "builder-tree: refused - no tree handed out: the repair's {form} of {} could not be applied in {}: {}",
                sha.get(..10).unwrap_or(sha),
                tree.display(),
                err
            ))
        }
    }
    Ok(said)
}

/// Each of `shas` (comma-separated) applied onto `tree` uncommitted and logged (the module's doc): what was said, or the refusal
/// with the tree put back clean at its HEAD.
fn picked(p: &Pool, tree: &Path, holder: &str, shas: &str, env: &Env) -> Result<String, String> {
    let mut said = String::new();
    for (i, sha) in shas.split(',').filter(|s| !s.is_empty()).enumerate() {
        let short = sha.get(..10).unwrap_or(sha);
        let subject = text(&git(&p.clone, &["log", "-1", "--format=%s", sha]).1);
        if let Some(why) = apply_one(tree, sha, i > 0, env) {
            git(tree, &["reset", "-q", "--hard"]);
            git(tree, &["clean", "-fdq"]);
            return Err(format!("builder-tree: refused - no tree handed out: the lane's ejected {short} (\"{subject}\") could not be applied in {} uncommitted - {}\n", tree.display(), why.trim_end()));
        }
        builds_on(p, tree, holder, sha, env);
        let _ = writeln!(said, "builder-tree: it builds on the lane's ejected {short} (\"{subject}\"): applied onto the tree's start uncommitted - the builder's done hands it in whole with the fix");
    }
    Ok(said)
}

/// A cold handout at a ref with its keep done (as [`keep_in`] for a warm one), the new tree released on a refusal.
pub(super) fn cold_kept(
    p: &Pool,
    cold: Reply,
    tasks: &[String],
    feature: &str,
    keep: Option<&str>,
    env: &Env,
) -> Reply {
    if cold.code != 0 || keep.is_none() {
        return cold;
    }
    let tree = PathBuf::from(cold.stdout.trim());
    let holder = builder_pool::read(&p.common)
        .iter()
        .find(|t| t.tree == tree)
        .map(builder_pool::Tree::holder)
        .unwrap_or_default();
    match keep_in(p, &tree, &holder, keep, env) {
        Ok(said) => Reply {
            stderr: format!("{}{said}", cold.stderr),
            ..cold
        },
        Err(why) => {
            let _ = release(p, tasks, feature, env);
            refused(format!("{}{why}", cold.stderr))
        }
    }
}
