// A hand-in confirms that `make builder-checks` answered green for what it hands in, and tests and compiles nothing itself, since that
// would only repeat the builder's own run. Where no such green stands it is refused before anything is done, with the command that
// makes one.
//
// Each green is a line `<git tree> <crate dir> ...` that `scripts/gates/builder-green.sh` writes: the whole tree the checks read, and the
// crates they compiled and tested. Two things are asked of the tree as it stands ([`refused`]):
//
// - a green of the checks that compile nothing, of exactly this tree or of one that differs in nothing they read, as the script that
//   writes the greens says ([`stands`]): an open task's own file may have moved since, or a task been filed;
// - for each crate whose code the work changes, a green naming it over the same code. Documents (but for `.settings/`), `specs/`
//   and comments may have moved since, so a page written after the tests asks for the quick checks again and never for a build.
//
// A stop leaves the work applied on `staging`'s tip, where no green can be of the whole tree without compiling what `staging` gained. So
// a resume is asked only for the crates whose code was edited since the stop, a conflict resolved by hand among them ([`edited`]). What
// the two sides become together is promotion's to test: compiling each such meeting at the hand-in took some five minutes, and none of
// 33 was found broken. Its documents are not asked about, but for one thing that costs no run: where the tree's last check is red over exactly
// what it holds, the resume is refused with that check's output named ([`red`]).
//
// A repair - a batch's fix-up, an integrate repair - is asked for its crates' green alone ([`repair_refused`]), which `make crate-checks`
// keeps too: what reads the whole delta its own first pass asks, or the tiers.
//
// A tree whose base is older than the script keeps no greens, so it is asked for none: promotion tests its work whole. A project that holds
// none of the tools' scripts is asked for its greens by those of the running build ([`script`]).

use std::path::{Path, PathBuf};

use karo_gate_comments::comment_form::only::more_than;
use karo_gate_task_tree::builder_tree::GREENS;
use karo_os::kept_build::LAUNCHER;

use super::super::unfinished::{git_dir, lines};
use super::{crates_of, io, kept_work, must, Hand};

// The script that writes the greens.
const WRITER: &str = "scripts/gates/builder-green.sh";

// The paths a refusal names, the rest counted.
// PROCESS: GUESS
const SHOWN: usize = 5;

// The script that keeps what the tree's last checks answered.
const KEEPER: &str = "scripts/gates/last-run.sh";

// The word that marks a green of the crates' tests alone, `make crate-checks`'.
const TESTS: &str = "--tests";

// One green: the tree the checks read, whether the checks that compile nothing were among them, and the crates tested.
struct Green {
    tree: String,
    quick: bool,
    crates: Vec<String>,
}

// The script `rel` that answers for `tree`: its own, or in another project (`KARO_PROJECT_TREE`, which its Makefile exports) that of the
// kept build this program was started from. None in a tree that holds our launcher and not the script: its base is older than the script.
fn script(tree: &Path, rel: &str) -> Option<PathBuf> {
    let ours = tree.join(LAUNCHER).is_file();
    let at = if ours || karo_text::env::var("KARO_PROJECT_TREE").is_empty() {
        tree.join(rel)
    } else {
        karo_os::kept_build::script(tree, rel)
    };
    Some(at).filter(|s| s.is_file())
}

fn greens(tree: &Path) -> Result<Vec<Green>, String> {
    let text = std::fs::read_to_string(git_dir(tree)?.join(GREENS)).unwrap_or_default();
    let green = |line: &str| {
        let mut words = line.split_whitespace();
        Some(Green {
            tree: words.next()?.to_owned(),
            quick: !line.contains(TESTS),
            crates: words.filter(|w| *w != TESTS).map(named).collect(),
        })
    };
    Ok(text.lines().rev().filter_map(green).collect())
}

// A crate as `CRATE=` may name it, from the root or from `rust/`, as its directory from the root.
fn named(word: &str) -> String {
    let word = word.trim_end_matches('/');
    if word == "rust" || word.starts_with("rust/") {
        word.to_owned()
    } else {
        format!("rust/{word}")
    }
}

fn differ(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let diff = ["diff", "--name-only", "--no-renames", from, to, "--"];
    Ok(lines(&must(tree, &diff)?))
}

// Whether `path` stands where no code does, whatever changes in it.
fn beside(path: &str) -> bool {
    path.starts_with("specs/")
        || karo_text::logs_dir::holds(path)
        || path.starts_with("docs/") && !karo_text::settings_dir::holds(path)
}

// Whether `path` is a document by its place or its kind: an edit of it, a conflict resolved there among them, asks no crate's green of a
// hand-in ([`code`]).
pub(super) fn document(path: &str) -> bool {
    beside(path) || Path::new(path).extension().is_some_and(|e| e == "md")
}

// The files of code that differ between `from` and `now`, which is what the tree holds.
fn code(tree: &Path, from: &str, now: &str) -> Result<Vec<String>, String> {
    let mut files = differ(tree, from, now)?;
    files.retain(|p| !beside(p));
    Ok(more_than(tree, from, files.iter().map(String::as_str)))
}

// The crates of the code `changed` that no green over the same code as `now` names. None in a light tree, which can test no crate: its
// hand-in has taken the change as a deletion alone (`light.rs`), and promotion tests it.
fn owed(tree: &Path, changed: &[String], now: &str, greens: &[Green]) -> Vec<String> {
    if karo_text::builder_pool::is_light(tree) {
        return Vec::new();
    }
    let mut crates = crates_of(tree, changed.iter().map(String::as_str));
    for green in greens {
        if crates.is_empty() {
            break;
        }
        // one that names none of the crates still owed settles none, whatever its tree holds
        if !green.crates.iter().any(|c| crates.contains(c)) {
            continue;
        }
        // a green of this very tree is asked nothing of git, and one whose tree git no longer holds stands for nothing
        let same =
            green.tree == now || code(tree, &green.tree, now).is_ok_and(|moved| moved.is_empty());
        if same {
            crates.retain(|c| !green.crates.contains(c));
        }
    }
    crates
}

fn untested(crates: &[String]) -> String {
    let crates = crates.join(" ");
    format!("hand-in: refused - nothing done: no green make builder-checks stands for {crates} as this tree holds it, and a hand-in tests nothing itself (516 T01) - run `make builder-checks CRATE=\"{crates}\"` to its green, then this again\n")
}

// Whether `writer`, the script that writes `tree`'s greens, says that a green of the checks that compile nothing stands for `now`. Its word is asked, not its exit
// alone, since a script that knows no such question may exit 0.
fn stands(tree: &Path, writer: &Path, now: &str) -> bool {
    let mut script = std::process::Command::new(writer);
    karo_os::spawn::output(script.args(["stands", now]).current_dir(tree))
        .is_ok_and(|o| o.stdout == b"stands\n")
}

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
// Why the work in `tree` may not be handed in yet; none where a green stands for all of it. `kept` is the work's commit where this run
// made one ([`kept_work::keep`]).
pub(super) fn refused(tree: &Path, kept: Option<&str>) -> Result<Option<String>, String> {
    let Some(writer) = script(tree, WRITER) else {
        return Ok(None);
    };
    let (greens, now) = (greens(tree)?, kept_work::tree_of(tree, kept)?);
    let crates = owed(tree, &code(tree, "HEAD", &now)?, &now, &greens);
    if !crates.is_empty() {
        return Ok(Some(untested(&crates)));
    }
    if greens.iter().any(|g| g.quick && g.tree == now) || stands(tree, &writer, &now) {
        return Ok(None);
    }
    let moved = greens
        .iter()
        .find(|g| g.quick)
        .and_then(|last| differ(tree, &last.tree, &now).ok());
    let since = moved.map_or_else(
        || "none stands in this tree".to_owned(),
        |moved| format!("since the last one these moved: {}", shown(&moved)),
    );
    Ok(Some(format!("hand-in: refused - nothing done: no green make builder-checks stands for exactly what this tree holds ({since}), and a hand-in checks nothing itself (516 T01) - run `make builder-checks` with no CRATE=, which compiles nothing, then this again\n")))
}

// Why the repair in `tree` may not be handed in yet: the crates whose code it changes from HEAD, with no green over them as they stand. In a
// merge of `main`, only the files that are neither side's own are the repair's.
pub(super) fn repair_refused(tree: &Path, main: Option<&str>) -> Result<Option<String>, String> {
    if script(tree, WRITER).is_none() {
        return Ok(None);
    }
    let now = kept_work::snapshot(tree)?;
    let mut changed = code(tree, "HEAD", &now)?;
    if let Some(main) = main {
        let theirs = code(tree, main, &now)?;
        changed.retain(|p| theirs.contains(p));
    }
    let crates = owed(tree, &changed, &now, &greens(tree)?);
    Ok((!crates.is_empty()).then(|| untested(&crates)))
}

fn shown(paths: &[String]) -> String {
    let first = paths.iter().take(SHOWN).cloned().collect::<Vec<_>>();
    match paths.len() - first.len() {
        0 => first.join(", "),
        more => format!("{} (+{more} more)", first.join(", ")),
    }
}

// Kept in place of the snapshot by a stop of `ONTO_STAGING=1`, which asked no green of the work: a plain hand-in that resumes it is asked
// for the whole tree's.
const BROUGHT: &str = "brought";

fn left_at(hand: &Hand) -> PathBuf {
    hand.file("left")
}

// What a stop left in the tree, kept for [`edited`]: the first since the work was applied, so an edit no green covers yet is not taken
// for the stop's own. Nothing where the stop put the work back.
pub(super) fn leave(hand: &Hand) -> Result<(), String> {
    let at = left_at(hand);
    if !hand.files.is_dir() || at.exists() {
        return Ok(());
    }
    let left = if hand.named.bring {
        BROUGHT.to_owned()
    } else {
        kept_work::snapshot(&hand.tree)?
    };
    io(std::fs::write(at, left))
}

// The work applied anew: what an earlier stop left is no longer what stands.
pub(super) fn applied(hand: &Hand) {
    let _ = std::fs::remove_file(left_at(hand));
}

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
// Why the work may not go in where the tree's last kept check ended red and nothing has moved since; none where the script cannot say.
fn red(tree: &Path) -> Option<String> {
    let mut script = std::process::Command::new("bash");
    script.arg(karo_os::kept_build::script(tree, KEEPER));
    script.args(["--last", "0"]);
    let out = karo_os::spawn::output(script.current_dir(tree)).ok()?;
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let fields: Vec<&str> = said.trim_end().split('\t').collect();
    let [goals, exit, _, "stands", log, command] = fields[..] else {
        return None;
    };
    // `make decide` is kept there too, and its red says nothing of the work's checks
    (exit != "0" && goals.contains("-checks")).then(|| format!("hand-in: refused - nothing committed: this tree's last check, `{command}`, is red over exactly what it holds - mend what {log} names, run that check to its green, then this again\n"))
}

// Why a resume may not go on: the crates whose code was edited since the stop, with no green over them as they stand, or a check known to be
// red over what the tree holds.
pub(super) fn edited(hand: &Hand) -> Result<Option<String>, String> {
    let left = std::fs::read_to_string(left_at(hand)).unwrap_or_default();
    if left.is_empty() || script(&hand.tree, WRITER).is_none() {
        return Ok(None);
    }
    if left == BROUGHT {
        return refused(&hand.tree, None);
    }
    let now = kept_work::snapshot(&hand.tree)?;
    let changed = code(&hand.tree, &left, &now)?;
    let crates = owed(&hand.tree, &changed, &now, &greens(&hand.tree)?);
    if crates.is_empty() {
        return Ok(red(&hand.tree));
    }
    Ok(Some(untested(&crates)))
}

#[cfg(test)]
pub(super) mod tests;
