// The lane's lint head start. Most lint reds are clippy's own mechanical suggestions, which need no builder's judgment. So for a
// batch's one fix-up ([`super::owed`]) the lane runs `make lint-fix CRATE=<dir>` (the rustc crate's `lint/fix.rs`: every lint pass
// with clippy's `--fix`, then the format) over each crate of the attempt's red `lint` and `format` lines, one crate a call, in the
// lane's own tree, or in a side tree while a gate still holds that one ([`beside`]), and never in a pool tree, at the base the
// fix-up's ref holds. What the calls changed is kept as one commit on that base at
// `karo_queue::builder_queue::repairs::linted::KEPT<batch>`, one [`EVENT`] line names it, and the tree is put back at the base. The
// `owed` line and the brief name `git cherry-pick -n <sha>` as the builder's first step, so the builder is asked only for what is
// still red.
//
// Taken whole: the commit becomes the fix-up itself, and no builder is waited for, where all of this holds:
//
// - every call exited 0, which says that its crate now lints clean and is formatted, since `make lint-fix` lints each crate
//   strictly after its fixes;
// - no crate was left past [`CAP`];
// - every unit of the repair's entry is one of this attempt's red `lint` and `format` lines;
// - no builder can be at work yet: the attempt's end asks for the fix-up, or the runner holds its brief
//   (`dispatch::builder::deferred`);
// - and one of the three reasons below stands.
//
// The commit is then put at the batch's ref by compare-and-swap from the `fixup` line's base ([`super::REF`], which is what
// [`super::arrived`] reads), the [`EVENT`] line names the ref (`fixup`), no `owed` line is written and no builder started: the
// runner's next step takes it as the batch's next attempt. The cost is that the batch's one fix-up is spent on it (`Fix::spent`),
// so a red that its next gate still shows, in a crate built on a fixed one or in a test the fix broke, is placed and ejected where
// a builder would have mended it. Otherwise the commit stays a head start.
//
// The reasons, any one of which will do:
//
// - Every crate lies in the tooling ([`WHOLE`]).
// - The red is of format alone, and the fixes changed whitespace alone (`git diff -w --ignore-blank-lines` is empty), in any crate.
//   What the first pass asks of an engine edit - an owed claim, a placement change undeclared - reads a unit's code by its tokens
//   with whitespace collapsed (`codeid::rust_tokens`), so such a change moves none of it. A fix that moved a token, such as a
//   trailing comma or a reordered import, is not of this kind.
// - The landing's first pass is clear of the fixes. It is asked of them while they are uncommitted in the tree over the base
//   (`karo_gate_land_hand_in::lane_pass`), the pass the batch's next attempt opens with. It takes seconds of the lane's step, so it is
//   asked only where every other condition holds and neither reason above does. A pass that refuses, or that cannot be asked,
//   leaves the commit a head start.
//
// Nothing is made where no crate is red in lint or format, where the tree holds uncommitted tracked changes (the gate's own, never
// mixed into the head start), or where the fixes changed nothing. Each call's output is kept beside the attempt's file
// (`<attempt>.lint-fix`). A failing call is named on the [`EVENT`] line and the rest still run.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use karo_queue::builder_queue::repairs::linted::{EVENT, KEPT};

use crate::attribute::Red;
use crate::log;
use crate::run::seam::drive;
use crate::run::{git, in_tree, outcome, Lane};

mod step;

use step::{Desc, Do, End, Left, Outcome, Stand};

// The cap on crates a run (a GUESS knob): the red crates past it are left to the builder whole. Each crate is two or three clippy
// passes and a format in the small lane (0.08 to 0.66 GiB a pass alone, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-27/lint-memory/`), run
// one after another, so the cap bounds the lane's minutes and not its memory. Ten batches red in lint had 1 to 6 such crates, so 8
// leaves few out.
pub const CAP: usize = 8;
// The environment's word for [`CAP`], a count; unset or unread, [`CAP`].
pub const CAP_KNOB: &str = "KARO_LANE_LINT_CAP";

// The crates whose head start may be taken whole without asking the first pass (a GUESS knob): the tooling's, each a directory and
// every crate under it. An engine edit can owe a research claim or a review-gate declaration, which a fix-up builder's hand-in asks
// for and a commit the lane makes does not; such a row at the landing drops the commit, and the red comes back with the one fix-up
// spent. So for a crate outside these the first pass is asked (the module's doc).
pub const WHOLE: [&str; 2] = ["rust/gate", "rust/guard"];

// The red `lint` and `format` lines of an attempt: their crates, each once, in order, and their units.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lint {
    pub crates: Vec<String>,
    pub units: Vec<String>,
    // The units of `format` lines alone.
    pub formats: Vec<String>,
}

// `reds`' red `lint` and `format` lines ([`Lint`]).
#[must_use]
pub fn of(reds: &[Red]) -> Lint {
    let mut out = Lint::default();
    for r in reds.iter().filter(|r| !r.lint_crates().is_empty()) {
        out.units.push(r.unit.clone());
        if r.of_step("format") {
            out.formats.push(r.unit.clone());
        }
        for c in r.lint_crates() {
            if !out.crates.contains(c) {
                out.crates.push(c.clone());
            }
        }
    }
    out
}

// What the head start came to: the words its `owed` line adds ("" where none was made), or the commit taken whole as the fix-up's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Head {
    Words(String),
    Taken,
    // Made while its gate still runs, and whole, its take put off ([`beside`]).
    Held,
}

// The [`EVENT`] line's field of a head start [`Head::Held`], beside its `units`, the reds it answers whole.
pub const HELD: &str = "held";

// Whether `tree`'s tracked changes against HEAD are whitespace alone, blank lines too, so that none of them moves a token.
fn spaces_only(tree: &Path) -> bool {
    git(
        tree,
        &["diff", "--quiet", "-w", "--ignore-blank-lines", "HEAD"],
    )
    .0 == Some(0)
}

// `git` in `tree` with its index at `index`: true where it exited 0, with its stdout.
fn indexed(tree: &Path, index: &Path, args: &[&str]) -> (bool, String) {
    let mut c = Command::new("git");
    c.arg("-C")
        .arg(tree)
        .env("GIT_INDEX_FILE", index)
        .args(args);
    karo_gate_core::spawn::output(&mut c).map_or((false, String::new()), |o| {
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).trim().to_owned(),
        )
    })
}

// What `tree`'s tracked files hold beyond `base`, as one commit on it, made with a scratch index so that the tree's own is
// untouched. None where a step failed; that nothing changed is the decider's to say (read at [`step::Do::Read`]).
fn committed(tree: &Path, base: &str, message: &str) -> Option<String> {
    let at = git(tree, &["rev-parse", "--git-path", "karo-lint-fix.index"]).1;
    let index = tree.join(at.trim());
    let made =
        indexed(tree, &index, &["read-tree", base]).0 && indexed(tree, &index, &["add", "-u"]).0;
    let written = made
        .then(|| indexed(tree, &index, &["write-tree"]))
        .filter(|w| w.0);
    let _ = std::fs::remove_file(&index);
    let ident = [
        "-c",
        "user.name=karo lane",
        "-c",
        "user.email=lane@karo.invalid",
    ];
    let tree_id = written?.1;
    let args = [
        &ident[..],
        &["commit-tree", &tree_id, "-p", base, "-m", message],
    ]
    .concat();
    let (code, sha, _) = git(tree, &args);
    (code == Some(0)).then(|| sha.trim().to_owned())
}

// Makes the head start (the module's doc) for fix-up `r` of batch `id`, over `lint`'s crates of its attempt `attempt` in the lane's
// `tree`, `free` where no builder of it can be at work. Returns the words its `owed` line adds, "" where none was made, or
// [`Head::Taken`] where the commit was taken whole as the fix-up's.
//
// # Errors
//
// The [`EVENT`] line that could not be written.
pub fn start(
    l: &Lane,
    (id, r): (&str, &str),
    (tree, lint): (&Path, &Lint),
    attempt: &str,
    free: bool,
) -> Result<Head, String> {
    make(l, (id, r), (tree, lint), attempt, (free, true))
}

// [`start`]'s work. Where `take` is false, a commit it would take whole is held ([`Head::Held`], [`beside`]) and the ref not moved.
// The decider ([`step::next`]) gives the order, [`Making::act`] makes the calls.
fn make(
    l: &Lane,
    (id, r): (&str, &str),
    (tree, lint): (&Path, &Lint),
    attempt: &str,
    (free, take): (bool, bool),
) -> Result<Head, String> {
    let said = |args: &[&str]| git(tree, args).1.trim().to_owned();
    let desc = Desc {
        batch: id.to_owned(),
        repair: r.to_owned(),
        dirty: !said(&["status", "--porcelain", "--untracked-files=no"]).is_empty(),
        base: said(&["rev-parse", "HEAD"]),
        lint: lint.clone(),
        cap: cap(l),
        free,
        take,
    };
    let mut making = Making {
        l,
        desc: &desc,
        tree,
        log: format!("{attempt}.lint-fix"),
        said: String::new(),
    };
    let made = drive(&desc, step::next, |a| Ok(making.act(a)))?;
    let Some(made) = made else {
        return Ok(Head::Words(String::new()));
    };
    l.append(EVENT, &step::fields(&desc, &made))?;
    Ok(came(&desc, &made))
}

// The cap on crates a run: the environment's [`CAP_KNOB`] where it reads as a count, else [`CAP`].
fn cap(l: &Lane) -> usize {
    let named = (l.env)(CAP_KNOB).and_then(|v| v.parse().ok());
    named.unwrap_or(CAP)
}

// What the head start `made` over `desc` came to, by its end.
fn came(desc: &Desc, made: &step::Made) -> Head {
    match made.end {
        End::Pick => Head::Words(step::words(desc, made)),
        End::Taken => Head::Taken,
        End::Held => Head::Held,
    }
}

// What the actor acts on: the tree fixed, and each call's output so far, kept at `log`.
struct Making<'a> {
    l: &'a Lane<'a>,
    desc: &'a Desc,
    tree: &'a Path,
    log: String,
    said: String,
}

impl Making<'_> {
    // Makes one call and returns its outcome. It holds no `if` over the repository's state: every choice is the decider's, so that
    // the order can be tested without git or `make`.
    fn act(&mut self, a: Do) -> Outcome {
        let (l, tree, base) = (self.l, self.tree, &self.desc.base);
        let id = &self.desc.batch;
        let entry = || super::entry_of(l, &self.desc.repair);
        match a {
            Do::Fix(c) => {
                let arg = format!("CRATE={c}");
                let mut run = in_tree(tree, &["--no-print-directory", "lint-fix", &arg], &[]);
                let fix = || outcome(karo_os::spawn::output(&mut run));
                let red = |(code, out, err): &(i32, String, String)| {
                    (*code != 0).then(|| format!("{out}{err}"))
                };
                let (code, out, err) = crate::drive::once_more(tree, fix, red);
                let _ = writeln!(self.said, "== make lint-fix {arg}: exit {code}\n{out}{err}");
                let _ = std::fs::write(&self.log, &self.said);
                Outcome::Fixed(c, code == 0)
            }
            Do::Read => {
                let at = format!("{}{id}", super::REF);
                let lines = log::read(l.common);
                let here = |x: &Value| x["base"] == base.as_str() && x["ref"] == at;
                Outcome::Read(Left {
                    changed: git(tree, &["diff", "--quiet", "HEAD"]).0 != Some(0),
                    spaces: spaces_only(tree),
                    units: super::units_of(&entry()),
                    asked: super::asked(&lines, id).is_some_and(here),
                })
            }
            Do::Pass(message) => {
                let entry = entry();
                let feature = entry["feature"].as_str().unwrap_or_default();
                let refused = karo_gate_land_hand_in::lane_pass(tree, base, feature, &message);
                Outcome::Passed(refused.is_empty())
            }
            Do::Commit(message) => {
                let made = committed(tree, base, &message);
                let _ = git(tree, &["reset", "-q", "--hard", base]);
                // one its ref would not keep is none: its builder is told to pick it from there
                let at = format!("{KEPT}{id}");
                let kept = |sha: &String| git(l.common, &["update-ref", &at, sha]).0 == Some(0);
                Outcome::Committed(made.filter(kept))
            }
            // compare-and-swap from the `fixup` line's base, as the hand-in's own step does it (`hand_in/fixup.rs`)
            Do::Take(sha) => Outcome::Took(put(l.common, id, (base, &sha))),
        }
    }
}

// Batch `id`'s ref moved from `base` onto `sha` by compare-and-swap: whether it moved.
fn put(common: &Path, id: &str, (base, sha): (&str, &str)) -> bool {
    let at = format!("{}{id}", super::REF);
    git(common, &["update-ref", &at, sha, base]).0 == Some(0)
}

// The side tree's name, beside the lane's tree. Its build directory is keyed by the name (`TARGET` in `karo-gate.sh`), and the
// scratch sweep keeps that directory (its `BUILT_INTO`), so a later head start builds warm though the tree is made anew each time.
pub const SIDE: &str = "land-head";

// Makes the head start beside a gate that still runs. That gate holds the lane's tree to its end, and a gate beside the owed tier
// review makes no head start at its end, so without this a lint or format red there would always start a builder. At the early owed
// line the head start is made in a tree of its own - [`SIDE`], a detached worktree at the batch's ref beside `tree`, removed after
// - by [`start`]'s rules, with `free` whether the runner dispatches builders, since then none is at work yet.
//
// One it would take whole is [`Head::Held`] instead, since the gate's later reds are still to come. For a gate beside the review it
// is taken at the poll, once the gate and the review's reply are in and the repair still holds no other red ([`held`]), and else is
// the builder's head start. For any other gate the attempt's end makes it again in the lane's tree, by [`start`]. It runs while the
// stream reads the gate; the gate goes on meanwhile, and its later reds are read once this returns. Where the worktree cannot be
// made there is no head start ("").
//
// # Errors
//
// [`start`]'s.
pub fn beside(
    l: &Lane,
    (id, r): (&str, &str),
    (tree, lint): (&Path, &Lint),
    attempt: &str,
    free: bool,
) -> Result<Head, String> {
    let side = tree.with_file_name(SIDE);
    let at = side.to_string_lossy().into_owned();
    let gone = |t: &Path| {
        let _ = git(t, &["worktree", "remove", "--force", &at]);
        let _ = std::fs::remove_dir_all(&side);
        let _ = git(t, &["worktree", "prune"]);
    };
    gone(tree);
    let name = format!("{}{id}", super::REF);
    // no red crate (a cover red first), or no tree: no head start
    let made = !lint.crates.is_empty()
        && git(tree, &["worktree", "add", "-q", "--detach", &at, &name]).0 == Some(0);
    let head = made.then(|| make(l, (id, r), (&side, lint), attempt, (free, false)));
    gone(tree);
    head.unwrap_or(Ok(Head::Words(String::new())))
}

// Takes a held head start ([`beside`]) for open batch `b`'s early fix-up. True while it stands: every unit of its repair is among
// the reds it answers whole, and the gate that owed it has not ended or the review's reply is not yet recorded. Once both are in it
// is put at the batch's ref by compare-and-swap from its base and named on an [`EVENT`] line (`fixup`), as [`start`] takes one
// whole, and that is true as well. False where there is none, where a later red or a red reply joined the repair, or where the ref
// moved: the runner then briefs its builder, with the head start as its first pick.
//
// # Errors
//
// The [`EVENT`] line that could not be written.
pub fn held(l: &Lane, b: &log::Batch) -> Result<bool, String> {
    let lines = log::read(l.common);
    let reviewing = super::super::snapshot_base::waits(l.common, b);
    let units = |r: &str| super::units_of(&super::entry_of(l, r));
    let kept = match step::stand(&lines, &b.id, units, reviewing) {
        Stand::None => return Ok(false),
        Stand::Held => return Ok(true),
        Stand::Take(kept) => kept,
    };
    let of = |k: &str| kept[k].as_str().unwrap_or_default();
    if !put(l.common, &b.id, (of("base"), of("commit"))) {
        return Ok(false);
    }
    let at = format!("{}{}", super::REF, b.id);
    l.append(EVENT, &step::taken(kept, &at)).map(|()| true)
}

#[cfg(test)]
mod tests;
