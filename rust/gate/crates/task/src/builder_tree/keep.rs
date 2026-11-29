//! A STAGED INTEGRATE REPAIR'S HANDOUT (feature 464 T03; 461 T95's conflict-kept form): `take <tasks> <feature> at=<ref>
//! keep=merge:<main>|revert:<change>` hands the tree out at `<ref>` (`staging`, as `make builder-brief` asks it for a `why` `main` or
//! `revert` entry), builds on no done commit - for a revert the failing change's done commit would be applied, the opposite of the
//! repair - and then runs the gate binary's `land --keep <form> <sha>` door in it: main merged in uncommitted, the taking's rules
//! first, or the change reverted uncommitted with the record put back, and what stops LEFT unmerged for the builder (exit 3, said);
//! a refusal releases the hold. The land crate builds on this one, so the door is a program (`Env::land`), as `base.rs`'s are.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;

use super::base::door;
use super::{refused, release, Env, Pool};

/// `keep`'s door run in the held `tree`: what was said, or why the handout is refused. None asked, nothing done.
pub(super) fn keep_in(tree: &Path, keep: Option<&str>, env: &Env) -> Result<String, String> {
    let Some(asked) = keep else {
        return Ok(String::new());
    };
    let Some((form, sha)) = asked
        .split_once(':')
        .filter(|(f, s)| !f.is_empty() && !s.is_empty())
    else {
        return Err(format!("builder-tree: refused - no tree handed out: keep={asked} is no form: keep=merge:<sha> or keep=revert:<sha>\n"));
    };
    let (code, out, err) = door(env, tree, &["--keep", form, sha]);
    let mut said = String::new();
    match code {
        0 => {
            let _ = write!(said, "builder-tree: {err}");
        }
        3 => {
            let paths = out.split_whitespace().collect::<Vec<_>>().join(" ");
            let _ = writeln!(said, "builder-tree: {}builder-tree: left unmerged for the builder: {paths} (resolve each, `git add` it; the builder's done hands it in)", err);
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
    match keep_in(&tree, keep, env) {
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
