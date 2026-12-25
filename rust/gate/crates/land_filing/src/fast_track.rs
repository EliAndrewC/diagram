// A filing of files under `specs/` alone goes onto `develop` at once, new or edited: the promotion would run no check of it that its own
// filing has not. Where `start-base` is `develop`, a handout's tree starts at `develop` and a task `develop` lacks is passed over. Without
// this, such a task would wait until the correctness tier promotes `staging`, and a red `staging` makes that wait unbounded.
//
// [`filed`] runs once `make file-staged` has moved `staging` from `tip` to `to`. Where that move holds files under `specs/` alone
// (`specs_alone.rs`), what it does to them is merged onto `develop`'s tip, a commit of its own: a new file as it stands, an edit where it
// merges cleanly. A feature it moves between the open and the closed folder goes whole (`moves.rs`).
// `staging` takes the commit by a merge first, so that `staging` always holds `develop`, and then `develop` is moved onto it by the swap.
//
// Each feature's move, and the rest of the filing, is a part of its own: one that waits holds no other back, and is said. A part waits
// for the promotion where:
// - it carries a file outside `specs/`, takes one away, or finishes a task, or is a move with a ground of its own (`moves.rs`);
// - `develop` cannot take what it adds or edits as the file of the same task or feature, or not cleanly (`specs_alone.rs`);
// - it would put a second task line there for one id;
// - the landing's first pass would refuse `develop` for it (`file_staged::refused_on_develop`).
//
// The whole filing waits, and `develop` stays as it stood, where:
// - `staging` does not hold `develop`, which a move of it by hand leaves so, or cannot take the laid commit;
// - the swap was lost past [`TAKE_TRIES`]. Lost to another filing made at the same moment, it is asked again on the tip that stands.
//
// `make file-staged` commits, beside a change, the `refs.json` of each ident the change touched. Such a file ([`regenerated`]) does not
// hold the filing back, or no task naming an ident could be filed at once. It is not laid either: it is made from the whole tree, so
// `staging`'s copy would be wrong on `develop`. `develop` takes a copy written from its own tree with the filing laid (`refs.rs`), or a
// file the filing adds would be missing from the list of an ident that names it there, and a landing of `develop` would be refused. Where
// two copies meet in a merge, the list is written again from the merged tree.
//
// [`promote`] is the move of the correctness tier, `develop`'s other writer, to a snapshot it ran green. Where filings moved
// `develop` meanwhile, by spec-only commits alone ([`spec_only`]: the record of the work, no engine code and no Rust), the snapshot and
// `develop`'s tip are merged, `staging` takes the merge and `develop` moves onto it. A move by anything else is the caller's to report
// ([`Unmoved::Moved`]), and so is a merge that stops, with what conflicts ([`Unmoved::Conflict`]). The merge is made wherever the green
// commit lacks `develop`'s tip, not only where `develop` moved during the run: the first prefix of a bisection can lack a filing taken
// before the snapshot.
//
// Where the two copies of a task's block differ, no rule chooses between them (`carry/once.rs`), and a promotion that meets one is an
// [`Unmoved::Conflict`].

use std::path::Path;

use super::branches::{self, short, Swap, DEVELOP, STAGING};
use super::take_main::TAKE_TRIES;
use super::unfinished::{git, lines};
use l7r_records::features::lookup::Feature;
use refs::regenerated;

// Whether `path` is spec-only: under `specs/` or `docs/process/audits/`, or another of the coordinator's own files
// ([`l7r_paths::coordinator::kept_path`]: the review ledger).
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings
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
    // `develop` moved `from` -> `to`, and `staging` stands at `staging`. `held` is why each part not laid waits for the promotion.
    Moved {
        from: String,
        to: String,
        staging: String,
        held: Vec<String>,
    },
}

impl Track {
    // The filing's line, empty where silent.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Silent => String::new(),
            Self::Waits(why) => format!("file-staged: not put onto develop at once: {why} - its tasks wait for the correctness tier to promote {STAGING} (468 T186)\n"),
            Self::Moved { from, to, held, .. } => {
                let mut said = format!("file-staged: files under specs/ alone, so put onto develop at once, {} -> {}: its tasks are offered now\n", short(from), short(to));
                for why in held {
                    said.push_str(&format!("file-staged: not put onto develop with them: {why} - it waits for the correctness tier to promote {STAGING} (468 T186)\n"));
                }
                said
            }
        }
    }
}

// The fast track of a filing that moved `staging` from `tip` to `to` (the file's opening comment), in `tree`, a tree of the clone.
//
// # Errors
// A git call that fails.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.move_laid_whole
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.own_change_alone
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break
pub fn filed(tree: &Path, tip: &str, to: &str) -> Result<Track, String> {
    track(tree, What::Filing, tip, to)
}

// The features that a hand-in, which moved `staging` from `tip` to `to`, closed or opened, put onto `develop` at once as a filing's are
// (`moves.rs`): one that holds no code can close a feature, and one that holds code leaves the move waiting. Nothing else of a hand-in
// goes with them but the standalone tasks they leave.
//
// # Errors
// A git call that fails.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.move_laid_whole
pub fn handed_in(tree: &Path, tip: &str, to: &str) -> Result<Track, String> {
    track(tree, What::HandIn, tip, to)
}

// What moved `staging`: all of a filing is asked, of a hand-in the features it moves alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum What {
    Filing,
    HandIn,
}

fn track(tree: &Path, what: What, tip: &str, to: &str) -> Result<Track, String> {
    let common = super::common_dir(tree)?;
    if !matches!(
        l7r_lane::tiers::start_base(&common),
        Ok(l7r_lane::tiers::Start::Develop)
    ) {
        return Ok(Track::Silent);
    }
    for _ in 0..=TAKE_TRIES {
        let Some(d) = branches::tip(tree, DEVELOP)? else {
            return Ok(Track::Silent);
        };
        if let Some(track) = tried(tree, what, [tip, &d, to])? {
            return Ok(track);
        }
    }
    Ok(Track::Waits(format!(
        "the swap of {DEVELOP} was lost {} times running",
        TAKE_TRIES + 1
    )))
}

// [`track`] tried on `develop`'s tip `d`: none where another writer moved `develop` as its swap was made.
fn tried(tree: &Path, what: What, [tip, d, to]: [&str; 3]) -> Result<Option<Track>, String> {
    let waits = |why: String| Ok(Some(Track::Waits(why)));
    // read after `develop`: another filing moves `staging` first, so what stands now holds the `develop` it moved
    let now = branches::tip(tree, STAGING)?.unwrap_or_default();
    if !holds(tree, d, &now)? {
        return waits(format!(
            "{STAGING} {} does not hold develop {}",
            short(&now),
            short(d)
        ));
    }
    let homes = [moves::held(tree, tip)?, moves::held(tree, d)?];
    let moving = moves::of(&homes[0], &moves::held(tree, to)?);
    let (mut ready, mut held) = (Vec::new(), Vec::new());
    for m in &moving {
        match moves::ready(tree, [d, to], &homes[1], m)? {
            Ok(m) => ready.push(m),
            Err(why) => held.push(why),
        }
    }
    let mut rest = None;
    if what == What::Filing {
        match rest_of(tree, [tip, d, to], [&homes[0], &homes[1]], &moving)? {
            Ok(of) => rest = of,
            Err(why) => held.push(why),
        }
    }
    if rest.is_none() && ready.is_empty() {
        return Ok(Some(if held.is_empty() {
            Track::Silent
        } else {
            Track::Waits(held.join("; "))
        }));
    }
    let mut judged = fit(tree, [d, to], rest.as_deref(), &ready)?;
    // refused together: each part is asked by itself, and those that stand are asked once more together
    if judged.is_err() && ready.len() + usize::from(rest.is_some()) > 1 {
        let mut stand = Vec::new();
        for m in ready {
            match fit(tree, [d, to], None, std::slice::from_ref(&m))? {
                Ok(_) => stand.push(m),
                Err(why) => held.push(m.waits(&why)),
            }
        }
        if rest.is_some() {
            if let Err(why) = fit(tree, [d, to], rest.as_deref(), &[])? {
                held.push(why);
                rest = None;
            }
        }
        if rest.is_none() && stand.is_empty() {
            return waits(held.join("; "));
        }
        judged = fit(tree, [d, to], rest.as_deref(), &stand)?;
    }
    let f = match judged {
        Ok(f) => f,
        Err(why) => {
            held.push(why);
            return waits(held.join("; "));
        }
    };
    let staging = match under_staging(tree, &f, &[to])? {
        Ok(s) => s,
        Err(why) => return waits(why),
    };
    let moved = branches::advance(tree, DEVELOP, &f, d)? == Swap::Moved;
    Ok(moved.then(|| Track::Moved {
        from: d.to_owned(),
        to: f,
        staging,
        held,
    }))
}

// The tree of `develop` at `d` with what the filing holds beside the features it moves: none where it holds nothing else, `Ok(Err)` why
// that part waits.
fn rest_of(
    tree: &Path,
    [tip, d, to]: [&str; 3],
    homes: [&[Feature]; 2],
    moving: &[moves::Move],
) -> Result<Result<Option<String>, String>, String> {
    match specs_alone::files(tree, [tip, d, to], homes, moving)? {
        Ok(files) if files.is_empty() => Ok(Ok(None)),
        Ok(files) => Ok(specs_alone::merged(tree, [tip, d, to], &files)?.map(Some)),
        Err(why) => Ok(Err(why)),
    }
}

// The commit on `d` that holds `rest` (`develop`'s own tree where none) with `ready` moved there, or why `develop` would be wrong or
// refused with it.
fn fit(
    tree: &Path,
    [d, to]: [&str; 2],
    rest: Option<&str>,
    ready: &[moves::Move],
) -> Result<Result<String, String>, String> {
    let own = format!("{d}^{{tree}}");
    let of = moves::made(tree, rest.unwrap_or(&own), to, ready)?;
    let f = laid(tree, d, to, &of)?;
    let taken = super::taken_ids::introduced(tree, d, &f)?;
    if !taken.is_empty() {
        return Ok(Err(format!(
            "it would put a task id on a second task line on develop: {}",
            taken.join("; ")
        )));
    }
    // what the landing's first pass would refuse of `develop` for this move, asked of the commit laid there, which `staging`'s
    // own judgment of the filing (`file_staged/held.rs`) does not read: a review or a verdict it leaned on may stand on `staging` alone
    let refused = super::file_staged::refused_on_develop(tree, d, &f)?;
    if refused.is_empty() {
        return Ok(Ok(f));
    }
    Ok(Err(format!(
        "the landing's first pass would refuse develop for it: {refused}"
    )))
}

// The commit on `d` that holds the tree `of`, the filing `to` merged there, and the idents' lists written with it.
fn laid(tree: &Path, d: &str, to: &str, of: &str) -> Result<String, String> {
    let of = refs::fresh(tree, d, of)?;
    let msg = format!(
        "file-staged: staging's {} laid onto develop {}, files under specs/ alone",
        short(to),
        short(d)
    );
    commit(tree, &of, &[d], &msg)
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
            let ours = moves::before_merge(tree, green, &now)?;
            let of = match refs::merged(tree, &ours, &now)? {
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

mod moves;
mod refs;
mod spec_files;
mod specs_alone;

#[cfg(test)]
mod tests;
