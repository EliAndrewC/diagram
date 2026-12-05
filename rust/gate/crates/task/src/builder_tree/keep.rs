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
//! applied, and its first hand-in carried only the fix onto `staging`, where it did not build. An apply that STOPS IN CONFLICT is
//! kept (468 T51; r116 for 463 T069, 2026-12-02: its change conflicted with `staging`'s tip in a plan.md and tasks.md its rules
//! resolve and one test script, so no tree was handed out and the repair could not be briefed): the land door's `--keep resolve
//! <sha>` resolves each path a carry's rule covers and stages it, the rest is left unmerged and named for the builder - as a hand-in's
//! resume resolves by rule what the builder did not - and any later change is logged and named in the tree's rest
//! ([`rest::write`]), git picking nothing over unmerged paths. Any other apply that does not end verified (no path unmerged), or a
//! door that fails, still refuses the handout, the tree put back.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::builder_pool;

use super::base::door;
use super::{git, refused, release, text, Env, Pool};
use crate::builder_done::{apply_one, builds_on, rest};

/// The form that applies a repair's ejected changes (the module's doc).
pub(crate) const PICK: &str = "pick";
/// The land door's form that resolves a stopped no-commit apply's conflicts by the carry's rules, leaving the rest (468 T51).
const RESOLVE: &str = "resolve";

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
        return picked(p, tree, holder, shas, false, env);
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

/// Each of `shas` (comma-separated) applied onto `tree` uncommitted and logged (the module's doc), the first `--stacked` too where
/// `stacked` (over an apply before it, 468 T201's carried work): what was said, or the refusal with the tree put back clean at its HEAD.
pub(super) fn picked(
    p: &Pool,
    tree: &Path,
    holder: &str,
    shas: &str,
    stacked: bool,
    env: &Env,
) -> Result<String, String> {
    let mut said = String::new();
    let all: Vec<&str> = shas.split(',').filter(|s| !s.is_empty()).collect();
    for (i, sha) in all.iter().copied().enumerate() {
        let short = sha.get(..10).unwrap_or(sha);
        let subject = text(&git(&p.clone, &["log", "-1", "--format=%s", sha]).1);
        let named = format!("the lane's ejected {short} (\"{subject}\")");
        let Some(why) = apply_one(tree, sha, stacked || i > 0, env) else {
            builds_on(p, tree, holder, sha, env);
            let _ = writeln!(said, "builder-tree: it builds on {named}: applied onto the tree's start uncommitted - the builder's done hands it in whole with the fix");
            continue;
        };
        // 468 T51: a conflict is kept, what the carry's rules cover resolved by the keep's `resolve` door, the rest left unmerged
        let left = match conflict_kept(tree, sha, env) {
            Ok(left) => left,
            Err(how) => {
                git(tree, &["reset", "-q", "--hard"]);
                git(tree, &["clean", "-fdq"]);
                return Err(format!("builder-tree: refused - no tree handed out: {named} could not be applied in {} uncommitted - {}{how}\n", tree.display(), why.trim_end()));
            }
        };
        builds_on(p, tree, holder, sha, env);
        if left.is_empty() {
            let _ = writeln!(said, "builder-tree: it builds on {named}: applied onto the tree's start uncommitted, its conflict resolved by its rules - the builder's done hands it in whole with the fix");
            continue;
        }
        let _ = writeln!(said, "builder-tree: it builds on {named}: applied onto the tree's start uncommitted, IN CONFLICT - its rules resolved what they cover; left unmerged for the builder: {} (resolve each, `git add` it; the builder's done hands it in whole with the fix)", left.join(" "));
        // git picks nothing over unmerged paths: the later changes logged and named, as an integrate repair's rest is (461 T102)
        let later: Vec<String> = all[i + 1..].iter().map(|s| (*s).to_owned()).collect();
        if !later.is_empty() {
            for s in &later {
                builds_on(p, tree, holder, s, env);
            }
            said.push_str(&rest::write(tree, &later));
        }
        break;
    }
    Ok(said)
}

/// A no-commit apply of `sha` stopped in conflict in `tree`, kept (468 T51): the keep's `resolve` door run there - each unmerged
/// path a carry's rule resolves resolved and staged - and the paths still unmerged; or, where the apply left none unmerged (a
/// refusal, not a conflict), the door failed or the unmerged paths could not be read ([`unmerged_of`]), what to add to the refusal.
pub(super) fn conflict_kept(tree: &Path, sha: &str, env: &Env) -> Result<Vec<String>, String> {
    let unmerged = || {
        unmerged_of(crate::git_out(
            tree,
            &["diff", "--name-only", "--diff-filter=U"],
        ))
    };
    if unmerged()?.is_empty() {
        return Err(String::new());
    }
    let (code, _, err) = door(env, tree, &["--keep", RESOLVE, sha]);
    kept_of(code, &err, unmerged())
}

/// The unmerged paths of a `git diff --name-only --diff-filter=U` run, or, where git did not start (its tries spent,
/// `l7r_shared::spawn`), what to add to the refusal - 462 T650: it read as no path unmerged.
pub(super) fn unmerged_of(
    read: std::io::Result<std::process::Output>,
) -> Result<Vec<String>, String> {
    let o = read.map_err(|e| {
        format!("\n  its unmerged paths could not be read: git did not start ({e}) - run it again")
    })?;
    Ok(text(&o.stdout).lines().map(str::to_owned).collect())
}

/// [`conflict_kept`]'s answer from the resolve door's exit `code` and stderr `err` and the unmerged paths read after it, `left`: the
/// paths still unmerged where the door's word and the read agree, else what to add to the refusal. 462 T650: an unread `left` was
/// none, so a door that exited 0 over a conflict it left reported it resolved.
pub(super) fn kept_of(
    code: i32,
    err: &str,
    left: Result<Vec<String>, String>,
) -> Result<Vec<String>, String> {
    let left = left?;
    match code {
        0 if left.is_empty() => Ok(left),
        3 if !left.is_empty() => Ok(left),
        _ => Err(format!(
            "\n  its conflict's rules could not be asked (land --keep {RESOLVE}): {}",
            err.trim_end()
        )),
    }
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
