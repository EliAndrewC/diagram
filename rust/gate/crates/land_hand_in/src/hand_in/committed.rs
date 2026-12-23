// Steps 6 to 8 of the hand-in (`hand_in.rs`'s doc), split out of it at the 1,000-line bar (486 T05): the markers, the first pass,
// the hand-in's own tick (`own_tick.rs`), the commit on the base, the swap onto `staging` and the keep.

use std::time::SystemTime;

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_hooks::guards::conflict_marker_hooks::has_conflict;

use super::super::unfinished::lines;
use super::{
    claims_owed, copied, crossed, decisions, direct, generated, late, must, own_tick, page,
    past_filing, plan, rerun, rows, said, settled, staged, stepped, unreviewed, Asked, FirstPass,
    Hand,
};

// The tree as the hand-in shows it in its lines, and the base's short sha.
fn where_of(hand: &Hand) -> (String, String) {
    (
        hand.tree.display().to_string(),
        Hand::short(&hand.base).to_owned(),
    )
}

// What the hand-in wrote into its tree before its first pass, each said in its end's line, and its commit's message.
struct Written {
    unmarked: String,
    rolled: String,
    page: &'static str,
    generated: String,
    rows: String,
    closing: String,
    message: String,
}

// What the commit came to: its sha, the tick's line and the tasks the tick alone wrote.
struct Made {
    sha: String,
    ticked: String,
    tick_only: Vec<String>,
}

// Steps 6 to 8: the markers and the first pass asked, everything staged and committed on the base, the commit kept; `began` when
// the apply's outcome began to be settled, the `settle` line's start (462 T610).
pub(super) fn committed(
    hand: &mut Hand,
    first: FirstPass,
    began: SystemTime,
) -> Result<Reply, String> {
    let staged = match unmarked(hand, began)? {
        Ok(staged) => staged,
        Err(refused) => return Ok(refused),
    };
    let w = written(hand, &staged)?;
    if let Some(refused) = first_asked(hand, first, &w.message) {
        return Ok(refused);
    }
    // 501 T42: the work compiled on `staging`'s tip where the two changes meet, a carry's again
    if let Some(refused) = crossed::asked(hand)? {
        return Ok(refused);
    }
    let mut made = match made(hand, &w.message)? {
        Ok(made) => made,
        Err(refused) => return Ok(refused),
    };
    let onto = staged::onto(hand.f, hand.knob);
    // 502 T86: the turn of a hand-in that built its own tools first
    hand.waited();
    while onto {
        let began = SystemTime::now();
        let swap = staged::moved(hand, &made.sha);
        stepped(hand.f, "swap", began, i32::from(swap != Ok(None)));
        match swap {
            Ok(None) => break,
            // 501 T91: a move this hand-in reads nothing of sends it no further back than its swap
            Ok(Some(tip)) => match past_filing::carried(hand, &made.sha, &tip) {
                Some(again) => made.sha = again,
                None => return staged::carried(hand, &made.sha, tip, first),
            },
            Err(why) => return staged::refused(hand, &made.sha, &why),
        }
    }
    // the next hand-in's turn: what is left moves no `staging`
    hand.turn = None;
    kept(hand, &made, &w, onto)
}

// The work staged, its paths; refused where a conflict's markers stand in one of them. The `settle` line stepped from `began`.
fn unmarked(hand: &Hand, began: SystemTime) -> Result<Result<Vec<String>, Reply>, String> {
    let (tree, again) = (hand.tree.display().to_string(), rerun(hand));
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
        return Ok(Err(settled(hand.f, began, said(format!("hand-in: refused - nothing committed: a conflict's markers stand in {path} of {tree}; resolve them, then run it again: {again}\n"), 2))));
    }
    stepped(hand.f, "settle", began, 0);
    Ok(Ok(staged))
}

// What the hand-in writes into its tree before its first pass reads it (`staged` the work's paths), and its commit's message.
fn written(hand: &mut Hand, staged: &[String]) -> Result<Written, String> {
    // 477 T42: a late note this tree held - beside its section, so built - handed in unmarked, archived with its task at the tick
    let unmarked = late::seen(hand)?;
    // 500 T62: a conversion's close-out filed as its own task, the conversion left open to it
    let (message, closing) = super::closing::left(hand, hand.f.message())?;
    // 477 T328: the feature's plan.md past the md-size bar rolled over into its parts, which go into the commit
    let rolled = plan::rolled(hand)?;
    // 474 T39: a delta changing the Makefile carries its page, regenerated before the first pass reads it
    let page = page::regenerated(&hand.tree, staged);
    // 486 T10 (plan D7): and the touched idents' refs.json and the claims' moved rows, the landing writing none
    // ...on a lost swap's carry only those `staging`'s move reaches (501 T75)
    let (generated, regenerated) =
        generated::written(&hand.tree, &hand.base, &hand.listed, &mut hand.tool)?;
    hand.listed.clone_from(&hand.base);
    // 485 T115: each one named in the resolved list, so a resume after a refusal below holds it as a rule's
    hand.noted(&regenerated)?;
    // 486 T09 (plan D7): its ledger rows written into the tree before the first pass reads the ledger, committed with the work
    let rows = rows::written(&hand.tree, hand.f.feature(), hand.f.tasks());
    // ...and its commit marked where they were, so the landing reads it as no earlier hand-in (`rows_filed.rs`)
    let message = rows::stamped(&message, rows.is_empty());
    Ok(Written {
        unmarked,
        rolled,
        page,
        generated,
        rows,
        closing,
        message,
    })
}

// The first pass asked of the work, its `first-pass` line stepped; its refusal, none where it passed or the commit was carried.
fn first_asked(hand: &Hand, first: FirstPass, message: &str) -> Option<Reply> {
    // a carried commit's first pass was answered before its swap was lost: its rows are the builder's own files (D17 step 4)
    if hand.carried {
        return None;
    }
    let ((tree, base), again) = (where_of(hand), rerun(hand));
    let kind = hand.f.kind().unwrap_or_default();
    let began = SystemTime::now();
    let reasons = first(&Asked {
        tree: &hand.tree,
        base: &hand.base,
        feature: hand.f.feature(),
        tasks: hand.f.tasks(),
        note: message.lines().next().unwrap_or_default(),
        message,
        kind: &kind,
        staged: hand.knob == Base::Staged,
    });
    stepped(hand.f, "first-pass", began, i32::from(!reasons.is_empty()));
    (!reasons.is_empty()).then(|| said(format!("hand-in: refused by the first pass - nothing committed, the work applied onto {tree}'s base {base} uncommitted; answer each, then run it again ({again}):\n  {}\n", reasons.join("\n  ")), 2))
}

// Everything staged, the tick carried and the one commit made on the base; the reply where there is nothing to commit, the tick refuses
// or git's commit fails.
fn made(hand: &mut Hand, message: &str) -> Result<Result<Made, Reply>, String> {
    let ((tree, base), again) = (where_of(hand), rerun(hand));
    // the records a clear first pass wrote into the tree go into the commit with the work (D4)
    let began = SystemTime::now();
    must(&hand.tree, &["add", "-A"])?;
    let staged = lines(&must(
        &hand.tree,
        &["diff", "--cached", "--name-only", "HEAD"],
    )?);
    if staged.is_empty() {
        hand.spent()?;
        return Ok(Err(said(format!("hand-in: nothing to hand in - the base {base} already holds every change of the work (its scratch commit {}); make builder-tree-release T={} F={} frees the tree\n", Hand::short(&hand.sha), hand.f.tasks().join(","), hand.f.feature()), 2)));
    }
    // 477 T623: the tick's span opens on this staging, its own part
    hand.f.part("stage", began);
    // PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
    // 486 T05 (plan D2): the hand-in carries its tick - box, note and archive move - into its one commit
    let (ticked, tick_only) = match own_tick::in_commit(hand, message, &staged, began)? {
        Ok(done) => done,
        Err(refused) => return Ok(Err(refused)),
    };
    let began = SystemTime::now();
    let (rc, out) = decisions::commit(hand, message)?;
    stepped(hand.f, "commit", began, rc);
    if rc != 0 {
        return Ok(Err(said(format!("hand-in: git commit failed in {tree} - nothing committed; the work stands applied, uncommitted; run it again: {again}\n{}\n", out.trim()), 1)));
    }
    let sha = must(&hand.tree, &["rev-parse", "HEAD"])?;
    Ok(Ok(Made {
        sha,
        ticked,
        tick_only,
    }))
}

// The commit `made` kept on its task branch and the tree released, the notices read before the release, the direct landing asked
// where `onto` took it to `staging`; the hand-in's end said with every line `w` wrote.
fn kept(hand: &mut Hand, made: &Made, w: &Written, onto: bool) -> Result<Reply, String> {
    let ((tree, base), sha) = (where_of(hand), made.sha.as_str());
    let began = SystemTime::now();
    // a copied measurement script flagged, never refused (461 T211), read before the keep releases the tree
    let flagged = copied::notice(&hand.tree, &hand.base, sha);
    // a feature with no plan review the work brings into the batch, told (497 T71)
    let brought = unreviewed::notice(&hand.tree, &hand.base, sha);
    // the claims its commit owes a check, read before the keep and said on the lane's owed line once it is kept (497 T59)
    let commit = claims_owed::Commit {
        tree: &hand.tree,
        base: &hand.base,
        sha,
        feature: hand.f.feature(),
        tasks: hand.f.tasks(),
    };
    let owed = claims_owed::owed(&commit);
    let common = l7r_base::layout::common_dir(&hand.tree);
    let mut kept = hand.f.kept(sha, Some(staged::word(hand.f, hand.knob)));
    let noted = || claims_owed::notice(&commit, common.as_deref(), &owed);
    let owing = (kept.code == 0).then(noted).unwrap_or_default();
    hand.spent()?;
    stepped(hand.f, "keep", began, kept.code);
    let direct = landed_direct(hand, sha, &made.tick_only, onto && kept.code == 0)?;
    let moved = staged::said_moved(onto, hand.tries);
    let Written {
        unmarked,
        rolled,
        page,
        generated,
        rows,
        closing,
        ..
    } = w;
    kept.stdout = format!(
        "hand-in: the work applied onto {tree}'s base {base}, verified, and committed there{moved}\n{}{unmarked}{rolled}{page}{generated}{rows}{closing}{flagged}{brought}{owing}{}{}",
        made.ticked,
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
