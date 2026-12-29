// Steps 6 to 8 of the hand-in (`hand_in.rs`'s doc): the markers, the first pass, the hand-in's own tick (`own_tick.rs`), the commit
// on the base, the swap onto `staging` and the keep.

use std::path::Path;
use std::time::SystemTime;

use karo_gate_core::Reply;
use karo_gate_land_filing::fast_track::{self, Track};
use karo_hooks::guards::conflict_marker_hooks::has_conflict;
use karo_text::logs_dir;

use super::super::unfinished::lines;
use super::{
    by_reading, claims_owed, copied, formatted::formatted, generated, git, io, late, must, others,
    own_tick, page, past_filing, plan, relocated, rerun, rows, said, settled, staged, staging,
    stepped, trial, unclosed, unreviewed, Asked, FirstPass, Hand,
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
    // Git's tree of all the tree holds once these are written ([`by_reading`]).
    read: String,
}

// What the commit came to: its sha and the tick's lines.
struct Made {
    sha: String,
    ticked: String,
    // The tasks its tick closed, each its feature and id; none for a build half.
    done: Vec<(String, String)>,
}

// Steps 6 to 8: the markers and the first pass asked, everything staged and committed on the base, the commit kept. `began` is when
// the apply's outcome began to be settled, the `settle` line's start.
pub(super) fn committed(
    hand: &mut Hand,
    first: FirstPass,
    began: SystemTime,
) -> Result<Reply, String> {
    if let Some(refused) = trial::mixed(hand)? {
        return Ok(refused);
    }
    let staged = match unmarked(hand, began)? {
        Ok(staged) => staged,
        Err(refused) => return Ok(refused),
    };
    let w = written(hand, &staged)?;
    if let Some(refused) = first_asked(hand, first, &w) {
        return Ok(refused);
    }
    let mut made = match made(hand, &w.message)? {
        Ok(made) => made,
        Err(refused) => return Ok(refused),
    };
    let trial = trial::aside(hand, &made.sha)?;
    if let Some(closed) = &trial {
        made.sha.clone_from(closed);
    }
    loop {
        let began = karo_os::cpu::began();
        let swap = staged::moved(hand, &made.sha);
        stepped(hand.f, "swap", began, i32::from(swap != Ok(None)));
        match swap {
            Ok(None) => break,
            // a move of `staging` that this hand-in reads nothing of sends it no further back than its swap
            Ok(Some(tip)) => match past_filing::carried(hand, &made.sha, &tip) {
                Some(again) => made.sha = again,
                None => return staged::carried(hand, &made.sha, tip, first),
            },
            Err(why) => return staged::refused(hand, &made.sha, &why),
        }
    }
    let base = hand.base.clone();
    let mut reply = kept(hand, &made, &w)?;
    // a feature it closed: `staging` holds the commit, so what stops this is said and undoes nothing
    let track = fast_track::handed_in(&hand.tree, &base, &made.sha);
    let said = track.unwrap_or_else(Track::Waits).said();
    let said = said.replace("file-staged: ", "hand-in: ");
    reply.stdout.insert_str(0, &said);
    if trial.is_some() {
        reply.stdout.insert_str(0, &trial::line(hand));
    }
    Ok(reply)
}

// The work staged, its paths; refused where a conflict's markers stand in one of them, or one is a log at the path it left. The `settle` line stepped from `began`.
fn unmarked(hand: &Hand, began: SystemTime) -> Result<Result<Vec<String>, Reply>, String> {
    let (tree, again) = (hand.tree.display().to_string(), rerun(hand));
    staging::all(&hand.tree)?;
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
    let strays = strayed(&hand.tree, &staged).join(" ");
    if !strays.is_empty() {
        let moved = relocated::VAR;
        return Ok(Err(settled(hand.f, began, said(format!("hand-in: refused - nothing committed: {tree} holds a log at its old path, which nothing reads; for each <old>=<new> below, add the old file's new rows to the new path and delete the old file, then run it again with {moved}=\"{strays}\" added: {again}\n"), 2))));
    }
    stepped(hand.f, "settle", began, 0);
    Ok(Ok(staged))
}

// Each file of `staged` that `tree` holds at the path a log has left, as `<old path>=<new path>`, the form `MOVED=` takes. A tree taken
// before the move may still write one there.
// PROCESS: DOCS_IN_ONE_TREE_BY_KIND.record_placed_by_who_cites_it
fn strayed(tree: &Path, staged: &[String]) -> Vec<String> {
    let held = staged.iter().filter(|p| tree.join(p).is_file());
    held.filter_map(|p| Some(format!("{p}={}", logs_dir::moved(p)?)))
        .collect()
}

// What the hand-in writes into its tree before its first pass reads it (`staged` the work's paths), and its commit's message. The
// `write` line stepped, its parts those that read more than the work's own files.
fn written(hand: &mut Hand, staged: &[String]) -> Result<Written, String> {
    let start = karo_os::cpu::began();
    // a late note this tree held beside its section, and so built, is handed in unmarked, to be archived with its task at the tick
    let unmarked = late::seen(hand)?;
    // a conversion's close-out is filed as its own task, the conversion left open to it
    let (message, closing) = super::closing::left(hand, hand.f.message())?;
    let message = staged::left_open(hand.f, message);
    // the feature's plan.md past the md-size bar is rolled over into its parts, which go into the commit
    let rolled = plan::rolled(&hand.tree, hand.f.feature(), hand.f.tasks())?;
    // a delta changing the Makefile carries its generated page, written again before the first pass reads it
    let page = page::regenerated(&hand.tree, staged);
    hand.f.part("own", start);
    // its ledger rows are written into the tree before the first pass reads the ledger, and committed with the work; a lost swap's
    // carry brings the rows already in its commit, so they are written once a run. They
    // come before the lists below, since a row may name a decision
    if hand.rows.is_none() {
        let (feature, tasks) = (hand.f.feature(), hand.f.tasks());
        let began = karo_os::cpu::began();
        let said = rows::written(&hand.tree, feature, tasks, hand.named.home);
        hand.f.part("rows", began);
        hand.rows = Some(said);
    }
    let rows = hand.rows.clone().unwrap_or_default();
    // the touched idents' refs.json and the claims' moved rows are written here, since the landing writes none; on a lost swap's
    // carry only those that `staging`'s move reaches
    let lists = karo_os::cpu::began();
    // what stands is staged and read whole once, for the lists and for the first pass, which would each look at every file again
    let read = staging::read(&hand.tree)?;
    let cache = hand.cache();
    let (generated, regenerated, rekey) = by_reading(&hand.tree, Some(&read), || {
        generated::written(&hand.tree, &hand.base, &hand.listed, cache.as_deref())
    })?;
    let read = generated::read_again(&hand.tree, &regenerated)?;
    hand.f.part("lists", lists);
    hand.listed.clone_from(&hand.base);
    if let Some(said) = rekey {
        hand.unmoved = said;
    }
    // each is named in the resolved list, so that a resume after a refusal below holds it as a rule's
    hand.noted(&regenerated)?;
    // the commit is marked where every such write ran, so that the landing files none for it (`rows_filed.rs`)
    let message = rows::stamped(&message, rows.is_empty());
    stepped(hand.f, "write", start, 0);
    Ok(Written {
        unmarked,
        rolled,
        page,
        generated,
        rows,
        closing,
        message,
        read,
    })
}

// The first pass asked of the work, its `first-pass` line stepped; its refusal, none where it passed or the commit was carried.
fn first_asked(hand: &Hand, first: FirstPass, w: &Written) -> Option<Reply> {
    // a carried commit's first pass was answered before its swap was lost, and is not asked again
    if hand.carried {
        return None;
    }
    let ((tree, base), again) = (where_of(hand), rerun(hand));
    let kind = hand.f.kind().unwrap_or_default();
    let began = karo_os::cpu::began();
    let message = w.message.as_str();
    let asked = Asked {
        tree: &hand.tree,
        base: &hand.base,
        feature: hand.f.feature(),
        tasks: hand.f.tasks(),
        note: message.lines().next().unwrap_or_default(),
        message,
        kind: &kind,
    };
    let reasons = by_reading(&hand.tree, Some(&w.read), || first(&asked));
    stepped(hand.f, "first-pass", began, i32::from(!reasons.is_empty()));
    (!reasons.is_empty()).then(|| said(format!("hand-in: refused by the first pass - nothing committed, the work applied onto {tree}'s base {base} uncommitted; answer each, then run it again ({again}):\n  {}\n", reasons.join("\n  ")), 2))
}

// Everything staged, the tick carried and the one commit made on the base; the reply where there is nothing to commit, the tick refuses
// or git's commit fails.
fn made(hand: &mut Hand, message: &str) -> Result<Result<Made, Reply>, String> {
    let ((tree, base), again) = (where_of(hand), rerun(hand));
    // the records a clear first pass wrote into the tree go into the commit with the work
    let began = karo_os::cpu::began();
    staging::all(&hand.tree)?;
    let staged = lines(&must(
        &hand.tree,
        &["diff", "--cached", "--name-only", "HEAD"],
    )?);
    if staged.is_empty() {
        hand.spent()?;
        return Ok(Err(said(format!("hand-in: nothing to hand in - the base {base} already holds every change of the work (its scratch commit {}); make builder-tree-release T={} F={} frees the tree\n", Hand::short(&hand.sha), hand.f.tasks().join(","), hand.f.feature()), 2)));
    }
    // the staging is a part of the tick's step, timed as its own
    hand.f.part("stage", began);
    // PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
    // the hand-in carries its tick - box, note and archive move - in its one commit
    let ticked = match own_tick::in_commit(hand, message, &staged, began)? {
        Ok(done) => done,
        Err(refused) => return Ok(Err(refused)),
    };
    let began = karo_os::cpu::began();
    let (rc, out) = commit(hand, message)?;
    stepped(hand.f, "commit", began, rc);
    if rc != 0 {
        return Ok(Err(said(format!("hand-in: git commit failed in {tree} - nothing committed; the work stands applied, uncommitted; run it again: {again}\n{}\n", out.trim()), 1)));
    }
    let sha = must(&hand.tree, &["rev-parse", "HEAD"])?;
    Ok(Ok(Made {
        sha,
        ticked,
        done: own_tick::closed(hand.f, message),
    }))
}

// The commit `made` kept on its task branch and the tree released, the notices read before the release; the hand-in's end said with every line `w` wrote.
fn kept(hand: &mut Hand, made: &Made, w: &Written) -> Result<Reply, String> {
    let ((tree, base), sha) = (where_of(hand), made.sha.as_str());
    let began = karo_os::cpu::began();
    // a copied measurement script is flagged, never refused; read before the keep releases the tree
    let flagged = copied::notice(&hand.tree, &hand.base, sha);
    // a feature with no plan review that the work brings into the batch is told
    let brought = unreviewed::notice(&hand.tree, &hand.base, sha);
    // a file of another task or feature that it changes is named
    let of = (hand.f.feature(), hand.f.tasks());
    let others = others::notice((&hand.tree, &hand.base, sha), of, &made.done)?;
    // the claims its commit owes a check are read before the keep releases the tree, and said on the lane's owed line once it is
    // kept
    let commit = claims_owed::Commit {
        tree: &hand.tree,
        base: &hand.base,
        sha,
        feature: hand.f.feature(),
        tasks: hand.f.tasks(),
    };
    let owed = hand.f.timed("claims", || claims_owed::owed(&commit));
    // a feature its ticks left with no task and could not close, read before the release too
    let left = unclosed::found(&hand.tree, &made.done);
    let common = karo_text::layout::common_dir(&hand.tree);
    let mut kept = hand.f.kept(sha, Some(staged::WORD));
    let noted = || claims_owed::notice(&commit, common.as_deref(), &owed);
    let owing = (kept.code == 0).then(noted).unwrap_or_default();
    let unclosed = (kept.code == 0)
        .then(|| unclosed::notice(common.as_deref(), sha, &left))
        .unwrap_or_default();
    // a task done gives up its place among the first of the priority
    let off = common
        .filter(|_| kept.code == 0)
        .map_or_else(String::new, |c| own_tick::off_the_list(&c, &made.done));
    hand.spent()?;
    stepped(hand.f, "keep", began, kept.code);
    let moved = staged::said_moved(hand.tries);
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
        "hand-in: the work applied onto {tree}'s base {base}, verified, and committed there{moved}\n{}{unmarked}{rolled}{page}{generated}{}{rows}{closing}{flagged}{others}{brought}{owing}{unclosed}{off}{}",
        made.ticked,
        hand.unmoved,
        kept.stdout
    );
    Ok(kept)
}

// The hand-in's commit, with the message the first pass was asked of. Where that is the scratch commit's own it is taken with its
// author and time (`git commit -C`), which the carried rule keys on; else `message` is written under the same author and time. A
// resume keeps the scratch commit the first run made, so a builder who ran again with a corrected `MSG=` would otherwise have the
// new message judged and the old one committed.
fn commit(hand: &Hand, message: &str) -> Result<(i32, String), String> {
    let mut args = vec!["commit", "-q"];
    if formatted(hand)? {
        args.push("--no-verify");
    }
    let scratch = must(&hand.tree, &["log", "-1", "--format=%B", &hand.sha])?;
    if scratch.trim() == message.trim() {
        args.extend(["-C", &hand.sha]);
        return git(&hand.tree, &args);
    }
    let author = must(
        &hand.tree,
        &["log", "-1", "--format=%an <%ae>%n%aI", &hand.sha],
    )?;
    let (who, when) = author
        .trim()
        .split_once('\n')
        .unwrap_or((author.trim(), ""));
    let file = hand.file("message");
    io(std::fs::write(&file, message))?;
    let (who, when) = (format!("--author={who}"), format!("--date={when}"));
    let file = file.to_string_lossy();
    args.extend([who.as_str(), &when, "-F", &file]);
    git(&hand.tree, &args)
}
