// A SPEC-ONLY FILING GOES ONTO `develop` AT ONCE (468 T192; lane-195's tier review, f251; the GM, `specs/464-develop-to-main-tier/
// request.md` line 113: "it sounds like we need a process change if it's possible to go 40 minutes with a task not being abloe to
// be worked because the develop branch is red! Whether that's reading tasks from staging, or pushing them directly to develop or
// something else."). At `start-base` `develop` a handout's tree starts at `develop`, and 468 T186 passes over a task whose line
// `develop` lacks until the correctness tier promotes `staging` - a wait a red `staging` made unbounded.
//
// [`filed`]: once `make file-staged` moved `staging` from `tip` to `to`, and every path that move changed is spec-only ([`spec_only`]:
// the record of the work, no engine code and no Rust), the move's change is laid onto `develop`'s tip as a commit of its own (a
// three-way merge with `tip` as base, so a line a hand-in wrote on `staging` stays off `develop`; a conflicted `specs/*/tasks.md`
// or `plan.md` settled by `spec_files.rs`'s rules on that base, 477 T235, which lay the filing's lines alone beside a hand-in's
// change to the file), `staging` takes that commit by a merge first - so `staging` always holds `develop` - and `develop` is moved
// onto it by the swap. A filing carrying anything else, a change that does not lay onto `develop`, a second task line it would put
// there, a tick whose task's record or plan section waits on `staging` (`record.rs`), or a swap lost to another writer leaves
// `develop` as it stood: the filing waits for the promotion, said in one line. One that conflicts and only adds - tasks, their plan
// sections, queue lines, words at the end of request.md - is put into `develop`'s own copies (`additions.rs`, 497 T45). A line written by a hand-in comes with code and still waits (468 T186).
//
// THE REFS A FILING'S OWN DOOR REGENERATES (490 T72): `make file-staged` commits each ident's `refs.json` its change moved beside it
// (`process_refs.rs`, 483 T32), so a line naming an ident was never spec-only: 490 T71, a close-out's fix round, stayed on `staging`
// and its next command, `make builder-brief`, was refused. Such a file ([`regenerated`]) holds no filing: the rest is laid, and
// `develop` keeps its own copy until the promotion brings `staging`'s. Never laid with the rest: it reads the whole tree, so
// `staging`'s copy is not `develop`'s, and two copies conflict at the next [`promote`]. A DECISION.
//
// [`promote`]: the correctness tier, `develop`'s other writer, moves `develop` to a snapshot it ran green; where a filing moved
// `develop` meanwhile by spec-only commits, the snapshot and `develop`'s tip are merged (a conflicted tasks.md or plan.md by
// `spec_files.rs`'s rules, 477 T235), `staging` takes the merge, and `develop` moves onto it - in place of the error a lost swap was (`develop was moved by another writer`). A move by anything else is still
// that error, the caller's to say ([`Unmoved::Moved`]); a merge that stops is said with what conflicts ([`Unmoved::Conflict`], 489 T99). The merge is taken wherever the green commit lacks `develop`'s tip (468 T195), not only where
// `develop` moved during the run: a filing taken before the snapshot leaves a bisection's first prefix without it, and its
// spec-only test reads what the merge adds to the green commit.
//
// A TASK BLOCK WHOSE TWO COPIES DIFFER is a choice between the sides that no rule makes (`carry/once.rs`, 477 T234): a filing that
// meets one waits for the promotion, unless it lays as an addition (`additions.rs`); a promotion that meets one leaves `develop`
// where it stood, the conflict named ([`Unmoved::Conflict`]).

use std::path::Path;

use super::branches::{self, short, Swap, DEVELOP, STAGING};
use super::take_main::TAKE_TRIES;
use super::unfinished::{git, lines};

// Whether `path` is spec-only: under `specs/` or `docs/process/audits/`, or another of the coordinator's own files
// ([`l7r_lane::coordinator::kept_path`]: the review ledger).
#[must_use]
pub fn spec_only(path: &str) -> bool {
    path.starts_with("specs/")
        || path.starts_with("docs/process/audits/")
        || l7r_lane::coordinator::kept_path(path)
}

// Whether `path` is an ident's `refs.json` (`docs/process/<IDENT>/refs.json`), which `make process-refs` and the filing's door write.
fn regenerated(path: &str) -> bool {
    path.strip_prefix("docs/process/")
        .and_then(|r| r.strip_suffix("/refs.json"))
        .is_some_and(|ident| !ident.contains('/'))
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

// The first path `from`..`to` changes that is not spec-only; `Ok(None)` where every one is.
fn not_spec(tree: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    let names = must(tree, &["diff", "--no-renames", "--name-only", from, to])?;
    Ok(lines(&names).into_iter().find(|p| !spec_only(p)))
}

fn commit(tree: &Path, of: &str, parents: &[&str], msg: &str) -> Result<String, String> {
    let mut args = vec!["commit-tree", of];
    for p in parents {
        args.extend(["-p", p]);
    }
    args.extend(["-m", msg]);
    must(tree, &args)
}

// `c` put under `staging`: `staging`'s tip merged with it and the swap made, a lost swap done again on the tip that stands; the tip
// `staging` then holds, or why not (a conflict, or the swap lost past [`TAKE_TRIES`]).
//
// `made_of`, where not empty, is the commits `c`'s change was made of (a filing's `to`; a promotion's green commit and filings):
// while the tip holds them all, `staging` already holds all `c` brings, so the merge keeps the tip's own tree (477 T221: a text
// merge on develop's tip as base laid the filing's block a second time beside `staging`'s own, 477 T220 twice at 1cce64d821).
// A promotion's two (489 T99) are two merge bases of the tip and `c`, whose own merge git hands the rules as the base, conflict
// markers and all: check-3178's index `stage 1 is not JSON`, its 16.5 minutes of green thrown away - every one of the 20 greens
// the lane's log held stopped so (2026-12-08 to 2026-12-18) had both sides on `staging`, replayed in a scratch clone.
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
            // a tasks.md or plan.md both changed merged by the carry's rules (477 T224, `spec_files.rs`)
            spec_files::merged(tree, None, &tip, c)?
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

// The fast track of a filing that moved `staging` from `tip` to `to` (the module's doc), in `tree`, a tree of the clone.
//
// # Errors
// A git call that fails.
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
    let (refs, rest): (Vec<String>, Vec<String>) =
        lines(&names).into_iter().partition(|p| regenerated(p));
    if let Some(p) = rest.iter().find(|p| !spec_only(p)) {
        return Ok(Track::Waits(format!("it carries {p}, not spec-only")));
    }
    // the filing without the refs its door regenerated (490 T72): a commit no branch holds, the lay's side alone
    let laid = if refs.is_empty() {
        to.to_owned()
    } else {
        let of = spec_files::as_at(tree, to, tip, &refs)?;
        commit(
            tree,
            &of,
            &[tip],
            "file-staged: the filing without the refs its door regenerated (490 T72)",
        )?
    };
    let of = match spec_files::merged(tree, Some(tip), &d, &laid)? {
        Ok(of) => of,
        // a filing that only adds is put into develop's own copies (497 T45, until 498 T16)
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
    // 477 T226: a removal git reads as of develop's one copy of a line `staging` still holds (a duplicate taken out of `staging`)
    let lost = super::taken_ids::lost(tree, &d, to, &f)?;
    if !lost.is_empty() {
        return Ok(Track::Waits(format!(
            "it would take off develop the task line of {}, which staging still holds",
            lost.join(", ")
        )));
    }
    // 490 T68's repair r631, 489 T95: a tick whose task's record or plan section waits on `staging` waits with it (`record.rs`)
    let awaited = record::awaited(tree, &d, to, &f)?;
    if !awaited.is_empty() {
        return Ok(Track::Waits(format!(
            "it would tick on develop {}",
            awaited.join("; ")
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

// A commit `c` of spec-only paths made on `develop`'s tip `d`, put onto `develop` (468 T278: the direct route's tick of a task whose
// box a filing put on `develop` and main lacks): `staging` takes it by a merge first, as a filing's commit ([`filed`]), then `develop`
// moves onto it by the swap.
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

// Why [`promote`] left `develop` where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unmoved {
    // `develop` stands at this tip, moved there by another writer or lacking in the green commit's history.
    Moved(String),
    // `develop` at `stands` took spec-only filings alone, and the green commit does not merge with them, or the merge with
    // `staging`: `why` names what conflicts (489 T99).
    Conflict { stands: String, why: String },
}

// The correctness tier's move of `develop` to `green` (a snapshot or prefix it ran green, holding `base`), `develop` standing at
// `now` (`base` where nothing else moved it): `develop`'s new tip - `green`, or `green` merged with spec-only filings `develop` took
// meanwhile, `staging` holding the merge (the module's doc) - or why it was not moved ([`Unmoved`]).
//
// # Errors
// A git call that fails.
pub fn promote(
    tree: &Path,
    green: &str,
    base: &str,
    now: &str,
) -> Result<Result<String, Unmoved>, String> {
    let mut now = now.to_owned();
    for _ in 0..=TAKE_TRIES {
        // 468 T195: by what `green` holds too, not by `now == base` alone - a filing put onto develop before the snapshot was taken
        // leaves `base` at it and a bisection's first prefix without it
        let to = if now == base && holds(tree, &now, green)? {
            green.to_owned()
        } else {
            if !holds(tree, base, &now)? || not_spec(tree, base, &now)?.is_some() {
                return Ok(Err(Unmoved::Moved(now)));
            }
            let of = match spec_files::merged(tree, None, green, &now)? {
                Ok(of) => of,
                Err(why) => return Ok(Err(Unmoved::Conflict { stands: now, why })),
            };
            // what the merge adds to `green`, read from the trees: a criss-cross (a prefix and develop's earlier merge of the one
            // before it with the filing) has two merge bases, and one of them reads the prefix's own code as develop's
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
mod spec_files;

#[cfg(test)]
mod tests;
