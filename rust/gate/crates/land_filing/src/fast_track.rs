// A spec-only filing goes onto `develop` at once. Where `start-base` is `develop`, a handout's tree starts at `develop` and a task
// whose line `develop` lacks is passed over. Without this, such a task would wait until the correctness tier promotes `staging`, and a
// red `staging` makes that wait unbounded.
//
// [`filed`] runs once `make file-staged` has moved `staging` from `tip` to `to`. Where every path that move changed is spec-only
// ([`spec_only`]: the record of the work, no engine code and no Rust), it lays the move's change onto `develop`'s tip as a commit of
// its own. That is a three-way merge with `tip` as base, so a line a hand-in wrote on `staging` stays off `develop`; a conflicted
// `specs/*/tasks.md` or `plan.md` is settled by `spec_files.rs`'s rules. `staging` takes the commit by a merge first, so that
// `staging` always holds `develop`, and then `develop` is moved onto it by the swap.
//
// `develop` stays as it stood, and one line says that the filing waits for the promotion, where:
// - the filing changes any path that is not spec-only;
// - it closes or reopens a feature, which moves the feature's directory (`file_staged/settled.rs`);
// - `staging`'s tip before the filing does not hold `develop`, or `staging` cannot take the laid commit;
// - its change does not lay onto `develop`, unless it only adds: tasks, their plan sections, queue lines or words at the end of
//   request.md are then put into `develop`'s own copies (`additions.rs`);
// - it would put a second task line there for one id, or take off a task line `staging` still holds;
// - it ticks a task whose record or plan section waits on `staging` (`record.rs`);
// - the landing's first pass would refuse `develop` for it (`file_staged::refused_on_develop`);
// - the swap was lost to another writer.
//
// A task line that a hand-in wrote is no part of a filing: it reaches `develop` with its code, at the promotion.
// `make file-staged` commits, beside a change, the `refs.json` of each ident the change touched. Such a file ([`regenerated`]) does not
// hold the filing back, or no line naming an ident could be filed at once. It is not laid either: it is made from the whole tree, so
// `staging`'s copy would be wrong on `develop`. `develop` takes a copy written from its own tree with the filing laid (`refs.rs`), or a
// file the filing adds or removes would leave the list of an ident that names it stale there, and a landing of `develop` would be
// refused. Where two copies meet in a merge, the list is written again from the merged tree.
//
// [`promote`] is the move of the correctness tier, `develop`'s other writer, to a snapshot it ran green. Where filings moved
// `develop` meanwhile, by spec-only commits alone, the snapshot and `develop`'s tip are merged, `staging` takes the merge and `develop`
// moves onto it. A move by anything else is the caller's to report ([`Unmoved::Moved`]), and so is a merge that stops, with what
// conflicts ([`Unmoved::Conflict`]). The merge is made wherever the green commit lacks `develop`'s tip, not only where `develop` moved
// during the run: the first prefix of a bisection can lack a filing taken before the snapshot.
//
// Where the two copies of a task's block differ, no rule chooses between them (`carry/once.rs`). A filing that meets such a block waits
// for the promotion, unless it lays as an addition; a promotion that meets one is an [`Unmoved::Conflict`].

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::{lookup, spec_dir};

use super::branches::{self, short, Swap, DEVELOP, STAGING};
use super::take_main::TAKE_TRIES;
use super::unfinished::{git, lines};
use refs::regenerated;

// Whether `path` is spec-only: under `specs/` or `docs/process/audits/`, or another of the coordinator's own files
// ([`l7r_paths::coordinator::kept_path`]: the review ledger).
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once
#[must_use]
pub fn spec_only(path: &str) -> bool {
    path.starts_with("specs/")
        || path.starts_with("docs/process/audits/")
        || l7r_paths::coordinator::kept_path(path)
}

fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(tree, args)?;
    if rc != 0 {
        return Err(format!("git {} failed: {}", args.join(" "), out.trim()));
    }
    Ok(out.trim().to_owned())
}

fn holds(tree: &Path, a: &str, b: &str) -> Result<bool, String> {
    Ok(git(tree, &["merge-base", "--is-ancestor", a, b])?.0 == 0)
}

// The first path `from`..`to` changes that is neither spec-only nor an ident's `refs.json`, which a filing's lay writes on `develop`;
// `Ok(None)` where every one is.
fn not_spec(tree: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    let names = must(tree, &["diff", "--no-renames", "--name-only", from, to])?;
    Ok(lines(&names)
        .into_iter()
        .find(|p| !spec_only(p) && !regenerated(p)))
}

fn commit(tree: &Path, of: &str, parents: &[&str], msg: &str) -> Result<String, String> {
    let mut args = vec!["commit-tree", of];
    for p in parents {
        args.extend(["-p", p]);
    }
    args.extend(["-m", msg]);
    must(tree, &args)
}

// `c` put under `staging`: `staging`'s tip is merged with it and the swap made, a lost swap done again on the tip that then stands.
// Returns the tip `staging` holds afterward, or why not (a conflict, or the swap lost past [`TAKE_TRIES`]).
//
// `made_of`, where not empty, is the commits `c`'s change was made of: a filing's `to`, or a promotion's green commit and filings.
// While the tip holds them all, `staging` already has everything `c` brings, so the merge keeps the tip's own tree. A text merge there
// goes wrong: it lays a filing's block a second time beside `staging`'s own, and a promotion's two commits are two merge bases, whose
// own merge git hands the rules as the base with its conflict markers in it.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.own_change_alone
fn under_staging(tree: &Path, c: &str, made_of: &[&str]) -> Result<Result<String, String>, String> {
    for _ in 0..=TAKE_TRIES {
        let tip = branches::tip(tree, STAGING)?.unwrap_or_default();
        if holds(tree, c, &tip)? {
            return Ok(Ok(tip));
        }
        let mut held = !made_of.is_empty();
        for m in made_of {
            held = held && holds(tree, m, &tip)?;
        }
        let kept = if held {
            Ok(must(tree, &["rev-parse", &format!("{tip}^{{tree}}")])?)
        } else {
            // a tasks.md or plan.md that both sides changed is merged by the carry's rules
            refs::merged(tree, &tip, c)?
        };
        let of = match kept {
            Ok(of) => of,
            Err(why) => {
                return Ok(Err(format!(
                    "{STAGING} {} does not merge with {} cleanly: {why}",
                    short(&tip),
                    short(c)
                )))
            }
        };
        let msg = format!(
            "file-staged: develop's {} taken into staging {} (468 T192)",
            short(c),
            short(&tip)
        );
        let m = commit(tree, &of, &[&tip, c], &msg)?;
        if branches::advance(tree, STAGING, &m, &tip)? == Swap::Moved {
            return Ok(Ok(m));
        }
    }
    Ok(Err(format!(
        "the swap of {STAGING} was lost {} times running",
        TAKE_TRIES + 1
    )))
}

// What a filing's fast track came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Track {
    // Nothing to say: not at `start-base` `develop`, no `develop`, or nothing for it to take.
    Silent,
    // Not taken: the filing waits for the correctness tier's promotion, and why.
    Waits(String),
    // `develop` moved `from` -> `to`, and `staging` stands at `staging`.
    Moved {
        from: String,
        to: String,
        staging: String,
    },
}

impl Track {
    // The filing's line, empty where silent.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Silent => String::new(),
            Self::Waits(why) => format!("file-staged: not put onto develop at once: {why} - its tasks wait for the correctness tier to promote {STAGING} (468 T186)\n"),
            Self::Moved { from, to, .. } => format!("file-staged: spec-only, so put onto develop at once, {} -> {} (468 T192): its tasks are offered now\n", short(from), short(to)),
        }
    }
}

// The first feature of the paths `changed` that `from` holds in one folder and `to` in another.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break
fn moves_feature(tree: &Path, from: &str, to: &str, changed: &[String]) -> Option<String> {
    let names: BTreeSet<&str> = changed
        .iter()
        .filter_map(|p| spec_dir::feature_of(p).map(|(name, _)| name))
        .collect();
    let at = |rev: &str, name: &str| lookup::feature(lookup::At::Rev(tree, rev), name).ok();
    let found = names.into_iter().find(|name| {
        at(from, name).is_some_and(|was| at(to, name).is_some_and(|now| was.path != now.path))
    });
    found.map(str::to_owned)
}

// The fast track of a filing that moved `staging` from `tip` to `to` (the file's opening comment), in `tree`, a tree of the clone.
//
// # Errors
// A git call that fails.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.own_change_alone
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break
pub fn filed(tree: &Path, tip: &str, to: &str) -> Result<Track, String> {
    let common = super::common_dir(tree)?;
    if !matches!(
        l7r_lane::tiers::start_base(&common),
        Ok(l7r_lane::tiers::Start::Develop)
    ) {
        return Ok(Track::Silent);
    }
    let Some(d) = branches::tip(tree, DEVELOP)? else {
        return Ok(Track::Silent);
    };
    if !holds(tree, &d, tip)? {
        return Ok(Track::Waits(format!(
            "{STAGING} {} does not hold develop {}",
            short(tip),
            short(&d)
        )));
    }
    let names = must(tree, &["diff", "--no-renames", "--name-only", tip, to])?;
    let (lists, rest): (Vec<String>, Vec<String>) =
        lines(&names).into_iter().partition(|p| regenerated(p));
    // a close or a reopening moves files, where a filing put onto `develop` at once only adds or edits them (498 FR-014)
    if let Some(name) = moves_feature(tree, tip, to, &rest) {
        return Ok(Track::Waits(format!(
            "it moves feature {name} between the open and the closed ones"
        )));
    }
    if let Some(p) = rest.iter().find(|p| !spec_only(p)) {
        return Ok(Track::Waits(format!("it carries {p}, not spec-only")));
    }
    // the filing without the refs its door regenerated: a commit no branch holds, made only to be one side of the merge
    let laid = if lists.is_empty() {
        to.to_owned()
    } else {
        let of = spec_files::as_at(tree, to, tip, &lists)?;
        commit(
            tree,
            &of,
            &[tip],
            "file-staged: the filing without the refs its door regenerated (490 T72)",
        )?
    };
    let of = match spec_files::merged(tree, Some(tip), &d, &laid)? {
        Ok(of) => of,
        // a filing that only adds is put into develop's own copies
        Err(why) => match additions::laid(tree, tip, &d, &laid) {
            Ok(of) => of,
            Err(more) => {
                return Ok(Track::Waits(format!(
                    "its change does not lay onto develop {} cleanly: {why}; not laid as an addition: {more}",
                    short(&d)
                )))
            }
        },
    };
    if of == must(tree, &["rev-parse", &format!("{d}^{{tree}}")])? {
        return Ok(Track::Silent);
    }
    let of = refs::fresh(tree, &d, &of)?;
    let msg = format!(
        "file-staged: staging's {} laid onto develop {}, spec-only (468 T192)",
        short(to),
        short(&d)
    );
    let f = commit(tree, &of, &[&d], &msg)?;
    let taken = super::taken_ids::introduced(tree, &d, &f)?;
    if !taken.is_empty() {
        return Ok(Track::Waits(format!(
            "it would put a task id on a second task line on develop: {}",
            taken.join("; ")
        )));
    }
    // git's merge can read a duplicate line taken out of `staging` as the removal of develop's one copy of it
    let lost = super::taken_ids::lost(tree, &d, to, &f)?;
    if !lost.is_empty() {
        return Ok(Track::Waits(format!(
            "it would take off develop the task line of {}, which staging still holds",
            lost.join(", ")
        )));
    }
    // a tick whose task's record or plan section waits on `staging` waits with it
    let awaited = record::awaited(tree, &d, to, &f)?;
    if !awaited.is_empty() {
        return Ok(Track::Waits(format!(
            "it would tick on develop {}",
            awaited.join("; ")
        )));
    }
    // what the landing's first pass would refuse of `develop` for this move, asked of the commit laid there, which `staging`'s
    // own judgment of the filing (`file_staged/held.rs`) does not read: a review or a verdict it leaned on may stand on `staging` alone
    let refused = super::file_staged::refused_on_develop(tree, &d, &f)?;
    if !refused.is_empty() {
        return Ok(Track::Waits(format!(
            "the landing's first pass would refuse develop for it: {refused}"
        )));
    }
    let staging = match under_staging(tree, &f, &[to])? {
        Ok(s) => s,
        Err(why) => return Ok(Track::Waits(why)),
    };
    Ok(match branches::advance(tree, DEVELOP, &f, &d)? {
        Swap::Moved => Track::Moved {
            from: d,
            to: f,
            staging,
        },
        Swap::Lost(stands) => Track::Waits(format!(
            "develop was moved meanwhile (to {})",
            short(&stands)
        )),
    })
}

// Puts onto `develop` a commit `c` of spec-only paths that was made on its tip `d`: the tick of a task that took the direct route, its
// box put on `develop` by a filing and not yet on main. `staging` takes it by a merge first, as in [`filed`], then `develop` moves
// onto it by the swap.
//
// # Errors
// A path not spec-only, a merge into `staging` that does not go, a swap lost, or a git call that fails.
pub fn carried(tree: &Path, d: &str, c: &str) -> Result<(), String> {
    if let Some(p) = not_spec(tree, d, c)? {
        return Err(format!("{} carries {p}, not spec-only", short(c)));
    }
    under_staging(tree, c, &[])??;
    match branches::advance(tree, DEVELOP, c, d)? {
        Swap::Moved => Ok(()),
        Swap::Lost(stands) => Err(format!(
            "develop was moved meanwhile (to {})",
            short(&stands)
        )),
    }
}

// Whether `develop`'s move `from` -> `to` changed documents alone, as a filing's does ([`spec_only`]).
//
// # Errors
// A git call that fails.
pub fn documents_alone(tree: &Path, from: &str, to: &str) -> Result<bool, String> {
    Ok(not_spec(tree, from, to)?.is_none())
}

// `c`, the change `fix` of `staging` picked onto `develop`'s tip `d`, put onto `develop` (`make develop-fix`): `staging` takes `c`
// first, keeping its own files while it holds both `d` and `fix`, then `develop` is moved from `d` to `c`. Returns the swap, and the
// tip `staging` holds.
//
// # Errors
// A git call that fails, or `staging` that does not take `c`.
pub fn put(tree: &Path, d: &str, fix: &str, c: &str) -> Result<(Swap, String), String> {
    let staging = under_staging(tree, c, &[d, fix])??;
    Ok((branches::advance(tree, DEVELOP, c, d)?, staging))
}

// Why [`promote`] left `develop` where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unmoved {
    // `develop` stands at this tip, moved there by another writer or lacking in the green commit's history.
    Moved(String),
    // `develop` at `stands` took spec-only filings alone, and the green commit does not merge with them, or the merge with
    // `staging`: `why` names what conflicts.
    Conflict { stands: String, why: String },
}

// The correctness tier's move of `develop` to `green`, a snapshot or prefix it ran green, which holds `base`. `develop` stands at
// `now`, which is `base` where nothing else moved it. Returns `develop`'s new tip - `green`, or `green` merged with the spec-only
// filings `develop` took meanwhile, `staging` holding that merge - or why it was not moved ([`Unmoved`]).
//
// # Errors
// A git call that fails.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings
pub fn promote(
    tree: &Path,
    green: &str,
    base: &str,
    now: &str,
) -> Result<Result<String, Unmoved>, String> {
    let mut now = now.to_owned();
    for _ in 0..=TAKE_TRIES {
        // `now == base` alone is not enough: a filing put onto develop before the snapshot was taken leaves `base` at that filing and a
        // bisection's first prefix without it
        let to = if now == base && holds(tree, &now, green)? {
            green.to_owned()
        } else {
            if !holds(tree, base, &now)? || not_spec(tree, base, &now)?.is_some() {
                return Ok(Err(Unmoved::Moved(now)));
            }
            // PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike
            let of = match refs::merged(tree, green, &now)? {
                Ok(of) => of,
                Err(why) => return Ok(Err(Unmoved::Conflict { stands: now, why })),
            };
            // What the merge adds to `green` is read from the trees. The merge bases would not do: where develop had already merged the
            // prefix before this one with the filing, there are two, and from one of them the prefix's own code reads as develop's.
            if not_spec(tree, green, &of)?.is_some() {
                return Ok(Err(Unmoved::Moved(now)));
            }
            let msg = format!("develop: {} taken with the spec-only filings {} put onto develop beside it (468 T192)", short(green), short(&now));
            let m = commit(tree, &of, &[green, &now], &msg)?;
            if let Err(why) = under_staging(tree, &m, &[green, &now])? {
                return Ok(Err(Unmoved::Conflict { stands: now, why }));
            }
            m
        };
        match branches::advance(tree, DEVELOP, &to, &now)? {
            Swap::Moved => return Ok(Ok(to)),
            Swap::Lost(stands) => now = stands,
        }
    }
    Ok(Err(Unmoved::Moved(now)))
}

mod additions;
mod record;
mod refs;
mod spec_files;

#[cfg(test)]
mod tests;
