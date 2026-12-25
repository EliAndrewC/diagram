// Takes main into `staging` (`l7r-gate land --take-main`, run in a tool-owned tree). Two things reach main without passing `staging`:
// the coordinator's filings and the landing's own commits (the ticks, a fix-up, a tooling landing). A builder fills a plan stub that
// the coordinator filed, so both must be under `staging` before its hand-in.
//
// In a clean tree, where `origin/main` holds commits `staging` lacks, the tree is detached at `staging`'s tip, `origin/main` is merged
// there and committed, and `staging` is moved to the merge by the swap ([`branches::advance`]). A lost swap is done again on the tip
// that stands, at most [`TAKE_TRIES`] times. The tree is left detached at the tip `staging` holds, and one `take-main` line goes on the
// lane's log (`main`, `to`). `origin/main` is read as last fetched: the loops that call this, the lane's and the correctness tier's, do
// the fetch.
//
// How the carry's rules, written for a pick, hold under a merge:
//
// - [`carry::resolve_all`] resolves from the index's three stages, which a merge has as a pick does. The sha it is given is the merged
//   commit, `origin/main`'s tip.
// - Git's own `union` driver is made to fail (`carry::ledger::NO_UNION`), as in a pick, because it writes a row that both sides hold
//   twice. The review ledger's month files (`docs/records/review-ledger/`) are merged by their rows.
// - The review record (`specs/open/features/*/plan-review.json`, and the one beside the standalone tasks) has its own form here
//   ([`records`]). The registered driver runs where the clone's config defines it, and a record still unmerged is
//   merged in process, three ways, beside the merged plan.md. The carry's form reads the commit's parent to tell the carried commit's
//   own entries from the rest, and the parent of a merged tip says nothing of the entries main gained before it.
// - [`carry::missing`] names a file of main's tip that the merge dropped, but it reads that tip's own files only. So the end of a merge
//   asks more ([`verified`]): nothing in progress, unmerged or staged, the merge's first parent the tip `staging` held, and
//   `origin/main` an ancestor of the merge.
//
// Main's copies of `staging`'s own changes are taken by steps, `staging`'s side of them kept ([`copies`]).
//
// A merge the rules cannot finish is aborted, the tree back at `staging`'s tip and `staging` unmoved, and filed as one `integrate`
// repair whose `why` is `main`. Its `batch` is `main-<origin/main's sha>` and its `ejected` is empty, so the writer's rule of filing
// once (`l7r_lane::lane_log::write::file`) keeps one entry for a tip of main however many takings meet the conflict. Its `units` are
// the files, each with why it stops, and its `attempt` is one line saying what was merged into what. The `take-main` line that names
// the repair (`main`, `conflict`, `repair`) is written once, with the entry.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane::lane_log::write;
use serde_json::json;

use super::branches::{self, short, Swap, MAIN, STAGING};
use super::carry::{self, Form, ONE_SIDE};
use super::unfinished::{git, git_dir, lines, refusals};
use crate::common_dir;

// How many times the taking merges and tries its swap before it gives up. A GUESS knob (`docs/process/audits/take-main-tries.md`): a
// swap is lost only to a hand-in or a tier's move made during one merge, which takes seconds, so three lost in a row mean a writer in a
// loop, which a fourth try would not outlast.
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

// The review records among `unmerged`, each merged in process, three ways, beside its feature's plan.md as the tree now holds it, the
// other conflicts being resolved already; then written and staged. Or the paths that stop, with why.
fn records(tree: &Path, unmerged: &[String]) -> Result<Result<Vec<String>, Vec<String>>, String> {
    let scratch = git_dir(tree)?.join("l7r-take-main");
    std::fs::create_dir_all(&scratch).map_err(super::io)?;
    let (mut done, mut stops) = (Vec::new(), Vec::new());
    for path in unmerged {
        let mut stages = Vec::new();
        for stage in ["1", "2", "3"] {
            let (rc, text) = git(tree, &["show", &format!(":{stage}:{path}")])?;
            stages.push((rc == 0).then_some(text));
        }
        let Some(sides) = carry::whole(path, &stages) else {
            stops.push(format!("{path} ({ONE_SIDE})"));
            continue;
        };
        let files = ["1", "2", "3"].map(|stage| scratch.join(stage));
        for (file, text) in files.iter().zip(sides) {
            std::fs::write(file, text).map_err(super::io)?;
        }
        let plan = path
            .strip_suffix(carry::RECORD)
            // the standalone tasks' home has no plan.md: their files are the plan
            .filter(|dir| l7r_records::features::spec_dir::has_plan(&tree.join(dir)))
            // the whole plan, the parts rolled over to other files included
            .map(|dir| l7r_records::features::archive::plan_parts::full(&tree.join(dir)));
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

// Resolves every conflict of the stopped merge and gives each file with its rule; or the files that stop, each with why.
pub fn resolve(tree: &Path, main: &str) -> Result<Result<Vec<String>, Vec<String>>, String> {
    let unmerged = lines(&git(tree, &["diff", "--name-only", "--diff-filter=U"])?.1);
    if unmerged.is_empty() {
        return Ok(Err(vec![
            "no unmerged path: the merge did not start".to_owned()
        ]));
    }
    let (record, rest): (Vec<String>, Vec<String>) =
        unmerged.into_iter().partition(|p| carry::record_file(p));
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

// What a merge takes and where, as the failure of its verified end names them.
#[derive(Clone, Copy)]
pub struct Sides<'a> {
    // The merged commit's name: [`MAIN`].
    pub taken: &'a str,
    // The branch the merge is onto: `staging`, or `develop` where no branch is moved ([`base`]).
    pub onto: &'a str,
}

// What does not hold at the merge's end; none where all does. `kept` is what the rules resolved. It is none where main's tip is a copy
// of a commit the branch holds: that commit's files are then not asked for.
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

// Merges `main` onto `old` in `tree`: the merge commit and what was resolved, or the files that stop, the merge then aborted and the
// tree at `old`. `old` is `staging`'s tip, or the commit [`base`] is given; `into` is the branch the messages name.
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

// [`merge`] with its commit's subject and its [`Sides`] given. Where main holds copies of `onto`'s own changes it is taken by their
// steps ([`copies`]), else by one merge. Either way the end is one commit whose parents are `old` and `main`.
pub fn merge_as(
    tree: &Path,
    main: &str,
    old: &str,
    subject: &str,
    sides: Sides,
) -> Result<Merged, String> {
    // PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.every_taking_asks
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
                // PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.branch_side_kept
                copies::joined(tree, &at, [&at, &s.to], subject)?
            } else {
                // PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.own_commits_merged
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
        // PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.one_commit_at_end
        detached(tree, &copies::joined(tree, &at, [old, main], subject)?)?;
    }
    // a copy at main's tip is held by its twin, whose lines `onto` may have changed since, so its files are not asked for again
    let tip_is_a_copy = steps.last().is_some_and(|s| s.copies > 0);
    let every = verified(tree, main, old, (!tip_is_a_copy).then_some(&kept), sides)?;
    if !every.is_empty() {
        // back at `old`, never on the merge: left there, a later run would take the unverified merge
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

// Git's one merge of `theirs` onto `old`, its stops resolved by the carry's rules: the merge commit, the tree left on it, and what was
// resolved; or the files that stop, the merge aborted and the tree at `old`.
fn one(tree: &Path, theirs: &str, old: &str, subject: &str) -> Result<Merged, String> {
    detached(tree, old)?;
    // never a fast-forward: what staging takes is a commit whose first parent is the tip it replaces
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

// Files the conflict, one entry for a tip of main, and writes the log's line with it.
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
            kind: l7r_lane::repair_type::INTEGRATE.to_owned(),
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

// Takes `origin/main` into `staging` in the clean tool-owned tree `tree`, at `now`.
//
// # Errors
//
// A tree that is not clean, `staging` or `origin/main` missing, a merge whose end did not verify, the swap lost [`TAKE_TRIES`] times,
// or the log or the repairs' file unwritable: each a line saying which. `staging` is unmoved, except where the log could not be written
// after the swap.
pub fn take_main(tree: &Path, now: &str) -> Result<Took, String> {
    take(tree, now, &|| {})
}

// `l7r-gate land --take-main`, in `tree`: exit 0 taken or already held, 3 a conflict filed as a repair, 2 refused.
#[must_use]
pub fn cli(tree: &Path, now: &str) -> Reply {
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
