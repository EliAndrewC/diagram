// The clone's commit filed from a held tree (`l7r-gate land --file-onto-staging <sha>`, 464 T130), moved out of `file_staged.rs`
// at the 1,000-line bar (main repair r477).

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Base;

use super::super::branches::{self, short, STAGING};
use super::super::take_main::common_dir;
use super::super::unfinished::{git, lines, refusals_sparing};
use super::{filed, kept_ref, must, refused, said};

// THE CLONE'S COMMIT FILED FROM A HELD TREE (464 T130; the task line: "the sync files its own merge onto `staging`, or builder-brief
// does so itself before handing out"): `l7r-gate land --file-onto-staging <sha>`, run by a `develop` handout in the tree it holds,
// clean, right after it takes main (`builder_tree/base.rs`). Under the staged tiers the prompt hook's `sync-in` merges `origin/main`
// into the clone as a commit `staging` lacks, and every `make builder-brief` then refused until `make file-staged` was run by hand
// (2026-11-30, three times). The handout refuses only for the clone's OWN commits (`builder_tree/settled.rs`); a clone ahead of
// `staging` by the sync's merges alone has its HEAD brought under `staging` here, by [`filed`] - the swap, a fast-forward or its own
// commits replayed onto the tip (477 T591) - in the held tree, never the clone's: the clone's HEAD is not touched (a filing in the clone checks
// out and, on a stop, resets) unless a directory was held back, when the clone, or the tree filing its own HEAD, is moved beside
// the new tip by a plain checkout, its uncommitted work carried ([`kept_ref::beside`], 477 T44). The clone's HEAD is filed merged
// with its kept ref, as `make file-staged` files it ([`kept_ref::of_clone`], 477 T394). Refused (2), nothing done, off `staged`, in
// a tree not clean, with no `staging` or with `sha` naming no commit; a replay the rules cannot finish stops (1), `staging` unmoved, naming `make file-staged`; a clone whose own commits `staging`
// already holds files nothing (477 T591).
#[must_use]
pub fn file_from(tree: &Path, sha: &str) -> Reply {
    match from(tree, sha) {
        Ok(reply) => reply,
        Err(why) => said(String::new(), format!("file-staged: {why}\n"), 1),
    }
}

fn from(tree: &Path, sha: &str) -> Result<Reply, String> {
    let common = common_dir(tree)?;
    if l7r_shared::tiers::hand_in_base(&common) != Ok(Base::Staged) {
        return Ok(refused("hand-in-base is not staged, so the clone's commits are not filed onto staging (make tiers says the setting)"));
    }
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
    let clone = l7r_shared::layout::Layout::from_common(&common).coordinator();
    // the clone's HEAD beside its last held filing, by ref, as make file-staged files it (477 T394)
    let filing = kept_ref::of_clone(&clone, &head)?;
    // a clone whose own commits the filing replayed (477 T591): nothing of its own left to file
    if let Some(said) = super::replay::nothing_own(tree, &filing, false)? {
        return Ok(said);
    }
    // the idents' refs.json its change moved, regenerated atop it in this tree, as make file-staged does on the clone (477 T395)
    let (to_file, refs) = super::super::process_refs::handed(tree, &filing)?;
    Ok(match filed(tree, &to_file, None)? {
        Ok(d) => {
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
                    d.held_said(),
                    d.track.said()
                ),
                String::new(),
                0,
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
