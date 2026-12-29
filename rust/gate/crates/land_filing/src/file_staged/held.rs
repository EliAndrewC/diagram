// What a filing holds back: a feature directory the landing's first pass would refuse once it stood on `staging`, such as a new
// feature's request.md with no spec.md yet, or an unreviewed spec. Filed, it would stop every lane batch on a check that no builder
// could answer. A closing that owes what closing owes is held the same way ([`closing`]), and so is every
// other row of that pass a filing of spec files can trip ([`rows`]); what a filing lays onto `develop` is asked the same ([`newly`]).
//
// The judgment is the landing's own, asked of the one reading each check uses, never a copy: the review gate's
// [`karo_gate_arbiter::arbiter::spec_owes`] (the gate asks it as `karo-gate arbiter spec-owes`) and the Affects check's
// [`karo_gate_cohort::open_features::affects_problem`] (`open-features --check`'s per-feature test). A directory with no spec.md at all
// is asked for here, since the Affects check names it only where the repository has a vocabulary. Every feature directory the filing's
// delta touches (`staging`'s tip to what it would move to) is judged, as the review gate judges it, and read from that commit's own
// files, so the clone's untracked drafts never count. A request.md or tasks.md in a directory whose spec is FAITHFUL is filed; in one
// whose spec owes its verdict it is held with the rest, as the gate would refuse it.
//
// The whole directory is held. `staging` gets a commit whose one parent is its tip and whose tree is what the filing would put there,
// with each held directory as that tip had it ([`without`]). The clone's place is then its own commit merged with the new tip, the
// drafts in its tree ([`kept`]). The next filing judges the directory again and files it once its spec-cycle has recorded FAITHFUL.
// PROCESS: LANDING_TAKES_FINISHED_WORK.filing_holds_back
// PROCESS: SPEC_VERDICT_READ_ONCE.one_reader

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_arbiter::arbiter::spec_owes;
use karo_gate_cohort::open_features::affects_problem;
use karo_os::tempdir::TempDir;
use karo_os::tooling_home::HOME;
use karo_records::features::archive::size_row;
use karo_records::features::{feature, vocabulary, AFFECTS};
use karo_text::settings_dir;

use super::super::tree_edit::{asked, Edits};
use super::super::unfinished::{git, merge_tree};
use super::{must, must_raw};

// A path a filing holds back: a feature directory `specs/open/features/<feature>`, or a file of the reviewer notes or their ledger whose pointer
// reaches one ([`super::coverage::pointing`]) - and why, naming what owes it.
#[derive(Debug, PartialEq, Eq)]
pub struct Held {
    pub dir: String,
    pub why: String,
}

impl Held {
    // The held paths and their whys, for the filing's line: paths held for one why said together, as `a, b (why)`.
    pub(super) fn said_all(held: &[Self]) -> String {
        let mut out: Vec<(Vec<&str>, &str)> = Vec::new();
        for h in held {
            match out.last_mut() {
                Some((dirs, why)) if *why == h.why => dirs.push(&h.dir),
                _ => out.push((vec![&h.dir], &h.why)),
            }
        }
        out.iter()
            .map(|(dirs, why)| format!("{} ({why})", dirs.join(", ")))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

// The feature directory a changed path is in, where it is one.
fn dir_of(path: &str) -> Option<String> {
    // where the path has it, in either layout of `specs/`
    let r = karo_gate_core::spec_dir::read(path)?;
    let feature = matches!(r.unit, karo_records::features::lookup::Unit::Feature(_));
    (feature && !r.file.is_empty()).then(|| r.home.to_owned())
}

// Each path `at` holds under `dirs` and among `files`, written under `into` as `at` has them, by a scratch index: one file read a
// process would take a feature of hundreds of files past the seconds a filing has.
fn written(
    tree: &Path,
    at: &str,
    dirs: &[String],
    files: &[&str],
    into: &Path,
) -> Result<(), String> {
    // one listing for them all, in the form `update-index` reads
    let listed = if dirs.is_empty() {
        String::new()
    } else {
        let mut args = vec!["ls-tree", "-r", "-z", "--full-tree", at, "--"];
        args.extend(dirs.iter().map(String::as_str));
        must_raw(tree, &args)?
    };
    if !listed.is_empty() {
        let scratch = TempDir::new("file-staged-read");
        let index = scratch.path().join("index");
        let index = Some(index.as_path());
        asked(
            tree,
            index,
            &["update-index", "-z", "--index-info"],
            &listed,
        )?;
        let into = format!("--prefix={}/", into.display());
        asked(tree, index, &["checkout-index", "-a", "-q", &into], "")?;
    }
    for rel in files {
        if let Ok(text) = must_raw(tree, &["show", &format!("{at}:{rel}")]) {
            write_at(&into.join(rel), &text)?;
        }
    }
    Ok(())
}

// [`written`] of `dirs` as they stand now and `at`, a commit before, had them: one that has moved since between the open and the closed
// features is read from the folder it stood in and written under its place now, so that the two copies are compared as one directory.
fn written_before(
    tree: &Path,
    at: &str,
    dirs: &[String],
    files: &[&str],
    into: &Path,
) -> Result<(), String> {
    let stood = stood_at(tree, at, dirs);
    written(tree, at, &stood, files, into)?;
    for (was, now) in stood.iter().zip(dirs).filter(|(was, now)| was != now) {
        let now = into.join(now);
        std::fs::create_dir_all(now.parent().unwrap_or(into))
            .and_then(|()| std::fs::rename(into.join(was), &now))
            .map_err(|e| format!("{}: {e}", now.display()))?;
    }
    Ok(())
}

// Where commit `at` has the feature that each of `dirs` is the directory of: that directory itself, or its place in the other folder;
// itself where it has neither. One listing for them all.
fn stood_at(tree: &Path, at: &str, dirs: &[String]) -> Vec<String> {
    let places = |dir: &str| {
        let named = karo_gate_core::spec_dir::feature_of(dir);
        let of = named.map(|(name, _)| karo_gate_core::spec_dir::places(name, ""));
        let mut all = vec![dir.to_owned()];
        all.extend(
            of.iter()
                .flatten()
                .map(|p| p.trim_end_matches('/').to_owned()),
        );
        all.retain(|p| !p.is_empty());
        all
    };
    let each: Vec<Vec<String>> = dirs.iter().map(|d| places(d)).collect();
    if each.is_empty() {
        return Vec::new(); // git would list the whole top
    }
    let mut args = vec![
        "ls-tree",
        "-d",
        "-z",
        "--name-only",
        "--full-tree",
        at,
        "--",
    ];
    args.extend(each.iter().flatten().map(String::as_str));
    let said = must_raw(tree, &args).unwrap_or_default();
    let has: BTreeSet<&str> = said.split('\0').collect();
    let stood = |all: &Vec<String>| all.iter().find(|p| has.contains(p.as_str())).cloned();
    each.iter()
        .zip(dirs)
        .map(|(all, dir)| stood(all).unwrap_or_else(|| dir.clone()))
        .collect()
}

// `text` written at `path`, its directories made first.
fn write_at(path: &Path, text: &str) -> Result<(), String> {
    // no parent (the root, or an empty path) is the empty path, which `create_dir_all` takes as made
    let parent = path.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

// The feature directories `tip..to` touches that the landing's first pass or the push would refuse on `staging`, each with why.
pub fn held(tree: &Path, tip: &str, to: &str) -> Result<Vec<Held>, String> {
    let (mut out, brought) = refused(tree, tip, to)?;
    out.extend(brought);
    Ok(out)
}

// [`held`] of a move of `develop` from `from` to `to`, less what `from` refuses already of a directory's own files: the batch is refused
// there whatever this move does, and the move may be part of the cure. A reason `from` does not give is the move's own, and holds.
pub fn newly(tree: &Path, from: &str, to: &str) -> Result<Vec<Held>, String> {
    let (mut out, brought) = refused(tree, from, to)?;
    if !out.is_empty() {
        let scratch = TempDir::new("file-staged-held-was");
        let root = scratch.path();
        let dirs: Vec<String> = out.iter().map(|h| h.dir.clone()).collect();
        written_before(tree, from, &dirs, &[&vocabulary_path()], root)?;
        let was = standing(tree, from, root, &dirs)?;
        out.retain(|h| {
            let mut stood = was.iter().filter(|w| w.dir == h.dir);
            !stood.any(|w| h.why.split("; ").all(|reason| w.why.contains(reason)))
        });
    }
    out.extend(brought);
    Ok(out)
}

// The Affects tags' vocabulary, its path from the root.
fn vocabulary_path() -> String {
    format!("{HOME}/{AFFECTS}")
}

// The directories `from..to` touches whose own files at `to` the first pass refuses ([`standing`]), and of the others those the move
// brings one of the push's rows to refuse ([`rows`]).
fn refused(tree: &Path, from: &str, to: &str) -> Result<(Vec<Held>, Vec<Held>), String> {
    let dirs = touched(tree, from, to)?;
    if dirs.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let scratch = TempDir::new("file-staged-held");
    let root = scratch.path();
    written(tree, to, &dirs, &[&vocabulary_path()], root)?;
    let own = standing(tree, to, root, &dirs)?;
    let rest: Vec<String> = dirs
        .into_iter()
        .filter(|d| root.join(d).is_dir() && !own.iter().any(|h| h.dir == *d))
        .collect();
    let brought = rows::held(tree, [from, to], root, &rest)?;
    Ok((own, brought))
}

// The feature directories `tip..to` touches.
fn touched(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    let names = must_raw(
        tree,
        &["diff", "--no-renames", "--name-only", "-z", tip, to],
    )?;
    let paths: Vec<&str> = names.split('\0').filter(|p| !p.is_empty()).collect();
    let dirs: BTreeSet<String> = paths.iter().filter_map(|p| dir_of(p)).collect();
    Ok(dirs.into_iter().collect())
}

// Each of `dirs`, as commit `at` has them under `root`, whose own files the first pass refuses: its spec, its Affects line, or a
// closing that owes.
fn standing(tree: &Path, at: &str, root: &Path, dirs: &[String]) -> Result<Vec<Held>, String> {
    let vocab = vocabulary(root)?;
    let mut out = Vec::new();
    let mut rest = Vec::new();
    for dir in dirs {
        let d = root.join(dir);
        if !d.is_dir() {
            continue; // `at` has none: nothing is filed there to refuse
        }
        let number = number_of(dir);
        let f = feature(&d, &vocab)?;
        let why = if f.no_spec {
            Some(format!("no spec.md yet - feature {number}'s spec-cycle owes its first spec and its FAITHFUL verdict: dispatch it"))
        } else if spec_owes(&d) {
            Some(format!("its spec.md's Review history records no FAITHFUL - feature {number}'s spec-cycle owes the spec-fidelity verdict: dispatch it"))
        } else {
            affects_problem(root, &f).map(|p| {
                format!("the Affects check: {p} - feature {number}'s spec-cycle owes the line: dispatch it")
            })
        };
        let dir = dir.clone();
        if let Some(why) = why {
            out.push(Held { dir, why });
        } else {
            rest.push(dir);
        }
    }
    // a closing that owes what closing owes, which the push's closing row would refuse
    out.extend(closing::held(tree, at, root, &rest)?);
    Ok(out)
}

// The number of the feature at `dir`, `477` of `F477`.
fn number_of(dir: &str) -> &str {
    karo_gate_core::spec_dir::feature_of(dir)
        .map_or(dir, |(f, _)| f)
        .split('-')
        .next()
        .unwrap_or_default()
}

// The commit `staging` takes in place of `to` where `held` is not empty: `to`'s tree with each held directory as `tip` has it
// (absent where `tip` has none), its one parent `tip` - or none where that tree is `tip`'s own, nothing new to file.
pub(super) fn without(
    tree: &Path,
    tip: &str,
    to: &str,
    held: &[Held],
    subject: &str,
) -> Result<Option<String>, String> {
    // a directory the filing moves between the open and the closed features is held at both places: taken out of the new one, and put
    // back where `tip` has it
    let dirs: Vec<String> = held.iter().map(|h| h.dir.clone()).collect();
    let places: Vec<String> = stood_at(tree, tip, &dirs)
        .into_iter()
        .zip(dirs)
        .flat_map(|(was, dir)| {
            let own = (was != dir).then_some(dir);
            own.into_iter().chain([was])
        })
        .collect();
    let named: Vec<&str> = places.iter().map(String::as_str).collect();
    let mut edits = Edits::default();
    edits.out_of(tree, to, &named)?;
    // one `tip` has not is held absent
    edits.put_from(tree, tip, &named)?;
    if let Some(text) = size_rows(tree, tip, to, &places) {
        // by the name the commit filed holds it by
        let at = settings_dir::either(size_row::BASELINE, |p| {
            git(tree, &["cat-file", "-e", &format!("{to}:{p}")])
                .is_ok_and(|(rc, _)| rc == 0)
                .then(|| p.to_owned())
        });
        let at = at.unwrap_or_else(|| size_row::BASELINE.to_owned());
        edits.put_texts(tree, &[("100644".to_owned(), at, text)])?;
    }
    let filtered = edits.made(tree, to)?;
    if filtered == must(tree, &["rev-parse", &format!("{tip}^{{tree}}")])? {
        return Ok(None);
    }
    let mut msg = format!("{subject}\n\nHeld back, not filed (468 T13):\n");
    msg.extend(held.iter().map(|h| format!("- {} ({})\n", h.dir, h.why)));
    Ok(Some(must(
        tree,
        &["commit-tree", &filtered, "-p", tip, "-m", &msg],
    )?))
}

// The md-size baseline of a filing that holds the directories `places` back: `to`'s, with the row `tip` has of each file in one put back. The
// roll-over of a directory takes out the rows of the files it removes, but where that directory is then held the files still stand.
// None where `to` took out no such row.
fn size_rows(tree: &Path, tip: &str, to: &str, places: &[String]) -> Option<String> {
    let at = |rev: &str| {
        settings_dir::either(size_row::BASELINE, |p| {
            must_raw(tree, &["show", &format!("{rev}:{p}")]).ok()
        })
    };
    let (was, now) = (at(tip)?, at(to)?);
    let in_held = |file: &str| {
        places
            .iter()
            .any(|dir| file.strip_prefix(dir).is_some_and(|r| r.starts_with('/')))
    };
    let kept = |line: &str| now.lines().any(|l| l == line);
    let back = |line: &str| !kept(line) && size_row::names(line, &in_held);
    if !was.lines().any(back) {
        return None;
    }
    let rows = was.lines().filter(|l| kept(l) || back(l));
    // a row a held directory's move gave its new path is the old one, put back above
    let added = now
        .lines()
        .filter(|l| !was.lines().any(|w| w == *l) && !size_row::names(l, &in_held));
    Some(rows.chain(added).fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    }))
}

// The commit the clone's next filing starts from, after a filing that held something back. Its parents are the clone's `head` and
// `staging`'s new tip `filed`; its tree is what the filing would have put on `staging` (`merged`), the held drafts with it. So what the
// filing took is common ground for the next one: a file it filed and the clone changes again merges as the clone's change alone. From
// `head` alone, the common ancestor with `staging` would be older than both copies, and the two would conflict. The held directories
// still read, against that tip, as the clone's change, so the next filing judges them again.
//
// That tree is the merge of the commits `merged` and `filed`, because a hand-in may have moved `staging` past the filing's own commit
// `own` since the swap. With `merged`'s tree alone the commit would stand on that tip without the hand-in's change, and the next filing
// would revert the hand-in on `staging`. Where the two do not merge cleanly (a hand-in that wrote a path a held draft writes), the
// second parent is `own` in place of `filed` and the tree is `merged`'s: nothing of `staging` is lost to the clone, and the next filing
// merges the hand-in.
pub fn kept(
    tree: &Path,
    head: &str,
    merged: &str,
    filed: &str,
    own: &str,
) -> Result<String, String> {
    let merge = merge_tree(tree, &[], None, [merged, filed])?;
    let (of, beside) = if merge.rc == 0 {
        (merge.tree, filed)
    } else {
        (format!("{merged}^{{tree}}"), own)
    };
    let msg = format!(
        "file-staged: the clone's {} beside staging {}, keeping what was held back (477 T41)",
        super::short(head),
        super::short(beside)
    );
    must(
        tree,
        &["commit-tree", &of, "-p", head, "-p", beside, "-m", &msg],
    )
}

mod closing;
pub use closing::{turned, Turned};
mod rows;

#[cfg(test)]
mod tests;
