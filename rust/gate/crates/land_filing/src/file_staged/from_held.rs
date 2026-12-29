// A commit filed from a clean tree, the clone's or its own (`karo-gate land --file-onto-staging <sha>`).

use std::path::Path;

use karo_gate_core::Reply;

use super::super::branches::{self, short, STAGING};
use super::super::common_dir;
use super::super::unfinished::{git, lines, refusals_sparing};
use super::{filed, kept_ref, must, refused, said, Done};

// The commit `sha` filed from the tree `tree`, which must be clean. Its callers: the filing beside a `develop` handout ([`file_beside`]),
// for the clone's HEAD where the clone's own commits change only spec and coordinator files (`settled.rs`'s `filing`);
// a close-out's brief, for its tree's own commits (`builder_brief/close_out.rs`); and `make task-add` in a released pool tree, for that
// tree's own commit (`task_add/released.rs`).
//
// The clone's HEAD, merged with its kept ref as `make file-staged` files it ([`kept_ref::of_clone`]), is brought under `staging` by
// [`filed`] in `tree` and not in the clone, since a filing checks out commits and resets on a stop. Where a directory was held back, the
// clone's place beside the new tip is kept by ref, and a tree that filed its own HEAD is moved there by a plain checkout
// ([`kept_ref::beside`]).
//
// What was held back of a commit that the clone does not have is on no tree a later filing files from, and a pool tree's next handout
// drops it: such a filing ends at 1, naming what was held, though the rest of it stands on `staging` (S2585). Of a commit the clone
// has, the clone keeps it, and the filing is good.
//
// Refused (2), nothing done: in a tree not clean, with no `staging`, or with `sha` naming no commit. A replay the rules
// cannot finish stops (1), `staging` unmoved, naming `make file-staged`. A clone whose own commits `staging` already holds files
// nothing.
#[must_use]
pub fn file_from(tree: &Path, sha: &str) -> Reply {
    match from(tree, sha) {
        Ok(reply) => reply,
        Err(why) => said(String::new(), format!("file-staged: {why}\n"), 1),
    }
}

// [`file_from`] of the clone's HEAD `sha`, from a standing scratch tree at `staging`'s tip: the filing a handout starts beside itself
// (`builder_tree/filing.rs`), which takes neither the builder's tree nor the clone's (`karo-gate land --file-beside <sha>`).
#[must_use]
pub fn file_beside(clone: &Path, sha: &str) -> Reply {
    match karo_gate_land_base::scratch_tree::standing(clone, STAGING) {
        Ok(tree) => file_from(tree.at(), sha),
        Err(why) => said(String::new(), format!("file-staged: {why}\n"), 1),
    }
}

fn from(tree: &Path, sha: &str) -> Result<Reply, String> {
    let common = common_dir(tree)?;
    let mut open = refusals_sparing(tree, &|_| false)?;
    open.extend(lines(
        &git(tree, &["status", "--porcelain", "--untracked-files=no"])?.1,
    ));
    if !open.is_empty() {
        return Ok(refused(&format!(
            "{} is not clean - the clone's commit is filed only from a clean held tree: {}",
            tree.display(),
            open.join("; ")
        )));
    }
    if branches::tip(tree, STAGING)?.is_none() {
        return Ok(refused(&format!(
            "{STAGING} does not exist - make tiers-init makes it"
        )));
    }
    let Some(head) = branches::tip(tree, sha)? else {
        return Ok(refused(&format!("{sha} names no commit")));
    };
    let before = must(tree, &["rev-parse", "HEAD"])?;
    if git(tree, &["merge-base", "--is-ancestor", &head, STAGING])?.0 == 0 {
        return Ok(said(
            format!(
                "file-staged: nothing to file - {STAGING} already holds the clone's {}\n",
                short(&head)
            ),
            String::new(),
            0,
        ));
    }
    let clone = karo_text::layout::Layout::from_common(&common).coordinator();
    // the clone's HEAD beside its last held filing, by ref, as make file-staged files it
    let filing = kept_ref::of_clone(&clone, &head)?;
    // a clone whose own commits a filing replayed: nothing of its own left to file
    if let Some(said) = super::replay::nothing_own(tree, &filing, false)? {
        return Ok(said);
    }
    // the idents' refs.json its change moved, regenerated atop it in this tree, as make file-staged does on the clone
    let (to_file, refs) = super::super::process_refs::handed(tree, &filing)?;
    Ok(match filed(tree, &to_file, None)? {
        Ok(d) => {
            let lost = !d.held.is_empty()
                && git(&clone, &["merge-base", "--is-ancestor", &head, "HEAD"])?.0 != 0;
            let (held, unkept) = if lost {
                (String::new(), unkept(&d, tree))
            } else {
                (d.held_said(), String::new())
            };
            let clone = kept_ref::beside(tree, &clone, &head, &before, &d)?;
            said(
                format!(
                    "{}file-staged: the clone's {}{} (the sync's merges of origin/main, its own spec-cycle commits) filed onto {STAGING} from {}, {} -> {} ({}); {clone}\n{}{}",
                    refs.unwrap_or_default(),
                    short(&head),
                    if filing == head { String::new() } else { format!(" with {}", kept_ref::REF) },
                    tree.display(),
                    short(&d.from),
                    short(&d.to),
                    d.how,
                    held,
                    d.track.said()
                ),
                unkept,
                i32::from(lost),
            )
        }
        Err(stop) => said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved: the clone's {} replayed onto {STAGING} stops on {} - file it from the clone: make file-staged\n",
                short(&head),
                lines(&stop.said().join("\n")).join("; ")
            ),
            1,
        ),
    })
}

// What `d` held back of a commit of `tree` that the clone does not have, and what files it.
fn unkept(d: &Done, tree: &Path) -> String {
    format!(
        "file-staged: held back, NOT filed: {}. The clone does not have it, and the next handout of {} drops it: file it from the coordinator's tree, whose next make file-staged after that takes it\n",
        super::held::Held::said_all(&d.held),
        tree.display()
    )
}
