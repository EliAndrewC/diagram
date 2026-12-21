// Steps 6 to 8 of the hand-in (`hand_in.rs`'s doc), split out of it at the 1,000-line bar (486 T05): the markers, the first pass,
// the hand-in's own tick (`own_tick.rs`), the commit on the base, the swap onto `staging` and the keep.

use std::time::SystemTime;

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_hooks::guards::conflict_marker_hooks::has_conflict;

use super::super::unfinished::lines;
use super::{
    copied, decisions, direct, generated, late, must, own_tick, page, plan, rerun, rows, said,
    settled, staged, stepped, unreviewed, Asked, FirstPass, Hand,
};

// Steps 6 to 8: the markers and the first pass asked, everything staged and committed on the base, the commit kept; `began` when
// the apply's outcome began to be settled, the `settle` line's start (462 T610).
pub(super) fn committed(
    hand: &mut Hand,
    first: FirstPass,
    began: SystemTime,
) -> Result<Reply, String> {
    let (tree, base) = (
        hand.tree.display().to_string(),
        Hand::short(&hand.base).to_owned(),
    );
    let again = rerun(hand);
    must(&hand.tree, &["add", "-A"])?;
    let staged = lines(&must(
        &hand.tree,
        &["diff", "--cached", "--name-only", "HEAD"],
    )?);
    // PROCESS: CONFLICT_MARKERS_NEVER_STAGED.tool_commits
    let marked = |path: &&String| {
        std::fs::read_to_string(hand.tree.join(path)).is_ok_and(|t| has_conflict(&t))
    };
    if let Some(path) = staged.iter().find(marked) {
        return Ok(settled(hand.f, began, said(format!("hand-in: refused - nothing committed: a conflict's markers stand in {path} of {tree}; resolve them, then run it again: {again}\n"), 2)));
    }
    stepped(hand.f, "settle", began, 0);
    // 477 T42: a late note this tree held - beside its section, so built - handed in unmarked, archived with its task at the tick
    let unmarked = late::seen(hand)?;
    // 477 T328: the feature's plan.md past the md-size bar rolled over into its parts, which go into the commit
    let rolled = plan::rolled(hand)?;
    // 474 T39: a delta changing the Makefile carries its page, regenerated before the first pass reads it
    let page = page::regenerated(&hand.tree, &staged);
    // 486 T10 (plan D7): and the touched idents' refs.json and the claims' moved rows, the landing writing none
    let (generated, regenerated) = generated::written(&hand.tree, &hand.base)?;
    // 485 T115: each one named in the resolved list, so a resume after a refusal below holds it as a rule's
    hand.noted(&regenerated)?;
    // 486 T09 (plan D7): its ledger rows written into the tree before the first pass reads the ledger, committed with the work
    let rows = rows::written(&hand.tree, hand.f.feature(), hand.f.tasks());
    // ...and its commit marked where they were, so the landing reads it as no earlier hand-in (`rows_filed.rs`)
    let message = rows::stamped(&hand.f.message(), rows.is_empty());
    let kind = hand.f.kind().unwrap_or_default();
    let began = SystemTime::now();
    // a carried commit's first pass was answered before its swap was lost: its rows are the builder's own files (D17 step 4)
    let reasons = if hand.carried {
        Vec::new()
    } else {
        first(&Asked {
            tree: &hand.tree,
            base: &hand.base,
            feature: hand.f.feature(),
            tasks: hand.f.tasks(),
            note: message.lines().next().unwrap_or_default(),
            message: &message,
            kind: &kind,
            staged: hand.knob == Base::Staged,
        })
    };
    if !hand.carried {
        stepped(hand.f, "first-pass", began, i32::from(!reasons.is_empty()));
    }
    if !reasons.is_empty() {
        return Ok(said(format!("hand-in: refused by the first pass - nothing committed, the work applied onto {tree}'s base {base} uncommitted; answer each, then run it again ({again}):\n  {}\n", reasons.join("\n  ")), 2));
    }
    // the records a clear first pass wrote into the tree go into the commit with the work (D4)
    let began = SystemTime::now();
    must(&hand.tree, &["add", "-A"])?;
    let staged = lines(&must(
        &hand.tree,
        &["diff", "--cached", "--name-only", "HEAD"],
    )?);
    if staged.is_empty() {
        hand.spent()?;
        return Ok(said(format!("hand-in: nothing to hand in - the base {base} already holds every change of the work (its scratch commit {}); make builder-tree-release T={} F={} frees the tree\n", Hand::short(&hand.sha), hand.f.tasks().join(","), hand.f.feature()), 2));
    }
    // 477 T623: the tick's span opens on this staging, its own part
    hand.f.part("stage", began);
    // PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
    // 486 T05 (plan D2): the hand-in carries its tick - box, note and archive move - into its one commit
    let (ticked, tick_only) = match own_tick::in_commit(hand, &message, &staged, began)? {
        Ok(done) => done,
        Err(refused) => return Ok(refused),
    };
    let began = SystemTime::now();
    let (rc, out) = decisions::commit(hand, &message)?;
    stepped(hand.f, "commit", began, rc);
    if rc != 0 {
        return Ok(said(format!("hand-in: git commit failed in {tree} - nothing committed; the work stands applied, uncommitted; run it again: {again}\n{}\n", out.trim()), 1));
    }
    let sha = must(&hand.tree, &["rev-parse", "HEAD"])?;
    let onto = staged::onto(hand.f, hand.knob);
    if onto {
        let began = SystemTime::now();
        let swap = staged::moved(hand, &sha);
        stepped(hand.f, "swap", began, i32::from(swap != Ok(None)));
        match swap {
            Ok(None) => {}
            Ok(Some(tip)) => return staged::carried(hand, &sha, tip, first),
            Err(why) => return staged::refused(hand, &sha, &why),
        }
    }
    let began = SystemTime::now();
    // a copied measurement script flagged, never refused (461 T211), read before the keep releases the tree
    let flagged = copied::notice(&hand.tree, &hand.base, &sha);
    // a feature with no plan review the work brings into the batch, told (497 T71)
    let brought = unreviewed::notice(&hand.tree, &hand.base, &sha);
    let mut kept = hand.f.kept(&sha, Some(staged::word(hand.f, hand.knob)));
    hand.spent()?;
    stepped(hand.f, "keep", began, kept.code);
    let direct = landed_direct(hand, &sha, &tick_only, onto && kept.code == 0)?;
    let moved = staged::said_moved(onto, hand.tries);
    kept.stdout = format!(
        "hand-in: the work applied onto {tree}'s base {base}, verified, and committed there{moved}\n{ticked}{unmarked}{rolled}{page}{generated}{rows}{flagged}{brought}{}{}",
        direct.unwrap_or_default(),
        kept.stdout
    );
    Ok(kept)
}

// A [blocking] hand-in of tooling only, on `staging` now, landed on main at once by land-tooling's route (468 T46, `direct.rs`),
// asked only where `asked` (the commit went onto `staging` and its keep held); its line, the `direct` step stepped beside it.
fn landed_direct(
    hand: &Hand,
    sha: &str,
    tick_only: &[String],
    asked: bool,
) -> Result<Option<String>, String> {
    let began = SystemTime::now();
    let direct = if asked {
        direct::at_hand_in(hand.f, &hand.tree, sha, tick_only)?
    } else {
        None
    };
    if let Some(line) = &direct {
        stepped(
            hand.f,
            "direct",
            began,
            i32::from(!line.contains("landed on main at once")),
        );
    }
    Ok(direct)
}
