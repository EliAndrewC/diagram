//! AN EJECTION OF A CHANGE ALREADY REVERTED ON STAGING (477 T467, `eject_revert`'s `Ejected::Settled`): settled, never the runner's
//! stop. lane-444 (2026-12-13 ~11:20Z) held 483 T59 (7237f27e26), which the correctness tier had reverted from `staging` by
//! db397c48e7 (r488); its first pass refused T59, the eject found nothing to revert, and the runner stopped three times until the
//! batch was ended by hand (ask:lane-444-double-eject ruled continue).
//!
//! Its repair is the earlier ejection's, so none is filed. The change leaves the batch (`gone`); where the candidate still holds its
//! code (the revert reached `staging` after the snapshot froze) the revert is picked onto the candidate, else the change reverted
//! there alone, a `revert` line of the candidate's ref naming it as an ejection's does - so a rebuild takes it again; where neither
//! applies the change is held out (468 T176). One `owed` line marked `info` says it.

use l7r_gate_land::land::branches::short;
use l7r_gate_land::land::eject_revert::of_record;
use serde_json::json;

use super::super::super::{git, HandIn, Lane};
use super::{clean, held_out, onto_candidate, ref_of, Out, Snap};

/// Whether the candidate's ref holds none of `sha`'s code: its `git revert` there stages nothing outside the record. The tree left
/// clean, at no particular commit (`onto_candidate` checks out the ref itself).
fn out_of_candidate(s: &Snap, sha: &str) -> bool {
    let tree = s.tree;
    clean(tree);
    let at = git(tree, &["checkout", "-q", "--detach", &ref_of(s.id)]).0 == Some(0);
    let reverts = at && git(tree, &["revert", "--no-commit", sha]).0 == Some(0);
    let staged = git(tree, &["diff", "--cached", "--name-only"]).1;
    let out = reverts && staged.lines().all(of_record);
    clean(tree);
    out
}

/// `h`, already reverted on `staging` by `revert` (none where no commit's message names it), settled for batch `s` (the module's
/// doc); `said` the owed line's opening, `spent` the fix-up an earlier ejection of the same reading dropped.
pub(in crate::runner::run) fn settled(
    l: &Lane,
    s: &Snap,
    h: &HandIn,
    revert: Option<&str>,
    spent: bool,
    said: &str,
) -> Result<Out, String> {
    let by = revert.map_or_else(
        || "a revert no message names".to_owned(),
        |r| format!("the revert {}", short(r)),
    );
    let gone = vec![h.commit.clone()];
    if out_of_candidate(s, &h.commit) {
        let line = format!("{said} - already reverted from staging by {by} and out of the candidate: settled, nothing ejected again");
        l.append("owed", &json!({"batch": s.id, "line": line, "info": true}))?;
        return Ok(Out {
            gone,
            dropped: spent,
            ..Out::default()
        });
    }
    let made: Vec<String> = revert.map(str::to_owned).into_iter().collect();
    match onto_candidate(l, s, h, &made, revert.unwrap_or(&h.commit), spent) {
        Ok((to, commits, dropped)) => {
            l.append(
                "revert",
                &json!({"branch": ref_of(s.id), "reverted": h.commit, "to": to, "snapshot": s.d, "batch": s.id,
                        "staging": revert, "commits": commits}),
            )?;
            let line = format!("{said} - already reverted from staging by {by}: settled, taken out of the candidate by {}, nothing ejected again", short(&to));
            l.append("owed", &json!({"batch": s.id, "line": line, "info": true}))?;
            Ok(Out {
                gone,
                dropped,
                ..Out::default()
            })
        }
        Err(why) => held_out(l, s, gone, spent, |named| {
            format!("{said} - already reverted from staging by {by}, whose revert on the candidate cannot be made ({why}); {named} held out of the candidate, and the rest runs again")
        }),
    }
}
