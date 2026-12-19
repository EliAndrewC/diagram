// MAIN TAKEN INTO `staging` (feature 461 T131, plan D18; `l7r-gate land --take-main`, run in a tool-owned tree): two things reach
// main without passing `staging` - the coordinator's filings and the landing's own commits (the ticks, a fix-up, a tooling
// landing) - and a builder fills a plan stub the coordinator filed, so both must be under `staging` before its hand-in.
//
// In a tree that is clean, where `origin/main` (as last fetched: the callers - a handout, a tier's loop - fetch, this does not)
// holds commits `staging` lacks: the tree is detached at `staging`'s tip, `origin/main` merged there, the merge committed and
// `staging` moved to it by the swap ([`branches::advance`]); a lost swap is done again on the tip that stands, at most [`TAKE_TRIES`]
// times. The tree is left detached at the tip `staging` holds. One `take-main` line on the lane's log (`main`, `to`).
//
// THE CARRY'S RULES UNDER A MERGE (D18's "To confirm", each proved on a scratch repository by this module's tests):
// - [`carry::resolve_all`] resolves from the index's three stages, which a merge has as a pick does; the sha it is given is the
//   merged commit, `origin/main`'s tip. Every rule but the review record's carries over unchanged.
// - the union files: the merge runs with git's `union` driver failing (`carry::ledger::NO_UNION`), as a pick does, so
//   the review ledger's month files (`docs/records/review-ledger/`) are merged by their rows - a deliberate deviation from D18's "the ledgers git's union", written before
//   461 T149 measured union writing a row both sides hold twice; main's landing and a hand-in's tree write the same rows.
// - the review record (`specs/*/plan-review.json`) has ITS OWN FORM here ([`records`]): the registered driver runs where the
//   clone's config defines it (D18), and a record still unmerged is merged in process by the record's plain three-way merge
//   beside the merged plan.md. The carry's form is a pick's - it reads the commit's parent to tell the carried commit's own
//   entries from the rest (461 T147), and a merged tip's parent says nothing of the entries main gained before its tip.
// - the verified end: [`carry::missing`] holds under a merge - it names a file of main's tip the merge dropped (red first: a
//   merge made by `-s ours`) and nothing after a true merge. It reads the tip's own files only, so the merge's end asks more,
//   its own form ([`verified`]): nothing in progress, unmerged or staged, the merge's first parent the tip `staging` held, and
//   `origin/main` an ancestor of it.
//
// MAIN'S COPIES OF `staging`'S OWN CHANGES are taken by steps, `staging`'s side of them kept ([`copies`], 489 T84).
//
// A MERGE THE RULES CANNOT FINISH is aborted - the tree back at `staging`'s tip, `staging` unmoved - and filed as ONE `integrate`
// repair entry, `why` `main`: its `batch` is `main-<origin/main's sha>` and its `ejected` empty, so the writer's filed-once rule
// (`l7r_shared::lane_log::write::file`) keeps one entry a tip of main however many handouts and tier loops meet the conflict, and
// the `take-main` line that names it (`main`, `conflict`, `repair`) is written with the entry, once. Its `units` are the files
// with why each stops, its `attempt` one line saying what was merged into what.

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::lane_log::write;
use serde_json::json;

// The stops no rule can flip, read by the lane's wait over a moved pair (470 T121).
pub use super::carry::{NOT_HELD, NO_RULE, ONE_SIDE};

use super::branches::{self, short, Swap, MAIN, STAGING};
use super::carry::{self, Form};
use super::unfinished::{git, git_dir, lines, refusals};

// A lost swap is done again this many times before the taking gives up (a GUESS knob, `docs/process/audits/take-main-tries.md`: a swap is lost only to a hand-in or a
// tier's move made during one merge, seconds; three in a row is a writer in a loop, which a fourth try would not outlast).
pub const TAKE_TRIES: usize = 3;

// One merge's end: the merge commit and what was resolved, or the files that stop.
type Merged = Result<(String, Vec<String>), Vec<String>>;

// What the taking came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Took {
    // `staging` already holds `origin/main`: nothing merged, nothing written.
    Held,
    // Merged and `staging` moved: `to` the merge commit, `resolved` each conflicting file with the rule that resolved it.
    Merged {
        main: String,
        to: String,
        resolved: Vec<String>,
    },
    // The rules could not finish the merge: aborted, `staging` unmoved, the repair entry `repair` filed for `files`.
    Conflict {
        main: String,
        files: Vec<String>,
        repair: String,
    },
}

// The git common directory of `tree`'s clone, where the lane's log and its repairs stand.
pub(super) fn common_dir(tree: &Path) -> Result<PathBuf, String> {
    let (rc, out) = git(
        tree,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    if rc != 0 {
        return Err(format!("{} is no git tree: {}", tree.display(), out.trim()));
    }
    Ok(PathBuf::from(out.trim()))
}

// The review records among `unmerged`, each merged in process by the record's plain three-way merge beside its feature's plan.md
// as the tree now holds it (the rest already resolved), written and staged - or the paths that stop, with why.
fn records(tree: &Path, unmerged: &[String]) -> Result<Result<Vec<String>, Vec<String>>, String> {
    let scratch = git_dir(tree)?.join("l7r-take-main");
    std::fs::create_dir_all(&scratch).map_err(super::io)?;
    let (mut done, mut stops) = (Vec::new(), Vec::new());
    for path in unmerged {
        let mut files = Vec::new();
        for stage in ["1", "2", "3"] {
            let (rc, text) = git(tree, &["show", &format!(":{stage}:{path}")])?;
            if rc == 0 {
                let file = scratch.join(stage);
                std::fs::write(&file, text).map_err(super::io)?;
                files.push(file);
            }
        }
        if files.len() < 3 {
            stops.push(format!("{path} ({ONE_SIDE})"));
            continue;
        }
        let plan = path
            .strip_suffix(carry::RECORD)
            .filter(|dir| tree.join(format!("{dir}plan.md")).is_file())
            // the whole plan, its rolled-over parts too (477 T329)
            .map(|dir| l7r_shared::speckit::archive::plan_parts::full(&tree.join(dir)));
        if l7r_gate_plan::plan::merge_files(&files[0], &files[1], &files[2], plan.as_deref()).code
            != 0
        {
            stops.push(format!("{path} (a side is not JSON)"));
            continue;
        }
        std::fs::copy(&files[1], tree.join(path)).map_err(super::io)?;
        git(tree, &["add", "--", path])?;
        done.push(format!("{path} (the record's merge)"));
    }
    let _ = std::fs::remove_dir_all(&scratch);
    Ok(if stops.is_empty() {
        Ok(done)
    } else {
        Err(stops)
    })
}

// The stopped merge's conflicts resolved, all of them - each file with its rule - or the files that stop, each with why.
pub(super) fn resolve(tree: &Path, main: &str) -> Result<Result<Vec<String>, Vec<String>>, String> {
    let unmerged = lines(&git(tree, &["diff", "--name-only", "--diff-filter=U"])?.1);
    if unmerged.is_empty() {
        return Ok(Err(vec![
            "no unmerged path: the merge did not start".to_owned()
        ]));
    }
    let (record, rest): (Vec<String>, Vec<String>) = unmerged
        .into_iter()
        .partition(|p| carry::spec_file(p, carry::RECORD));
    let mut kept = match carry::resolve_all(tree, &rest, main, Form::Commit)? {
        Ok(kept) => kept,
        Err(stops) => return Ok(Err(stops)),
    };
    match records(tree, &record)? {
        Ok(more) => kept.extend(more),
        Err(stops) => return Ok(Err(stops)),
    }
    Ok(Ok(kept))
}

// What a merge takes and where, as its verified end's failure names them (464 T71): the merged side (`origin/main`) and the branch
// whose tip it merges onto. The clone's filing merged its HEAD by the same rules until 477 T591 replayed it instead.
#[derive(Clone, Copy)]
pub(super) struct Sides<'a> {
    // The merged commit's name: [`MAIN`].
    pub taken: &'a str,
    // The branch the merge is onto: `staging`, or `develop` for a builder's own base.
    pub onto: &'a str,
}

// THE MERGE'S END, verified, never assumed (the module's doc): what does not hold, none where all does. `kept` what the rules
// resolved, none where main's tip is a copy of a commit the branch holds (489 T84): its files are then not asked for.
fn verified(
    tree: &Path,
    main: &str,
    old: &str,
    kept: Option<&Vec<String>>,
    sides: Sides,
) -> Result<Vec<String>, String> {
    let Sides { taken, onto, .. } = sides;
    let mut every = refusals(tree)?;
    if !git(tree, &["status", "--porcelain", "--untracked-files=no"])?
        .1
        .trim()
        .is_empty()
    {
        every.push("the tree holds staged or changed files after the merge's commit".to_owned());
    }
    if branches::tip(tree, "HEAD^1")?.as_deref() != Some(old) {
        every.push(format!(
            "the merge's first parent is not {onto}'s tip {}",
            short(old)
        ));
    }
    if git(tree, &["merge-base", "--is-ancestor", main, "HEAD"])?.0 != 0 {
        every.push(format!("HEAD does not hold {taken} {}", short(main)));
    }
    let lacks = match kept {
        Some(kept) => carry::missing(tree, main, old, kept, Form::Commit)?.1,
        None => Vec::new(),
    };
    if !lacks.is_empty() {
        every.push(format!("HEAD does not hold {taken}'s {}", lacks.join(", ")));
    }
    Ok(every)
}

// One merge of `main` onto `old` - `staging`'s tip, or for a builder's own base `develop`'s ([`base`]), `into` naming which - in
// `tree`: the merge commit and what was resolved, or the files that stop (the merge aborted, the tree at `old`).
fn merge(tree: &Path, main: &str, old: &str, into: &str) -> Result<Merged, String> {
    let subject = format!(
        "take main: {MAIN} {} merged into {into} {}",
        short(main),
        short(old)
    );
    merge_as(
        tree,
        main,
        old,
        &subject,
        Sides {
            taken: MAIN,
            onto: into,
        },
    )
}

// [`merge`] with its commit's subject and its [`Sides`] given (the clone's filing onto `staging` called it too, until 477 T591
// replayed the clone's commits in place of a merge, `file_staged/replay.rs`). Where main holds copies of `onto`'s own changes it is
// taken by their steps ([`copies`], 489 T84), else by the one merge; either way one commit, its parents `old` and `main`.
fn merge_as(
    tree: &Path,
    main: &str,
    old: &str,
    subject: &str,
    sides: Sides,
) -> Result<Merged, String> {
    let steps = copies::steps(tree, main, old)?;
    let mut kept = Vec::new();
    if steps.is_empty() {
        match one(tree, main, old, subject)? {
            Ok((_, done)) => kept = done,
            Err(stops) => return Ok(Err(stops)),
        }
    } else {
        let mut at = old.to_owned();
        for s in &steps {
            at = if s.copies > 0 {
                kept.push(copies::said(s, sides.onto));
                copies::joined(tree, &at, [&at, &s.to], subject)?
            } else {
                match one(tree, &s.to, &at, subject)? {
                    Ok((to, done)) => {
                        kept.extend(done);
                        to
                    }
                    Err(stops) => {
                        detached(tree, old)?;
                        return Ok(Err(stops));
                    }
                }
            };
        }
        detached(tree, &copies::joined(tree, &at, [old, main], subject)?)?;
    }
    // a copy at main's tip is held by its twin, whose lines `onto` may have changed since: its files are not asked for again
    let tip_is_a_copy = steps.last().is_some_and(|s| s.copies > 0);
    let every = verified(tree, main, old, (!tip_is_a_copy).then_some(&kept), sides)?;
    if !every.is_empty() {
        // back at `old`, never on the merge (477 T114, f350): left there, a later run would take the unverified merge
        git(tree, &["checkout", "-q", "--detach", old])?;
        let Sides { taken, onto, .. } = sides;
        return Err(format!(
            "NOT VERIFIED - {taken} {} into {onto} {}, {onto} not moved: {}",
            short(main),
            short(old),
            every.join("; ")
        ));
    }
    let to = branches::tip(tree, "HEAD")?.unwrap_or_default();
    Ok(Ok((to, kept)))
}

// `tree` detached at `at`.
fn detached(tree: &Path, at: &str) -> Result<(), String> {
    let (rc, out) = git(tree, &["checkout", "-q", "--detach", at])?;
    if rc != 0 {
        return Err(format!(
            "git checkout --detach {} failed in {}: {}",
            short(at),
            tree.display(),
            out.trim()
        ));
    }
    Ok(())
}

// Git's one merge of `theirs` onto `old`, its stops resolved by the carry's rules: the merge commit, the tree left on it, and what
// was resolved - or the files that stop, the merge aborted and the tree at `old`.
fn one(tree: &Path, theirs: &str, old: &str, subject: &str) -> Result<Merged, String> {
    detached(tree, old)?;
    // never a fast-forward: what staging takes is a commit whose first parent is the tip it replaces (D16's table)
    let (rc, _) = git(
        tree,
        &[
            "-c",
            "core.editor=true",
            "-c",
            carry::ledger::NO_UNION,
            "merge",
            "--no-ff",
            "--no-edit",
            "-m",
            subject,
            theirs,
        ],
    )?;
    let mut kept = Vec::new();
    if rc != 0 {
        let stops = match resolve(tree, theirs)? {
            Ok(done) => {
                kept = done;
                let (rc, out) = git(
                    tree,
                    &["-c", "core.editor=true", "commit", "-q", "--no-edit"],
                )?;
                (rc != 0).then(|| {
                    vec![format!(
                        "the merge's commit failed: {}",
                        lines(&out).join(" | ")
                    )]
                })
            }
            Err(stops) => Some(stops),
        };
        if let Some(stops) = stops {
            // back to staging's tip whatever the merge left: an abort where one stands, then the tree's own files
            git(tree, &["merge", "--abort"])?;
            git(tree, &["reset", "-q", "--hard", old])?;
            return Ok(Err(stops));
        }
    }
    let to = branches::tip(tree, "HEAD")?.unwrap_or_default();
    Ok(Ok((to, kept)))
}

// The conflict filed: ONE entry a tip of main, and the log's line with it (the module's doc).
fn filed(
    common: &Path,
    now: &str,
    main: &str,
    old: &str,
    files: &[String],
) -> Result<String, String> {
    let batch = format!("main-{main}");
    let known = write::repairs(common)
        .iter()
        .any(|l| l["batch"] == batch.as_str());
    let repair = write::file(
        common,
        now,
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: l7r_shared::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch,
            why: "main".to_owned(),
            units: files.to_vec(),
            attempt: format!(
                "git merge of {MAIN} {} into staging {}, aborted",
                short(main),
                short(old)
            ),
        },
    )?;
    if !known {
        write::append(
            common,
            now,
            "take-main",
            &json!({"main": main, "conflict": files, "repair": repair}),
        )?;
    }
    Ok(repair)
}

// [`take_main`], with `between` run after each merge and before its swap (a test's second writer).
fn take(tree: &Path, now: &str, between: &dyn Fn()) -> Result<Took, String> {
    let common = common_dir(tree)?;
    let stops = refusals(tree)?;
    let dirty = git(tree, &["status", "--porcelain", "--untracked-files=no"])?.1;
    if !stops.is_empty() || !dirty.trim().is_empty() {
        return Err(format!(
            "{} is not clean - main is taken only in a clean tool-owned tree: {}",
            tree.display(),
            [stops, lines(&dirty)].concat().join("; ")
        ));
    }
    let main = branches::tip(tree, MAIN)?.ok_or_else(|| format!("{MAIN} names no commit"))?;
    let mut old = branches::tip(tree, STAGING)?
        .ok_or_else(|| format!("{STAGING} does not exist - run `make tiers-init`"))?;
    for _ in 0..TAKE_TRIES {
        if git(tree, &["merge-base", "--is-ancestor", &main, &old])?.0 == 0 {
            return Ok(Took::Held);
        }
        let (to, resolved) = match merge(tree, &main, &old, "staging")? {
            Ok(merged) => merged,
            Err(files) => {
                let repair = filed(&common, now, &main, &old, &files)?;
                return Ok(Took::Conflict {
                    main,
                    files,
                    repair,
                });
            }
        };
        between();
        match branches::advance(tree, STAGING, &to, &old)? {
            Swap::Moved => {
                write::append(&common, now, "take-main", &json!({"main": main, "to": to}))?;
                return Ok(Took::Merged { main, to, resolved });
            }
            Swap::Lost(now_at) => old = now_at,
        }
    }
    git(tree, &["checkout", "-q", "--detach", &old])?;
    Err(format!(
        "the swap of {STAGING} was lost {TAKE_TRIES} times running - main not taken, staging stands at {}",
        short(&old)
    ))
}

// `origin/main` taken into `staging` in the clean tool-owned tree `tree`, at `now` (the module's doc).
//
// # Errors
//
// A tree that is not clean, `staging` or `origin/main` missing, a merge whose end did not verify, the swap lost [`TAKE_TRIES`] times,
// or the log or the repairs' file unwritable - each a line saying which, `staging` unmoved.
pub fn take_main(tree: &Path, now: &str) -> Result<Took, String> {
    take(tree, now, &|| {})
}

// `l7r-gate land --take-main`, in `tree`: exit 0 taken or already held, 3 a conflict filed as a repair, 2 refused.
pub(super) fn cli(tree: &Path, now: &str) -> Reply {
    let (stdout, stderr, code) = match take_main(tree, now) {
        Ok(Took::Held) => (
            format!("take-main: staging already holds {MAIN} - nothing to take\n"),
            String::new(),
            0,
        ),
        Ok(Took::Merged { main, to, resolved }) => {
            let both = if resolved.is_empty() {
                String::new()
            } else {
                format!("; resolved {}", resolved.join(", "))
            };
            (
                format!(
                    "take-main: {MAIN} {} merged into staging as {} - verified{both}\n",
                    short(&main),
                    short(&to)
                ),
                String::new(),
                0,
            )
        }
        Ok(Took::Conflict {
            main,
            files,
            repair,
        }) => (
            String::new(),
            format!(
                "take-main: {MAIN} {} NOT taken - the merge stops in {} - aborted, staging not moved, repair {repair} filed (integrate, why main)\n",
                short(&main),
                files.join(", ")
            ),
            3,
        ),
        Err(why) => (String::new(), format!("take-main: refused - {why}\n"), 2),
    };
    Reply {
        stdout,
        stderr,
        code,
    }
}

pub mod base;
pub mod copies;

#[cfg(test)]
mod tests;
