//! THE LANE'S LINT HEAD START (feature 468 T73; proposed in 464 T145, the escalation-check of 2026-12-02 against the GM's 462
//! request.md lines 93 and 108: builders do not lint). Every develop-to-main batch from lane-84 to lane-93 went red on lint at attempt
//! 1, and each cost a fix-up builder 30 to 75 minutes, most of it clippy's own mechanical suggestions. So once the attempt has ended
//! and the batch's one fix-up is asked ([`super::owed`]), the lane runs `make lint-fix CRATE=<dir>` (the rustc crate's
//! `lint/fix.rs`: every lint pass with clippy's `--fix`, then the format) over each crate of the attempt's red `lint` and `format`
//! lines, ONE CRATE A CALL, in the batch's own tree - the lane's, never a pool tree - at the base the fix-up's ref holds. What they
//! changed is kept as ONE commit on that base at `l7r_shared::builder_queue::repairs::linted::KEPT<batch>`, one [`EVENT`] line
//! names it, the tree is put back at the base, and the `owed` line and the brief (`make builder-brief KIND=fixup`, 468 T60's head
//! start line) name `git cherry-pick -n <sha>` as the builder's first step: the builder is asked only for what is still red.
//!
//! TAKEN WHOLE (468 T93): `make lint-fix` lints each crate strictly after its fixes (the rustc crate's `lint/fix.rs`), so a call's
//! exit 0 says that crate now lints clean and is formatted. Where every call so exited, no crate was left past [`CAP`], every crate
//! lies in the tooling ([`WHOLE`]), every unit of the repair's entry is one of this attempt's red `lint` and `format` lines, and no
//! builder can be at work yet (the attempt's end asks the fix-up, or the runner holds its brief, `dispatch::builder::deferred`), the
//! commit IS the fix-up's: it is put at the batch's ref by compare-and-swap from the `fixup` line's base ([`super::REF`], exactly
//! what [`super::arrived`] reads), the [`EVENT`] line names the ref (`fixup`), and no `owed` line is written and no builder started -
//! the runner's next step takes it as the batch's next attempt. WHY: lane-84 to lane-93 each went red on lint at attempt 1, and a
//! batch clippy fixed whole still waited for a builder who picked the commit, saw the crates green and handed in. THE COST: the
//! batch's ONE fix-up is spent on it (`Fix::spent`), so a red its next gate still shows - a crate built on a fixed one, a test the
//! fix broke - is read by today's rules (placed, ejected) where a builder would have mended it; the strict lint narrows that to
//! what the fixed crates' own lint cannot see. Else the commit stays a head start, as before.
//!
//! A FORMAT RED ALONE, IN ANY CRATE (468 T207; benefit GUESS: lint or format named in 8 of 10 fix-ups of 2026-12-05, a fix-up's
//! wait a median 11.1 minutes): where every unit of the repair's entry is one of this attempt's red `format` lines and the fixes
//! changed whitespace alone (`git diff -w --ignore-blank-lines` empty), the commit is taken whole as above in an engine crate too.
//! WHY that is safe where [`WHOLE`]'s engine worry is not met: what the first pass asks of an engine edit - an owed claim, a
//! placement change undeclared - reads a unit's code by its tokens, whitespace collapsed (`codeid::rust_tokens`), so a change of
//! whitespace alone moves none of them; a fix that moved a token (a trailing comma, an import reordered) stays a head start.
//!
//! AN ENGINE CRATE'S RED, THE FIRST PASS ASKED (468 T209): where neither of those holds - a crate outside [`WHOLE`] whose fixes
//! moved tokens - the landing's first pass is asked of the fixes, still uncommitted in the tree over the base, as a fix-up builder's
//! hand-in asks it (`l7r_gate_land::land::hand_in_lane_pass`: the delta-wide part, the claims, review, plan and entry gates and the
//! push's table, the tree's own tools, the commit's message told as its pending one); clear, the commit is taken whole as above. WHY:
//! what [`WHOLE`] kept out was an engine edit's owed claim or undeclared placement change, which that pass is what asks; a builder
//! who picked the commit would hand in the same fixes past the same pass. A pass that refuses (an owed claim, a declaration the
//! lane's message cannot give) or cannot be asked leaves it a head start. THE COST: the pass's gates in the lane's step, seconds,
//! asked only where every other condition of taking it whole already holds.
//!
//! Nothing is made where no crate is red in lint or format, where the tree holds uncommitted tracked changes (the gate's own, never
//! mixed into the head start), or where the fixes changed nothing; each call's output is kept beside the attempt's file
//! (`<attempt>.lint-fix`). A failing call is named on the [`EVENT`] line and the rest still run.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde_json::json;

use l7r_shared::builder_queue::repairs::linted::{EVENT, KEPT};

use crate::attribute::Red;
use crate::log;
use crate::runner::run::{git, in_tree, short, Lane};

/// THE CAP ON CRATES A RUN (a GUESS knob, 468 T73): the red crates past it are left to the builder whole. Each crate is two or three
/// clippy passes and a format in the small lane (0.08-0.66 GiB a pass alone, `docs/records/measurements/2026-11-27/lint-memory/`), run one
/// after another, so the cap bounds the lane's minutes, not its memory; lane-84 to lane-93 were red in 1 to 6 crates. What would
/// move it: a batch red in more crates than this, or a run whose minutes hold the lane up.
pub(in crate::runner::run) const CAP: usize = 8;
/// The environment's word for [`CAP`], a count; unset or unread, [`CAP`].
pub(in crate::runner::run) const CAP_KNOB: &str = "L7R_LANE_LINT_CAP";

/// THE CRATES WHOSE HEAD START MAY BE TAKEN WHOLE (a GUESS knob, 468 T93): the tooling's, each a directory and every crate under it.
/// WHY not the engine's: an engine edit owes what the fix-up builder's hand-in asks its first pass for (an owed research claim, a
/// review-gate declaration; `land/hand_in/fixup.rs`, step 3), which a commit the lane makes never asks - such a row at the landing
/// drops the commit and the red comes back with the one fix-up spent. Of the lane log's red `lint` lines to 2026-12-02, all but
/// `rust/mode_a`'s 4 were the tooling's. Since 468 T209 a crate outside it is taken whole too where the first pass is clear of the
/// fixes (the module's doc); the tooling's are taken without asking it.
pub(in crate::runner::run) const WHOLE: [&str; 2] = ["rust/gate", "rust/guard"];

/// The red `lint` and `format` lines of an attempt (468 T73, T93): their crates, each once, in order, and their units.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::runner::run) struct Lint {
    pub crates: Vec<String>,
    pub units: Vec<String>,
    /// The units of `format` lines alone (468 T207).
    pub formats: Vec<String>,
}

/// `reds`' red `lint` and `format` lines ([`Lint`]).
pub(in crate::runner::run) fn of(reds: &[Red]) -> Lint {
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

/// What the head start came to: the words its `owed` line adds ("" where none was made), or the commit taken whole as the fix-up's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::runner::run) enum Head {
    Words(String),
    Taken,
    /// Made beside the review and whole, its take held for the gate's end and the review's reply ([`beside`], [`held`]).
    Held,
}

/// The [`EVENT`] line's field of a head start [`Head::Held`], beside its `units`, the reds it answers whole.
pub(in crate::runner::run) const HELD: &str = "held";

/// Whether crate `dir` lies in the tooling ([`WHOLE`]).
fn tooling(dir: &str) -> bool {
    WHOLE.iter().any(|w| {
        dir.strip_prefix(w)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// Why a head start is taken whole (the module's doc): every crate the tooling's (468 T93), or a format red alone fixed by
/// whitespace alone in any crate (468 T207).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whole {
    Tooling,
    Spaces,
    Passed,
}

/// Whether fix-up `r` of batch `id` may take its head start over `now` whole (the module's doc, TAKEN WHOLE), `free` saying no
/// builder can be at work, `base` the head start's base and `spaces` that its fixes changed whitespace alone: its entry's every unit
/// among `lint`'s, every crate the tooling's - or every unit a `format` line's and `spaces`, or the landing's first pass of the fixes
/// uncommitted in `tree` clear, `message` the commit's (468 T209) - and the batch's `fixup` line at that base and its ref.
fn whole_ok(
    l: &Lane,
    (id, r): (&str, &str),
    (tree, lint, message): (&Path, &Lint, &str),
    now: &[String],
    (free, base, spaces): (bool, &str, bool),
) -> Option<Whole> {
    let entry = super::entry_of(l, r);
    let units: Vec<&str> = entry["units"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .collect();
    let lines = log::read(l.common);
    let asked = super::asked(&lines, id);
    let ok = free
        && !now.is_empty()
        && !units.is_empty()
        && units.iter().all(|u| lint.units.iter().any(|x| x == u))
        && asked.is_some_and(|a| a["base"] == base && a["ref"] == format!("{}{id}", super::REF));
    if !ok {
        None
    } else if now.iter().all(|c| tooling(c)) {
        Some(Whole::Tooling)
    } else if spaces && units.iter().all(|u| lint.formats.iter().any(|x| x == u)) {
        Some(Whole::Spaces)
    } else {
        let feature = entry["feature"].as_str().unwrap_or_default();
        l7r_gate_land::land::hand_in_lane_pass(tree, base, feature, message)
            .is_empty()
            .then_some(Whole::Passed)
    }
}

/// Whether `tree`'s tracked changes against HEAD are whitespace alone, blank lines too (468 T207): none of them moves a token.
fn spaces_only(tree: &Path) -> bool {
    git(
        tree,
        &["diff", "--quiet", "-w", "--ignore-blank-lines", "HEAD"],
    )
    .0 == Some(0)
}

/// `git` in `tree` with its index at `index`: true where it exited 0, with its stdout.
fn indexed(tree: &Path, index: &Path, args: &[&str]) -> (bool, String) {
    let mut c = Command::new("git");
    c.arg("-C")
        .arg(tree)
        .env("GIT_INDEX_FILE", index)
        .args(args);
    l7r_gate_core::spawn::output(&mut c).map_or((false, String::new()), |o| {
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).trim().to_owned(),
        )
    })
}

/// What `tree`'s tracked files hold beyond `base`, as one commit on it (a scratch index, so the tree's own is untouched); none where
/// nothing changed or a step failed.
fn committed(tree: &Path, base: &str, message: &str) -> Option<String> {
    if git(tree, &["diff", "--quiet", "HEAD"]).0 == Some(0) {
        return None;
    }
    let at = git(tree, &["rev-parse", "--git-path", "l7r-lint-fix.index"]).1;
    let index = tree.join(at.trim());
    let made =
        indexed(tree, &index, &["read-tree", base]).0 && indexed(tree, &index, &["add", "-u"]).0;
    let written = made
        .then(|| indexed(tree, &index, &["write-tree"]))
        .filter(|w| w.0);
    let _ = std::fs::remove_file(&index);
    let ident = [
        "-c",
        "user.name=l7r lane",
        "-c",
        "user.email=lane@l7r.invalid",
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

/// THE HEAD START (the module's doc) for fix-up `r` of batch `id`, over `lint`'s crates of its attempt `attempt` in the lane's `tree`,
/// `free` where no builder of it can be at work: the words its `owed` line adds, "" where none was made, or [`Head::Taken`] where
/// the commit was taken whole as the fix-up's (TAKEN WHOLE).
///
/// # Errors
///
/// The [`EVENT`] line that could not be written.
pub(in crate::runner::run) fn start(
    l: &Lane,
    (id, r): (&str, &str),
    (tree, lint): (&Path, &Lint),
    attempt: &str,
    free: bool,
) -> Result<Head, String> {
    make(l, (id, r), (tree, lint), attempt, (free, true))
}

/// [`start`]'s work, `take` false holding a commit it would take whole ([`Head::Held`], [`beside`]) in place of moving the ref.
fn make(
    l: &Lane,
    (id, r): (&str, &str),
    (tree, lint): (&Path, &Lint),
    attempt: &str,
    (free, take): (bool, bool),
) -> Result<Head, String> {
    let none = Ok(Head::Words(String::new()));
    let red = &lint.crates;
    let dirty = !git(tree, &["status", "--porcelain", "--untracked-files=no"])
        .1
        .trim()
        .is_empty();
    if red.is_empty() || dirty {
        return none;
    }
    let base = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    let cap = (l.env)(CAP_KNOB)
        .and_then(|v| v.parse().ok())
        .unwrap_or(CAP);
    let (now, left) = red.split_at(red.len().min(cap));
    let (mut said, mut failed) = (String::new(), Vec::new());
    for c in now {
        let crate_arg = format!("CRATE={c}");
        let out = in_tree(tree, &["--no-print-directory", "lint-fix", &crate_arg], &[])
            .output()
            .ok();
        let code = out.as_ref().and_then(|o| o.status.code()).unwrap_or(-1);
        let both = out
            .map(|o| [o.stdout, o.stderr].concat())
            .unwrap_or_default();
        let text = String::from_utf8_lossy(&both);
        let _ = writeln!(said, "== make lint-fix {crate_arg}: exit {code}\n{text}");
        if code != 0 {
            failed.push(c.clone());
        }
    }
    let _ = std::fs::write(format!("{attempt}.lint-fix"), said);
    let spaces = spaces_only(tree);
    let mut message = format!(
        "lane: clippy --fix and format of {} - the head start of fix-up {r} (batch {id}, 468 T73)",
        now.join(" ")
    );
    let how = (failed.is_empty() && left.is_empty())
        .then(|| {
            whole_ok(
                l,
                (id, r),
                (tree, lint, &message),
                now,
                (free, &base, spaces),
            )
        })
        .flatten();
    let whole = how.is_some();
    match how {
        Some(Whole::Tooling) => message.push_str(", taken whole as the fix-up (468 T93): every crate lints clean after it\n\nGUARD_EDIT_OK: 468 T93 - clippy's machine fixes and the format alone, made by the lane"),
        Some(Whole::Spaces) => message.push_str(", taken whole as the fix-up (468 T207): a format red alone, its fix whitespace alone\n\nGUARD_EDIT_OK: 468 T207 - the format alone, whitespace alone, made by the lane"),
        Some(Whole::Passed) => message.push_str(", taken whole as the fix-up (468 T209): the landing's first pass asks nothing of it\n\nGUARD_EDIT_OK: 468 T209 - clippy's machine fixes and the format alone, made by the lane, the first pass clear"),
        None => {}
    }
    let made = committed(tree, &base, &message);
    let _ = git(tree, &["reset", "-q", "--hard", &base]);
    let Some(sha) = made else {
        return none;
    };
    let name = format!("{KEPT}{id}");
    let _ = git(l.common, &["update-ref", &name, &sha]);
    // taken whole: the batch's ref moved from the `fixup` line's base onto the commit, compare-and-swap (`hand_in/fixup.rs`, step 5)
    let at = format!("{}{id}", super::REF);
    let taken = whole && take && git(l.common, &["update-ref", &at, &sha, &base]).0 == Some(0);
    let mut fields = json!({"repair": r, "batch": id, "commit": sha, "base": base, "crates": now, "failed": failed, "left": left});
    if taken {
        fields["fixup"] = json!(at);
    }
    let held = whole && !take;
    if held {
        fields[HELD] = json!(true);
        fields["units"] = json!(lint.units);
    }
    l.append(EVENT, &fields)?;
    if taken {
        return Ok(Head::Taken);
    }
    if held {
        return Ok(Head::Held);
    }
    let rest = if left.is_empty() {
        String::new()
    } else {
        format!(", {} crate(s) past its cap left whole", left.len())
    };
    Ok(Head::Words(format!(
        "; the lane's clippy --fix and format of {} crate(s) committed at {} ({name}{rest}): its builder takes it first - git cherry-pick -n {sha} - and mends only what is still red",
        now.len(),
        short(&sha)
    )))
}

/// The side tree's name, beside the lane's tree (468 T207, f262): its own build directory is keyed by it (`l7r-gate.sh`'s
/// `TARGET`), so a later head start beside a review builds warm though the tree is made anew each time - once the scratch sweep keeps
/// that directory (its `BUILT_INTO`, 468 T243: until then it read it dead with its tree gone and removed it, and the next head start
/// built `l7r-gate` from nothing, 405 of lane-220's r264's 476 s).
pub(in crate::runner::run) const SIDE: &str = "land-head";

/// THE HEAD START BESIDE THE REVIEW (468 T207, review finding f262 of lane-215): a gate beside the owed tier review holds the lane's
/// tree to its end, and that end makes no head start (468 T206), so until here a lint or format red there always started a builder:
/// of 66 fix-ups from 2026-12-02T14:00Z, 48 were for lint or format reds alone, all from a beside gate, and the lane's log held 0
/// `linted` lines. So at the early owed line the head start is made in a tree of its own - [`SIDE`], a detached worktree at the
/// batch's ref beside `tree`, removed after - by [`start`]'s rules, `free` since no builder is owed yet. One it would take whole is
/// [`Head::Held`] instead: the gate's later reds and the review's reply are still to come, so it is taken at the poll once both are
/// in and the repair still holds no other red ([`held`]), and else is the builder's head start. A DECISION: the head start runs in
/// the stream's reading (the gate goes on meanwhile; its later reds are read once it returns). Where the worktree cannot be made,
/// no head start ("").
///
/// # Errors
///
/// [`start`]'s.
pub(in crate::runner::run) fn beside(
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

/// THE HELD HEAD START TAKEN (468 T207, f262; [`beside`]): open batch `b`'s early fix-up whose head start is [`Head::Held`] - true
/// while it stands: its repair's every unit among the reds it answers whole, the gate that owed it not yet ended or the review's reply
/// not yet recorded; then put at the batch's ref by compare-and-swap from its base and named on an [`EVENT`] line (`fixup`), as
/// [`start`] takes one whole. False where there is none, a later red or a red reply joined the repair, or the ref moved: the
/// runner briefs its builder, the head start its first pick.
///
/// # Errors
///
/// The [`EVENT`] line that could not be written.
pub(in crate::runner::run) fn held(l: &Lane, b: &log::Batch) -> Result<bool, String> {
    let lines = log::read(l.common);
    let Some(early) = super::asked(&lines, &b.id).filter(|x| x[super::EARLY] == true) else {
        return Ok(false);
    };
    let r = early["repair"].as_str().unwrap_or_default();
    let kept = lines
        .iter()
        .rev()
        .find(|x| x["event"] == EVENT && x["repair"] == r)
        .filter(|x| x[HELD] == true);
    let Some(kept) = kept else {
        return Ok(false);
    };
    let strings = |v: &serde_json::Value| -> Vec<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    let whole = strings(&kept["units"]);
    if !strings(&super::entry_of(l, r)["units"])
        .iter()
        .all(|u| whole.contains(u))
    {
        return Ok(false);
    }
    if !super::unbriefed::ended(&lines, early) || super::super::snapshot::review::waits(l.common, b)
    {
        return Ok(true);
    }
    let at = format!("{}{}", super::REF, b.id);
    let sha = kept["commit"].as_str().unwrap_or_default();
    let base = kept["base"].as_str().unwrap_or_default();
    // the line as the held one, but for its hold, naming the ref it was taken at
    let mut fields: serde_json::Map<String, serde_json::Value> = kept
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, _)| !["utc", "event", HELD, "units"].contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    fields.insert("fixup".to_owned(), json!(at));
    let fields = serde_json::Value::Object(fields);
    Ok(
        git(l.common, &["update-ref", &at, sha, base]).0 == Some(0) && {
            l.append(EVENT, &fields)?;
            true
        },
    )
}
