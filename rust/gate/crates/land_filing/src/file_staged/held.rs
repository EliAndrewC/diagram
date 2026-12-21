// WHAT A FILING HOLDS BACK (468 T13): a feature directory the landing's first pass would refuse once it stood on `staging`. On
// 2026-12-01 the session filed eight new features' drafts - first with no spec.md (their request.md alone), then with unreviewed
// specs - and every lane batch stopped on its first pass: lane-67 on the Affects push-check ("no spec.md - write one first"),
// lane-68 on the review gate ("has no fidelity verdict"), each "a row naming no change of the batch" that no builder could answer.
// A closing that owes what closing owes is held the same way, the push's own reasons asked ([`closing`], 477 T34).
//
// The judgment is the landing's own, asked of the one reading each check uses, never a copy: the review gate's
// [`l7r_gate_arbiter::arbiter::spec_owes`] (the gate asks it as `l7r-gate arbiter spec-owes`) and the Affects check's
// [`l7r_gate_cohort::open_features::affects_problem`] (`open-features --check`'s per-feature test), plus a directory with no spec.md
// at all, which the Affects check names only where the repository has a vocabulary. Judged of every feature directory the
// filing's delta (`staging`'s tip to what it would move to) touches, as the review gate judges every directory a delta touches,
// read from that commit's own files: the clone's untracked drafts never count. A request.md alone, or tasks.md, in a directory
// whose spec is FAITHFUL is filed; the same in one whose spec owes its verdict is held with it, as the gate would refuse it.
//
// Held is the whole directory: `staging` gets a commit of its own whose tree is what the filing would put there with each held
// directory as `staging`'s tip had it ([`without`]), its one parent that tip. The clone moves to its own commit merged with that
// new tip, the drafts in its tree ([`kept`], 477 T41: with the clone left at its own commit, a file filed beside a held directory
// and changed again by the clone conflicted at the next filing; a filing from a held tree moves it the same way, 477 T44), and
// the next filing merges HEAD again: a directory whose spec-cycle has since recorded FAITHFUL goes through - the clone converging
// under `staging` then.
// PROCESS: LANDING_TAKES_FINISHED_WORK.filing_holds_back

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_base::tooling_home::HOME;
use l7r_gate_arbiter::arbiter::spec_owes;
use l7r_gate_cohort::open_features::affects_problem;
use l7r_records::features::archive::size_row;
use l7r_records::features::{feature, vocabulary, AFFECTS};

use super::super::unfinished::git;
use super::{must, must_raw};

// A path a filing holds back: a feature directory `specs/<feature>`, or a file of the reviewer notes or their ledger whose pointer
// reaches one (477 T415, [`super::coverage::pointing`]) - and why, naming what owes it.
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
    // where the path has it, either layout (498 T03)
    let r = l7r_gate_core::spec_dir::read(path)?;
    let feature = matches!(r.unit, l7r_records::features::lookup::Unit::Feature(_));
    (feature && !r.file.is_empty()).then(|| r.home.to_owned())
}

// Each path `at` holds under `dirs`, and the vocabulary, written under `into` as `at` has them.
fn written(tree: &Path, at: &str, dirs: &[String], into: &Path) -> Result<(), String> {
    let vocabulary = format!("{HOME}/{AFFECTS}");
    let mut args = vec!["ls-tree", "-r", "-z", "--name-only", at, "--", &vocabulary];
    args.extend(dirs.iter().map(String::as_str));
    for rel in must(tree, &args)?.split('\0').filter(|p| !p.is_empty()) {
        let text = must_raw(tree, &["show", &format!("{at}:{rel}")])?;
        write_at(&into.join(rel), &text)?;
    }
    Ok(())
}

// `text` written at `path`, its directories made first.
fn write_at(path: &Path, text: &str) -> Result<(), String> {
    // no parent (the root, or an empty path) is the empty path, which `create_dir_all` takes as made
    let parent = path.parent().unwrap_or(Path::new(""));
    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

// The feature directories `tip..to` touches that the landing's first pass would refuse on `staging`, each with why.
pub fn held(tree: &Path, tip: &str, to: &str) -> Result<Vec<Held>, String> {
    let names = must_raw(
        tree,
        &["diff", "--no-renames", "--name-only", "-z", tip, to],
    )?;
    let paths: Vec<&str> = names.split('\0').filter(|p| !p.is_empty()).collect();
    let engine_changed = paths.iter().any(|p| p.starts_with("l7r/"));
    let dirs: Vec<String> = paths
        .iter()
        .filter_map(|p| dir_of(p))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    let scratch = TempDir::new("file-staged-held");
    let root = scratch.path();
    written(tree, to, &dirs, root)?;
    let vocab = vocabulary(root)?;
    let mut out = Vec::new();
    let mut rest = Vec::new();
    for dir in dirs {
        let d = root.join(&dir);
        if !d.is_dir() {
            continue; // the delta removes it: nothing is filed there to refuse
        }
        let number = l7r_gate_core::spec_dir::feature_of(&dir)
            .map_or(dir.as_str(), |(f, _)| f)
            .split('-')
            .next()
            .unwrap_or_default()
            .to_owned();
        let f = feature(&d, &vocab)?;
        let why = if f.no_spec {
            Some(format!("no spec.md yet - feature {number}'s spec-cycle owes its first spec and its FAITHFUL verdict"))
        } else if spec_owes(&d, engine_changed) {
            Some(format!("its spec.md's Review history records no FAITHFUL - feature {number}'s spec-cycle owes the spec-fidelity verdict (the review gate refuses it)"))
        } else {
            affects_problem(root, &f).map(|p| {
                format!("the Affects check: {p} - feature {number}'s spec-cycle owes the line")
            })
        };
        if let Some(why) = why {
            out.push(Held { dir, why });
        } else {
            rest.push(dir);
        }
    }
    // a closing that owes what closing owes, which the push's closing row would refuse (477 T34)
    out.extend(closing::held(tree, to, root, &rest)?);
    Ok(out)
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
    let scratch = TempDir::new("file-staged-index");
    let index = scratch.path().join("index");
    let with_index = |args: &[&str]| -> Result<String, String> {
        checked(
            args,
            l7r_gate_core::spawn::output(
                std::process::Command::new("git")
                    .arg("-C")
                    .arg(tree)
                    .args(args)
                    .env("GIT_INDEX_FILE", &index),
            ),
        )
    };
    with_index(&["read-tree", to])?;
    for h in held {
        // forced (477 T255): the index is this scratch one, read from `to`, so git's guard for staged work (a file staged at
        // content neither the working file nor HEAD has, refused without -f) guards nothing here; 484's arbiter.jsonl hit it
        with_index(&[
            "rm",
            "-r",
            "-q",
            "-f",
            "--cached",
            "--ignore-unmatch",
            "--",
            &h.dir,
        ])?;
        let at = format!("{tip}:{}", h.dir);
        let (rc, kind) = git(tree, &["cat-file", "-t", &at])?;
        if rc != 0 {
            continue; // `tip` has none: held is absent
        }
        if kind.trim() == "tree" {
            with_index(&["read-tree", &format!("--prefix={}/", h.dir), &at])?;
        } else {
            // a held file (477 T415): its entry as `tip` has it, `<mode> blob <sha>\t<path>`
            let entry = must(tree, &["ls-tree", tip, "--", &h.dir])?;
            let mut f = entry.split_whitespace();
            let (mode, sha) = (f.next().unwrap_or_default(), f.nth(1).unwrap_or_default());
            with_index(&[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("{mode},{sha},{}", h.dir),
            ])?;
        }
    }
    if let Some(text) = size_rows(tree, tip, to, held) {
        let at = scratch.path().join("baseline");
        write_at(&at, &text)?;
        let blob = with_index(&["hash-object", "-w", "--", &at.to_string_lossy()])?;
        let entry = format!("100644,{blob},{}", size_row::BASELINE);
        with_index(&["update-index", "--add", "--cacheinfo", &entry])?;
    }
    let filtered = with_index(&["write-tree"])?;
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

// The md-size baseline of a filing that holds `held` back (497 T71 (4)): `to`'s, with the row `tip` has of each file in a held
// directory put back where `tip` has it, since that file stands there still - the roll-over of a directory then held took out the
// rows of the files it removed. None where `to` took out no such row.
fn size_rows(tree: &Path, tip: &str, to: &str, held: &[Held]) -> Option<String> {
    let at = |rev: &str| must_raw(tree, &["show", &format!("{rev}:{}", size_row::BASELINE)]).ok();
    let (was, now) = (at(tip)?, at(to)?);
    let in_held = |file: &str| {
        held.iter().any(|h| {
            file.strip_prefix(&h.dir)
                .is_some_and(|r| r.starts_with('/'))
        })
    };
    let kept = |line: &str| now.lines().any(|l| l == line);
    let back = |line: &str| !kept(line) && size_row::names(line, &in_held);
    if !was.lines().any(back) {
        return None;
    }
    let rows = was.lines().filter(|l| kept(l) || back(l));
    let added = now.lines().filter(|l| !was.lines().any(|w| w == *l));
    Some(rows.chain(added).fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    }))
}

// Where the clone stands after a filing that held something back (477 T41): a commit of `merged`'s tree - what the filing would
// have put on `staging`, the held drafts with it - whose parents are the clone's `head` and `staging`'s new tip `filed`. So what
// the filing took is common ground for the next one: a file it filed and the clone changes again merges as the clone's change
// alone, where with `head` alone its common ancestor with `staging` was older than both copies and the two conflicted (staging's
// 12792fc41d, then 606365254d's filing stopped on 479's spec.md). The held directories read, against that tip, as the clone's
// change still, so the next filing judges them again.
//
// Its tree is `merged` merged with `filed` (477 T47, f322): on the fast track `filed` is the tip the filing read again from
// `staging`, which a hand-in may have moved past the filing's own commit `own` since the swap - with `merged`'s tree alone the
// clone's commit stood on that tip without the hand-in's change, and the next filing from it reverted the hand-in on `staging`.
// Where the two do not merge cleanly (a hand-in that wrote a path a held draft writes), its second parent is `own` in place of
// `filed` and its tree `merged`'s: nothing of `staging` is lost to the clone, and the next filing merges the hand-in then.
pub fn kept(
    tree: &Path,
    head: &str,
    merged: &str,
    filed: &str,
    own: &str,
) -> Result<String, String> {
    let (rc, out) = git(tree, &["merge-tree", "--write-tree", merged, filed])?;
    let (of, beside) = if rc == 0 {
        (
            out.lines().next().unwrap_or_default().trim().to_owned(),
            filed,
        )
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

// What a git call `args` gave, its stdout trimmed where it succeeded, else the failure: git that could not be started, or
// its status and stderr.
fn checked(args: &[&str], out: std::io::Result<std::process::Output>) -> Result<String, String> {
    match out {
        Ok(out) if out.status.success() => {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
        }
        Ok(out) => Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )),
        Err(e) => Err(format!("git: {e}")),
    }
}

mod closing;

#[cfg(test)]
mod tests;
