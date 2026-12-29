// The clone's commits replayed onto `staging`'s tip, never merged. Where the clone's HEAD does not hold the tip, its own commits ([`own`])
// are cherry-picked onto the tip in order by the carry's one pick (`carry/pick.rs`): its rules settle a conflict, an empty pick is
// skipped, and a task line of the clone's whose id the tip already holds is kept, so that `taken_ids` stops the filing on it and no
// task is lost. Each stays a commit of its own, with its message and authorship.
//
// So `staging` never takes a merge of the clone's, and the clone, moved onto the new tip afterward (`super::filing`), never gains a
// second merge base with it. With two, git merges against a virtual base that can hold a conflict of its own, and the filings after it
// stop one after another.
//
// The end is verified, never assumed: nothing in progress, unmerged, staged or changed; HEAD the replay's own line on the tip; and
// every path outside `specs/` that the clone's own commits changed and the tip did not (against their merge base) holding the clone's
// text. A change the replay dropped is said.

use std::path::Path;

use karo_gate_core::Reply;

use super::super::branches::{self, short, STAGING};
use super::super::carry::pick::{filing_held, pick, Lines, Picked, Stop as PickStop};
use super::super::carry::Rules;
use super::super::unfinished::{git, lines, refusals};
use super::{must, said, under, Stop};

// The replayed commit and what a rule resolved; or the files that stop (`tree` put back at `tip`).
pub(super) type Replayed = Result<(String, usize, Vec<String>), Stop>;

// The refs whose commits are never the clone's own: main's reach `staging` by the taking of main (`take_main.rs`), `develop`'s are
// `staging`'s promoted - a sync's merge of either brings commits the replay leaves to them.
// NAMES MAIN: reads main beside staging or develop
pub(super) const NOT_OWN: [&str; 2] = ["refs/remotes/origin/main", "refs/heads/develop"];

// `head`'s own commits that `tip` lacks, oldest first: `tip...head`'s right side. Left out are merges, a commit whose change `tip` holds
// (its patch id), a task filing `tip` holds by its boxes' ids and words and its plan lines (`carry/taken/filed.rs`), and [`NOT_OWN`]'s
// commits. Empty where `staging` holds every change of the clone's own.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_commits_replayed
// PROCESS: FILING_REPLAYED_NEVER_MERGED.held_commit_skipped
pub fn own(tree: &Path, head: &str, tip: &str) -> Result<Vec<String>, String> {
    let range = format!("{tip}...{head}");
    let mut args = vec![
        "rev-list".to_owned(),
        "--reverse".to_owned(),
        "--no-merges".to_owned(),
        "--cherry-pick".to_owned(),
        "--right-only".to_owned(),
        range,
    ];
    for r in NOT_OWN {
        if git(tree, &["rev-parse", "-q", "--verify", r])?.0 == 0 {
            args.push(format!("^{r}"));
        }
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    for sha in lines(&must(tree, &args)?) {
        if !filing_held(tree, &sha, tip)? {
            out.push(sha);
        }
    }
    Ok(out)
}

// The two ways on from an end that does not verify, as the decision's card gives them. The filing's commit is made by then, so it is the
// clone's HEAD that is filed again.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.end_verified
const WAY_ON: &str = "where another writer was in the scratch tree, file again: make file-staged COMMITTED=1; for a dropped change, \
                      merge staging in the clone by hand (git merge --no-edit refs/heads/staging), then make file-staged COMMITTED=1";

// `head`'s own commits replayed onto `tip` in the scratch tree `tree` (the file's opening comment): the new end, how many were made and
// the paths a rule resolved; or the stop. An end that does not verify is the error.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_commits_replayed
// PROCESS: FILING_REPLAYED_NEVER_MERGED.end_verified
pub(super) fn replayed(tree: &Path, head: &str, tip: &str) -> Result<Replayed, String> {
    must(tree, &["checkout", "-q", "--detach", tip])?;
    let own = own(tree, head, tip)?;
    let mut kept = Vec::new();
    for sha in &own {
        match picked(tree, sha, tip)? {
            Ok(k) => kept.extend(k),
            Err(stop) => return Ok(Err(stop)),
        }
    }
    kept.sort();
    kept.dedup();
    let mut every = refusals(tree)?;
    every.extend(shape(tree, tip, own.len())?);
    every.extend(dropped(tree, head, tip, &own, &kept)?);
    if !every.is_empty() {
        must(tree, &["reset", "-q", "--hard", tip])?;
        return Err(format!(
            "NOT VERIFIED - the clone's HEAD {} replayed onto staging {}, staging not moved: {} - {WAY_ON}",
            short(head),
            short(tip),
            every.join("; ")
        ));
    }
    let end = must(tree, &["rev-parse", "HEAD"])?;
    // the commits made, an empty pick's left out
    let made = must(tree, &["rev-list", "--count", &format!("{tip}..HEAD")])?;
    Ok(Ok((end, made.parse().unwrap_or_default(), kept)))
}

// `sha` picked onto HEAD of the scratch tree `tree`: the paths a rule resolved; or the stop, the tree put back at `tip`.
pub(super) fn picked(
    tree: &Path,
    sha: &str,
    tip: &str,
) -> Result<Result<Vec<String>, Stop>, String> {
    let why = match pick(tree, sha, Lines::Kept, Rules::Every)? {
        Picked::Done { kept, .. } => return Ok(Ok(kept)),
        Picked::Stopped { why, .. } => why,
    };
    let stops = match why {
        PickStop::Unresolved(stops) => stops,
        PickStop::Refused(why) | PickStop::Continue(why) => {
            vec![format!("{}: {why}", short(sha))]
        }
    };
    let _ = git(tree, &["cherry-pick", "--abort"]);
    must(tree, &["reset", "-q", "--hard", tip])?;
    Ok(Err(Stop::Merge(stops)))
}

// What does not hold of the replay's line in `tree`: no change left in the tree, and HEAD on `tip` by at most `picked` commits of its
// own, none a merge - a writer that committed, checked out or changed files in the scratch tree under the replay is said.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.end_verified
fn shape(tree: &Path, tip: &str, picked: usize) -> Result<Vec<String>, String> {
    let mut every = Vec::new();
    if !must(tree, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        every.push("the tree holds staged or changed files after the replay".to_owned());
    }
    let line = format!("{tip}..HEAD");
    let on_tip = git(tree, &["merge-base", "--is-ancestor", tip, "HEAD"])?.0 == 0;
    let merges = must(tree, &["rev-list", "--count", "--merges", &line])?;
    let count: usize = must(tree, &["rev-list", "--count", &line])?
        .parse()
        .unwrap_or(usize::MAX);
    if !on_tip || merges != "0" || count > picked {
        every.push(format!(
            "HEAD is not the replay's own line on staging {}: {count} commit(s), {merges} merge(s), for {picked} replayed",
            short(tip)
        ));
    }
    Ok(every)
}

// Each path outside `specs/` that the clone's own commits `own` changed, and that neither `tip` nor [`NOT_OWN`]'s refs changed since
// `head`'s merge base with `tip`, whose text at the tree's HEAD is not `head`'s: a change the replay dropped, said. A ledger part a
// rule of `kept` wrote is left out, since the clone's own new part takes the rows its replay rolled over from the one before it.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.end_verified
fn dropped(
    tree: &Path,
    head: &str,
    tip: &str,
    own: &[String],
    kept: &[String],
) -> Result<Vec<String>, String> {
    let base = must(tree, &["merge-base", head, tip])?;
    let changed = |args: &[&str]| -> Result<Vec<String>, String> { Ok(lines(&must(tree, args)?)) };
    let mut theirs = changed(&["diff", "--no-renames", "--name-only", &base, tip])?;
    for r in NOT_OWN {
        if git(tree, &["rev-parse", "-q", "--verify", r])?.0 == 0 {
            theirs.extend(changed(&["diff", "--no-renames", "--name-only", &base, r])?);
        }
    }
    let mut mine = Vec::new();
    for sha in own {
        mine.extend(changed(&[
            "diff-tree",
            "--no-commit-id",
            "--no-renames",
            "--name-only",
            "-r",
            sha,
        ])?);
    }
    mine.sort();
    mine.dedup();
    let mut out = Vec::new();
    for p in mine {
        let rolled = karo_records::ledger::folder::is_ledger(&p)
            && kept.iter().any(|k| k.starts_with(&format!("{p} (")));
        if p.starts_with("specs/") || theirs.contains(&p) || rolled {
            continue;
        }
        let blob = |rev: &str| {
            git(
                tree,
                &["rev-parse", "-q", "--verify", &format!("{rev}:{p}")],
            )
        };
        if blob(head)?.1.trim() != blob("HEAD")?.1.trim() {
            out.push(format!("HEAD does not hold the clone's {p}"));
        }
    }
    Ok(out)
}

// The reply "nothing to file" where `staging`'s tip is not under `from` and `from` holds no commit of its own that `staging` lacks
// ([`own`]): a clone whose filing was replayed but which could not be moved, and whose next filing would replay nothing. None
// otherwise, a filing owed. `moves` is whether `from` is the clone's own HEAD. The clone is then moved onto the tip ([`moved_plain`]), or
// the reply says why not: a clone left beside `staging` can file its task-adds a second time.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.held_commit_skipped
// PROCESS: FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout
pub(super) fn nothing_own(tree: &Path, from: &str, moves: bool) -> Result<Option<Reply>, String> {
    let tip = branches::tip(tree, STAGING)?.unwrap_or_default();
    if git(tree, &["merge-base", "--is-ancestor", &tip, from])?.0 == 0
        || !own(tree, from, &tip)?.is_empty()
    {
        return Ok(None);
    }
    let placed = if moves {
        moved_plain(tree, from, &tip)?.unwrap_or_else(|| {
            format!(
                "file-staged: the clone moved onto {STAGING}'s {} (477 T619)\n",
                short(&tip)
            )
        })
    } else {
        format!(
            "file-staged: the clone left where it stands, not moved onto {STAGING}'s {} - this door moves it only from its own HEAD (477 T619)\n",
            short(&tip)
        )
    };
    Ok(Some(said(
        format!(
            "file-staged: nothing to file - {STAGING} already holds every change of the clone's {} (replayed there, 477 T591)\n{placed}",
            short(from)
        ),
        String::new(),
        0,
    )))
}

// `tree` checked out at `to` after its filing, where its HEAD still stands at `head` ([`super::under`]). It is a plain checkout, which
// carries uncommitted work that `to` does not change. Returns none where the clone moved, else a note. Where the checkout stops, the
// clone is left at `head` and the note names the files that stop it (`karo_paths::behind`), the filing that takes them where they are the
// session's own records, and the checkout to run once another writer's are committed; without those names the clone can stand behind
// unnoticed. Nothing is laid on another writer's files: [`super::carried`] is for a tree of the project's own alone, where no session runs.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout
pub(super) fn moved_plain(tree: &Path, head: &str, to: &str) -> Result<Option<String>, String> {
    if let Some(note) = under(tree, head, to)? {
        return Ok(Some(note));
    }
    let (rc, out) = git(tree, &["checkout", "-q", "--detach", to])?;
    if rc == 0 {
        return Ok(None);
    }
    let files = karo_paths::behind::stopping(tree, to);
    let filing = (!files.is_empty()).then(|| {
        format!(
            " - the files that hold it: {}; the session's own records, file them now, which moves it: {};",
            files.join(", "),
            karo_paths::behind::command(&files)
        )
    });
    let filing = filing.unwrap_or_default();
    Ok(Some(format!(
        "file-staged: the clone left at its commit {}: its checkout of {STAGING}'s {} stops on uncommitted work ({}){filing} - another writer's, once that is committed: git -C {} checkout --detach {STAGING}\n",
        short(head),
        short(to),
        lines(&out).join(" | "),
        tree.display(),
    )))
}
