// `karo-gate builder-tree layout move cutover` (`make layout-move STEP=cutover`) and `make layout-check STEP=cutover`'s list: the cutover
// from the session clone to the develop branch layout, run from the clone.
//
// [`grounds`] are its preconditions: the cutover has not run (the checkout's registry holds no coordinator's entry); the command runs
// from the session clone; the lane is held with no batch open and the correctness tier idle; the clone's trees are free and its own is
// clean; the new trees stand, the coordinator's clean; no ref it carries points elsewhere in the checkout; and every entry of the
// clone's git directory written since the migration's inventory is one the move knows to carry or to leave ([`unclassed`]). [`actions`]
// are what the move would do. The move refuses, nothing written, while any ground does not stand; else it goes in this order, steps 1 to
// 6 under the pool's lock of both common directories:
//
// 1. The refs: every ref under `refs/karo` and the branches `staging` and `develop` of the clone fetched into the main checkout at their
//    own names, with the clone's HEAD, by one `git fetch` without `+` (a non-fast-forward is refused, never forced), then each read back
//    equal. `main` is not carried: the checkout's is `origin`'s.
// 2. The common directory's state ([`ENTRIES`]), the lane's log first. Each file is copied and checked by rows and SHA-256. A merged one
//    is checked by the clone's rows it appended, read back where they were written, since a hook may append a row of its own after them;
//    rows a re-run finds there already are left as they stand. The name the old copy will take is checked free first, then the clone's
//    copy is renamed `<name>.moved-463` and its files made read-only; a namesake the checkout holds of a moved-in entry is renamed
//    `<name>.pre-463` and kept. A tree's own records go into the coordinator's own git directory. A cache, a lock and an entry nothing
//    reads any more are not named, so they stay with the clone - but the cache's settled ledger costs ([`SETTLED`]) are a record,
//    merged into the checkout's ([`settle_in`]).
// 3. The coordinator's tree checked out, detached, at the clone's HEAD.
// 4. The pages clone's HEAD (`<clone>-pages`) fetched without `+` under [`PAGES_REF`], where there is such a clone; the page sessions
//    work in the new layout's `pages` tree from here.
// 5. The registry of the main checkout naming the new trees, `.worktrees/coordinator`, `land` and `check` reserved: written after the
//    state and the coordinator's tree, since this entry switches the resolver to the new layout.
// 6. The old clone marked parked-pending: [`karo_text::layout::PARKED_PENDING`] in its common directory, which the guard reads to refuse
//    an edit there.
// 7. The locks let go, one `layout` line on the lane's log - the moved one, the checkout's.
//
// A step that fails stops the move there: what was done is said, the `layout` line names it, and the reply names the restore
// (`make layout-restore STEP=cutover`, `restore.rs`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_gate_review_ledger::reviews::ledger_passes::SETTLED;
use karo_lane::lane_hold;
use karo_lane::lane_log;
use karo_text::builder_pool::{self, Tree, CHECK, COORDINATOR, LANE};
use karo_text::layout::{tree_records, Layout, PARKED_PENDING};
use serde_json::{json, Map, Value};

use super::super::{lock, refused, Env, Pool};
use super::trees::{common_of, entry_of};
use super::{canonical, git_in, short, Ground, World, ROLES};
use crate::reply;

// The ref the pages clone's HEAD is kept under in the main checkout.
pub(crate) const PAGES_REF: &str = "refs/parked/pages-clone";
// The suffix a moved entry's old copy takes.
pub(crate) const MOVED: &str = ".moved-463";
// The suffix a namesake of the checkout's takes when the clone's entry is moved in.
pub(crate) const PRE: &str = ".pre-463";
// The correctness tier's runner's lock in the lane's directory (the lane crate's `runner::check::LOCK`, which this crate cannot name:
// the lane crate builds on it): held while the tier's runner lives, so a snapshot may be in flight.
const TIER_LOCK: &str = "check.lock";
// The branches carried beside `refs/karo`.
const BRANCHES: &[&str] = &["refs/heads/staging", "refs/heads/develop"];

// How an entry of the clone's git directory is carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rule {
    // Copied to its home ([`Cut::home`]), a namesake there renamed `<name>.pre-463`.
    MoveIn,
    // Append-only, merged: the clone's rows appended to its home's file of the same name, a file it lacks copied.
    Merge,
}

// The entries moved, in order, the lane's log first. An append-only entry that both sides hold is merged; every other is moved in. The
// per-tree records ([`tree_records`]) are appended in [`entries`]. Where each goes is never this list's word but [`Layout::home_of`]'s
// for the layout it moves into ([`Cut::home`]). `layout-pause`, the marker of the handouts' pause, is moved in so handouts from the new
// registry stay paused, and `make layout-unpause` in the coordinator's tree ends the pause and says its minutes.
const ENTRIES: &[(&str, Rule)] = &[
    ("karo-lane", Rule::MoveIn),
    // append-only, written on both sides - merged
    ("karo-events", Rule::Merge),
    ("tool-usage.jsonl", Rule::Merge),
    // append-only, the clone's live and the checkout's no longer written - merged, the clone's rows appended
    ("check-passes.jsonl", Rule::Merge),
    ("check-replies", Rule::Merge),
    ("karo-said", Rule::Merge),
    // append-only, the clone's only - moved in
    ("builder-pool.log", Rule::MoveIn),
    ("builder-pool-built.jsonl", Rule::MoveIn),
    ("karo-events-dispatches", Rule::MoveIn),
    ("karo-handoffs", Rule::MoveIn),
    ("karo-hooks-failed", Rule::MoveIn),
    ("karo-owed.jsonl", Rule::MoveIn),
    ("karo-promises.jsonl", Rule::MoveIn),
    ("karo-records", Rule::MoveIn),
    ("karo-reports", Rule::MoveIn),
    ("sync-done.log", Rule::MoveIn),
    ("task-starts.jsonl", Rule::MoveIn),
    ("tooling-state.log", Rule::MoveIn),
    ("dropped-dispatches.jsonl", Rule::MoveIn),
    ("karo-guard-permits.jsonl", Rule::MoveIn),
    ("land-cohort.log", Rule::MoveIn),
    ("land-fresh.log", Rule::MoveIn),
    ("land-tooling-steps.jsonl", Rule::MoveIn),
    ("land-tooling.jsonl", Rule::MoveIn),
    ("land-tooling.log", Rule::MoveIn),
    ("set-downs.jsonl", Rule::MoveIn),
    ("tool-build.log", Rule::MoveIn),
    ("verify-gate.log", Rule::MoveIn),
    // state, written by the clone, with a namesake - moved in, the checkout's renamed `<name>.pre-463`
    ("arbiter-owed.json", Rule::MoveIn),
    ("checkpoint-admitted", Rule::MoveIn),
    ("checks-open.json", Rule::MoveIn),
    ("escalation-state.json", Rule::MoveIn),
    ("gate-green-hooks", Rule::MoveIn),
    ("hooks-test", Rule::MoveIn),
    ("karo-agent-prompts", Rule::MoveIn),
    ("pairing-state.json", Rule::MoveIn),
    ("semantic-id-cache-2.json", Rule::MoveIn),
    ("finished-run.seen", Rule::MoveIn),
    ("gate-phases", Rule::MoveIn),
    ("gate-stats-start.json", Rule::MoveIn),
    ("pairing-key", Rule::MoveIn),
    // state, the clone's only - moved in
    ("arbiter-fix-landing.json", Rule::MoveIn),
    ("claims-in-flight", Rule::MoveIn),
    ("feature-clock.json", Rule::MoveIn),
    ("gate-green-browser", Rule::MoveIn),
    ("gate-green-karo", Rule::MoveIn),
    ("gate-green-page", Rule::MoveIn),
    ("glyph-clock.json", Rule::MoveIn),
    ("idle-listed", Rule::MoveIn),
    ("karo-builders-auto.json", Rule::MoveIn),
    ("karo-census", Rule::MoveIn),
    ("karo-coordinator-permit.json", Rule::MoveIn),
    ("karo-lists", Rule::MoveIn),
    ("push-gates", Rule::MoveIn),
    ("review-round", Rule::MoveIn),
    ("review-rounds.json", Rule::MoveIn),
    ("review-snapshot", Rule::MoveIn),
    ("rust-checks", Rule::MoveIn),
    ("sync-with-main.stamp", Rule::MoveIn),
    ("task-ids.txt", Rule::MoveIn),
    ("task-marks", Rule::MoveIn),
    ("tooling-state.git", Rule::MoveIn),
    ("work-budget-review", Rule::MoveIn),
    ("approach-owed.json", Rule::MoveIn),
    ("claims-page-blobs.json", Rule::MoveIn),
    ("closing-checks", Rule::MoveIn),
    ("gate-baseline", Rule::MoveIn),
    ("gate-failures", Rule::MoveIn),
    ("gate-preflight-red", Rule::MoveIn),
    ("gate-tree.json", Rule::MoveIn),
    ("last-gate", Rule::MoveIn),
    ("last-run-record", Rule::MoveIn),
    ("modal-batches.json", Rule::MoveIn),
    ("page-sessions", Rule::MoveIn),
    ("plan-index", Rule::MoveIn),
    ("plan-seen", Rule::MoveIn),
    ("quote-verbatim", Rule::MoveIn),
    ("record-checks", Rule::MoveIn),
    ("review-dispositions", Rule::MoveIn),
    ("review-trees", Rule::MoveIn),
    ("review-verdicts", Rule::MoveIn),
    ("rust-tests", Rule::MoveIn),
    ("layout-pause", Rule::MoveIn),
    // the spec-cycle agent's replies (`.claude/agents/spec-cycle.md`; a cycle in flight reads them back) and `static-run.sh`'s kept
    // failure logs, each the clone's only - moved in
    ("karo-spec-cycle", Rule::MoveIn),
    ("karo-static-failed", Rule::MoveIn),
];

// Every entry the move carries, in order: [`ENTRIES`], then each of [`tree_records`], moved in to [`Layout::home_of`]'s answer.
pub fn entries() -> Vec<(&'static str, Rule)> {
    let mut all = ENTRIES.to_vec();
    all.extend(tree_records().into_iter().map(|n| (n, Rule::MoveIn)));
    all
}

// The cutover's world: the clone (its tree), the main checkout's common directory, and the layout the state moves into - that directory
// with the coordinator's tree, before the registry names it ([`Layout::moving_in`]).
struct Cut {
    clone: PathBuf,
    dest: PathBuf,
    layout: Layout,
}

impl Cut {
    fn of(w: &World) -> Self {
        let dest = common_of(w);
        Self {
            clone: w.common.parent().unwrap_or(&w.common).to_path_buf(),
            layout: Layout::moving_in(&dest, &w.tree(COORDINATOR)),
            dest,
        }
    }

    fn coordinator(&self) -> PathBuf {
        self.layout.coordinator()
    }

    // Where the entry `name` goes: [`Layout::home_of`]'s answer for the layout it moves into, never a rule beside it.
    fn home(&self, name: &str) -> PathBuf {
        self.layout.home_of(name)
    }
}

// The refs the clone carries, each with its commit: every ref under `refs/karo` and the two branches, in `for-each-ref`'s order.
fn carried(w: &World) -> Vec<(String, String)> {
    let mut args = vec![
        "for-each-ref",
        "--format=%(refname) %(objectname)",
        "refs/karo",
    ];
    args.extend(BRANCHES);
    git_in(&w.common, &args)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(r, s)| (r.to_owned(), s.to_owned()))
        .collect()
}

// The commit `name` names in the checkout, if any.
fn at_checkout(w: &World, name: &str) -> Option<String> {
    w.git(&["rev-parse", "--verify", "-q", &format!("{name}^{{commit}}")])
        .map(|s| s.trim().to_owned())
}

// The pages clone, `<clone>-pages`, where the page sessions work in the old layout; None where no repository stands there.
fn pages_clone(w: &World) -> Option<PathBuf> {
    let at = Layout::from_common(&w.common).role_tree("pages");
    at.join(".git").exists().then_some(at)
}

// Whether the correctness tier's runner holds its lock: the file opened (never made) and the lock not to be had at once.
fn tier_running(common: &Path) -> bool {
    let path = common.join(karo_text::names::LANE_DIR).join(TIER_LOCK);
    std::fs::File::open(path).is_ok_and(|f| !karo_os::tool::flock(&f, "-n"))
}

// Every precondition of the cutover, in order (the module's doc).
pub(crate) fn grounds(w: &World) -> Vec<Ground> {
    let cut = Cut::of(w);
    let mut out = Vec::new();
    let dest = builder_pool::read_all(&cut.dest);
    out.push(match dest.iter().find(|t| t.coordinator()) {
        None => Ground::ok(format!(
            "the checkout's registry, {}, names no coordinator's tree: the cutover has not run",
            cut.dest.join(builder_pool::FILE).display()
        )),
        Some(c) => Ground::not(
            format!(
                "the checkout's registry names the coordinator's tree {}: the cutover has run",
                c.tree.display()
            ),
            "make layout-restore STEP=cutover (463 T119) undoes it before it runs again".to_owned(),
        ),
    });
    out.push(if canonical(&cut.dest) == canonical(&w.common) {
        Ground::not(
            format!(
                "this tree's common directory is the main checkout's ({})",
                cut.dest.display()
            ),
            "run it from the session clone, whose state it moves".to_owned(),
        )
    } else {
        Ground::ok(format!(
            "run from the session clone {}",
            cut.clone.display()
        ))
    });
    out.extend(lane_grounds(w, &cut));
    out.extend(tree_grounds(w, &cut));
    out.push(clash_ground(w));
    out.push(unclassed::ground(&w.common));
    out
}

// The lane's grounds: held, no batch open, the correctness tier idle.
fn lane_grounds(w: &World, cut: &Cut) -> Vec<Ground> {
    let mut out = Vec::new();
    // the lane's log is read where it stands: the clone's, or - a move stopped after carrying it - the checkout's
    let lane = if w.common.join(karo_text::names::LANE_DIR).exists() {
        w.common.clone()
    } else {
        cut.dest.clone()
    };
    out.push(match lane_hold::read(&lane) {
        Some(h) => Ground::ok(format!("the lane is held (by {}: {})", h.who, h.reason)),
        None => Ground::not(
            "the lane is not held".to_owned(),
            "make lane-hold REASON=\"the develop branch layout's cutover\"".to_owned(),
        ),
    });
    let open: Vec<String> = lane_log::batches(&lane_log::lines_of(&lane_log::write::path(&lane)))
        .into_iter()
        .filter(lane_log::Batch::open)
        .map(|b| format!("{} ({})", b.id, b.state))
        .collect();
    out.push(if open.is_empty() {
        Ground::ok("no batch of the lane is open".to_owned())
    } else {
        Ground::not(
            format!("the lane's batch {} is open", open.join(", ")),
            "let it land or stop first (make lane shows it); the hold ends the runner between batches".to_owned(),
        )
    });
    out.push(if tier_running(&lane) {
        Ground::not(
            "the correctness tier's runner holds its lock: a run may be in flight".to_owned(),
            "make lane-stop TIER=check (it ends after the snapshot in flight)".to_owned(),
        )
    } else {
        Ground::ok("the correctness tier has no run in flight".to_owned())
    });
    out
}

// The trees' grounds: the clone's registry free, the clone's own tree clean, the new trees standing and the coordinator's clean.
fn tree_grounds(w: &World, cut: &Cut) -> Vec<Ground> {
    let mut out = Vec::new();
    let held: Vec<String> = builder_pool::read_all(&w.common)
        .iter()
        .filter(|t| !t.free() && !t.reserved())
        .map(|t| format!("{} ({})", t.tree.display(), t.holder()))
        .collect();
    out.push(if held.is_empty() {
        Ground::ok("every tree of the clone's registry but the reserved ones is free".to_owned())
    } else {
        Ground::not(
            format!(
                "{} tree{} of the clone's registry held: {}",
                held.len(),
                if held.len() == 1 { "" } else { "s" },
                held.join("; ")
            ),
            "make layout-pause, then let each builder hand in (D7's drain)".to_owned(),
        )
    });
    let dirty = git_in(&cut.clone, &["status", "--porcelain"]);
    out.push(match dirty.as_deref().map(str::trim) {
        Some("") => Ground::ok(format!(
            "the clone's own tree {} is clean",
            cut.clone.display()
        )),
        Some(s) => Ground::not(
            format!(
                "the clone's own tree {} holds {} uncommitted path{} (git status --porcelain)",
                cut.clone.display(),
                s.lines().count(),
                if s.lines().count() == 1 { "" } else { "s" }
            ),
            "the coordinator files or commits first (or moves an untracked file aside)".to_owned(),
        ),
        None => Ground::not(
            format!(
                "git status could not read the clone's own tree {}",
                cut.clone.display()
            ),
            "run it from the session clone".to_owned(),
        ),
    });
    let trees = w.worktrees();
    let missing: Vec<&str> = ROLES
        .iter()
        .copied()
        .filter(|r| !w.made(r, &trees))
        .collect();
    let coordinator_dirty = missing.is_empty()
        && !matches!(git_in(&cut.coordinator(), &["status", "--porcelain"]), Some(s) if s.trim().is_empty());
    out.push(if !missing.is_empty() {
        Ground::not(
            format!(
                "step 7's trees do not all stand: missing {}",
                missing.join(", ")
            ),
            "make layout-move STEP=trees (step 7)".to_owned(),
        )
    } else if coordinator_dirty {
        Ground::not(
            format!(
                "the coordinator's tree {} is not clean",
                cut.coordinator().display()
            ),
            "it is checked out at the clone's HEAD: move its paths aside first".to_owned(),
        )
    } else {
        Ground::ok(format!(
            "step 7's {} trees stand under {}",
            ROLES.len(),
            w.checkout.join(super::WORKTREES).display()
        ))
    });
    out
}

// The refs' ground: none the cutover carries points elsewhere in the main checkout.
fn clash_ground(w: &World) -> Ground {
    let mut clash: Vec<String> = carried(w)
        .iter()
        .filter_map(|(r, sha)| {
            at_checkout(w, r)
                .filter(|have| have != sha)
                .map(|have| format!("{r} ({} here, {} in the clone)", short(&have), short(sha)))
        })
        .collect();
    if let Some(pages) = pages_clone(w) {
        let head = git_in(&pages, &["rev-parse", "HEAD"]).map(|h| h.trim().to_owned());
        if let Some(have) = at_checkout(w, PAGES_REF).filter(|have| head.as_ref() != Some(have)) {
            clash.push(format!(
                "{PAGES_REF} ({} here, not the pages clone's HEAD)",
                short(&have)
            ));
        }
    }
    if clash.is_empty() {
        Ground::ok(format!(
            "no ref the cutover carries points elsewhere in {}",
            w.checkout.display()
        ))
    } else {
        Ground::not(
            format!(
                "{} ref{} of the same name point{} elsewhere in {}: {}",
                clash.len(),
                if clash.len() == 1 { "" } else { "s" },
                if clash.len() == 1 { "s" } else { "" },
                w.checkout.display(),
                clash.join("; ")
            ),
            "find why and settle each by hand - the cutover fetches without `+` and never forces"
                .to_owned(),
        )
    }
}

// Every action the cutover would take, in order (the module's doc).
pub(crate) fn actions(w: &World) -> Vec<String> {
    let cut = Cut::of(w);
    let refs = carried(w);
    let head = git_in(&cut.clone, &["rev-parse", "HEAD"])
        .map_or("no commit".to_owned(), |s| short(s.trim()).to_owned());
    let mut out = vec![format!(
        "fetch into {}, without `+`, the clone's HEAD ({head}) and {} ref{}: {}",
        w.checkout.display(),
        refs.len(),
        if refs.len() == 1 { "" } else { "s" },
        refs.iter()
            .map(|(r, s)| format!("{r} {}", short(s)))
            .collect::<Vec<_>>()
            .join(", ")
    )];
    for (name, rule) in entries() {
        let src = w.common.join(name);
        if std::fs::symlink_metadata(&src).is_err() {
            continue;
        }
        let to = cut.home(name).join(name);
        let how = match rule {
            Rule::Merge => "merge the clone's rows onto",
            Rule::MoveIn if std::fs::symlink_metadata(&to).is_ok() => {
                "move in (its namesake renamed `.pre-463`)"
            }
            Rule::MoveIn => "move in",
        };
        out.push(format!("{how} {} - checked by rows and SHA-256, the clone's renamed `{name}{MOVED}`, read-only", to.display()));
    }
    if w.common.join(SETTLED).is_file() {
        out.push(format!(
            "merge the clone's settled ledger costs into {}, adding only the keys it lacks",
            cut.dest.join(SETTLED).display()
        ));
    }
    out.push(format!(
        "check out {} detached at the clone's HEAD ({head})",
        cut.coordinator().display()
    ));
    out.push(match pages_clone(w) {
        Some(p) => format!("fetch the pages clone {}'s HEAD into {PAGES_REF}, without `+`; the page sessions' role is {}'s", p.display(), w.tree("pages").display()),
        None => format!("no pages clone stands; the page sessions' role is {}'s", w.tree("pages").display()),
    });
    out.push(format!(
        "write {}: {} held by `coordinator`, {} by `lane`, {} by `check`",
        cut.dest.join(builder_pool::FILE).display(),
        w.tree(COORDINATOR).display(),
        w.tree("land").display(),
        w.tree("check").display()
    ));
    out.push(format!(
        "mark the clone parked-pending: {}",
        w.common.join(PARKED_PENDING).display()
    ));
    out.push(format!(
        "write a `layout` line on the moved lane's log, {}",
        lane_log::write::path(&cut.dest).display()
    ));
    out
}

// A file's rows (its newlines) and its SHA-256.
fn summed(body: &[u8]) -> (usize, String) {
    (
        body.split(|b| *b == b'\n').count() - 1,
        karo_base::sha256::hex(body),
    )
}

// `got`, the bytes read back from `d`, checked against `want` by rows and SHA-256: the error names both.
fn checked(d: &Path, got: &[u8], want: &[u8]) -> Result<(), String> {
    let (g, w) = (summed(got), summed(want));
    if g == w {
        return Ok(());
    }
    Err(format!(
        "{}: read back {} rows sha256 {}, wanted {} rows sha256 {}",
        d.display(),
        g.0,
        &g.1[..16],
        w.0,
        &w.1[..16]
    ))
}

// Each carried ref read back in the checkout (`at`) equal to its commit in the clone: the first that is not, named.
fn read_back(refs: &[(String, String)], at: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    for (r, sha) in refs {
        let have = at(r);
        if have.as_deref() != Some(sha) {
            return Err(format!(
                "{r} reads {} in the checkout after the fetch, not {}",
                have.as_deref().map_or("nothing", short),
                short(sha)
            ));
        }
    }
    Ok(())
}

// The files and links under `dir`, as relative paths, sorted; a path that is no directory is itself (an empty relative path).
fn under(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    if !std::fs::symlink_metadata(dir)?.is_dir() {
        return Ok(vec![PathBuf::new()]);
    }
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d)? {
            let p = e?.path();
            if std::fs::symlink_metadata(&p)?.is_dir() {
                stack.push(p);
            } else {
                out.push(p.strip_prefix(dir).unwrap_or(&p).to_path_buf());
            }
        }
    }
    out.sort();
    Ok(out)
}

// `base` joined with `rel`; `base` itself for an empty `rel`, since a join would end it in a slash.
fn at(base: &Path, rel: &Path) -> PathBuf {
    if rel.as_os_str().is_empty() {
        base.to_path_buf()
    } else {
        base.join(rel)
    }
}

// An I/O error said after `what` (a path, or the step that failed). Every I/O error of the move is said here, so the ones no test can
// cause are said by a line a test reaches.
fn io(what: &dyn std::fmt::Display) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{what}: {e}")
}

// The name `<path><suffix>`, refused where it is taken.
fn free(path: &Path, suffix: &str) -> Result<PathBuf, String> {
    let mut to = path.as_os_str().to_owned();
    to.push(suffix);
    let to = PathBuf::from(to);
    if std::fs::symlink_metadata(&to).is_ok() {
        return Err(format!(
            "{} stands already - it is not overwritten",
            to.display()
        ));
    }
    Ok(to)
}

// Whether `hay` holds `needle` (not empty) from the start of one of its lines.
fn at_line(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len())
        .enumerate()
        .any(|(i, w)| w == needle && (i == 0 || hay[i - 1] == b'\n'))
}

// The clone's rows `body` appended to the checkout's file `d` and read back where they were written: true. A row a hook appends after
// them is not this check's. Where `d` holds them already from a line's start (a re-run of a move stopped after its append) they are left
// as they stand, so each row is counted once: false.
fn merge(d: &Path, body: &[u8]) -> Result<bool, String> {
    let before = std::fs::read(d).map_err(io(&d.display()))?;
    if !body.is_empty() && at_line(&before, body) {
        return Ok(false);
    }
    let mut tail = Vec::new();
    if !before.is_empty() && !before.ends_with(b"\n") {
        tail.push(b'\n');
    }
    tail.extend_from_slice(body);
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(d)
        .map_err(io(&d.display()))?;
    std::io::Write::write_all(&mut f, &tail).map_err(io(&d.display()))?;
    // an appending write leaves the offset at its own end, wherever another writer's rows fell
    let end = usize::try_from(std::io::Seek::stream_position(&mut f).map_err(io(&d.display()))?)
        .unwrap_or(usize::MAX);
    let got = std::fs::read(d).map_err(io(&d.display()))?;
    let start = end.saturating_sub(tail.len());
    checked(d, got.get(start..end).unwrap_or_default(), &tail)?;
    Ok(true)
}

// `path` renamed `<path><suffix>`, refused where that name is taken.
fn aside(path: &Path, suffix: &str) -> Result<PathBuf, String> {
    let to = free(path, suffix)?;
    std::fs::rename(path, &to).map_err(io(&format!(
        "rename {} to {}",
        path.display(),
        to.display()
    )))?;
    Ok(to)
}

// Every file under `path` made read-only (its links and directories left).
fn read_only(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt as _;
    for rel in under(path).map_err(io(&path.display()))? {
        let f = at(path, &rel);
        let meta = std::fs::symlink_metadata(&f).map_err(io(&f.display()))?;
        if meta.is_file() {
            let mode = meta.permissions().mode() & !0o222;
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(mode))
                .map_err(io(&f.display()))?;
        }
    }
    Ok(())
}

// One entry carried from `src` to `dst` by `rule` and checked; its old copy renamed and made read-only. Its line, or the error.
fn carry(src: &Path, dst: &Path, rule: Rule) -> Result<String, String> {
    // the old copy's name free before anything is written, so a move never stops with rows appended and its source in place
    free(src, MOVED)?;
    let mut pre = None;
    if rule != Rule::Merge && std::fs::symlink_metadata(dst).is_ok() {
        pre = Some(aside(dst, PRE)?);
    }
    let (mut files, mut rows, mut kept_rows) = (0, 0, 0);
    for rel in under(src).map_err(io(&src.display()))? {
        let (s, d) = (at(src, &rel), at(dst, &rel));
        std::fs::create_dir_all(d.parent().unwrap_or(dst)).map_err(io(&d.display()))?;
        let meta = std::fs::symlink_metadata(&s).map_err(io(&s.display()))?;
        files += 1;
        if meta.file_type().is_symlink() {
            let link = std::fs::read_link(&s).map_err(io(&s.display()))?;
            std::os::unix::fs::symlink(&link, &d).map_err(io(&d.display()))?;
            continue;
        }
        let body = std::fs::read(&s).map_err(io(&s.display()))?;
        if rule == Rule::Merge && d.exists() {
            if !merge(&d, &body)? {
                kept_rows += summed(&body).0;
            }
        } else {
            std::fs::copy(&s, &d).map_err(io(&d.display()))?;
            checked(&d, &std::fs::read(&d).map_err(io(&d.display()))?, &body)?;
        }
        rows += summed(&body).0;
    }
    let old = aside(src, MOVED)?;
    read_only(&old)?;
    let how = if rule == Rule::Merge {
        "merged into"
    } else {
        "moved to"
    };
    let mut kept = pre
        .map(|p| format!(", its namesake kept as {}", p.display()))
        .unwrap_or_default();
    if kept_rows > 0 {
        _ = write!(
            kept,
            ", {kept_rows} of the rows there already from an earlier run and left as they stood"
        );
    }
    Ok(format!(
        "{} {how} {}: {files} file{}, {rows} rows, each checked by rows and SHA-256; the old copy {}, read-only{kept}",
        src.display(),
        dst.display(),
        if files == 1 { "" } else { "s" },
        old.display()
    ))
}

// A JSON object read from `path`, else why not.
fn object(path: &Path) -> Result<Map<String, Value>, String> {
    let text = std::fs::read_to_string(path).map_err(io(&path.display()))?;
    match serde_json::from_str(&text) {
        Ok(Value::Object(m)) => Ok(m),
        _ => Err(format!("{}: not a JSON object", path.display())),
    }
}

// The settled ledger costs merged. `karo-cache` stays with the clone as a cache, but its `ledger-settled.json` keeps the costs of passes
// whose transcripts are since pruned, which nothing can measure again: left behind, those passes read as owed and every landing is
// refused. Each key of the clone's `src` the checkout's `dst` lacks is added, none overwritten, the whole written to a temporary name and
// renamed over `dst`, since live sessions write it; the clone's copy is left. A line, or none where there is nothing to add.
fn settle_in(src: &Path, dst: &Path) -> Result<Option<String>, String> {
    if !src.is_file() {
        return Ok(None);
    }
    let theirs = object(src)?;
    let mut ours = if dst.exists() {
        object(dst)?
    } else {
        Map::new()
    };
    let before = ours.len();
    for (k, v) in theirs {
        ours.entry(k).or_insert(v);
    }
    let added = ours.len() - before;
    if added == 0 {
        return Ok(None);
    }
    std::fs::create_dir_all(dst.parent().unwrap_or(dst)).map_err(io(&dst.display()))?;
    let tmp = free(dst, ".cutover-tmp")?;
    std::fs::write(&tmp, Value::Object(ours).to_string()).map_err(io(&tmp.display()))?;
    std::fs::rename(&tmp, dst).map_err(io(&dst.display()))?;
    Ok(Some(format!(
        "merged the clone's settled ledger costs into {}: {added} key{} it lacked added, none overwritten",
        dst.display(),
        if added == 1 { "" } else { "s" }
    )))
}

// `git -C <dir> <args>` run to exit 0, else its error: git's stderr, or why it did not start.
fn git_ok(dir: &Path, args: &[&str]) -> Result<(), String> {
    let asked = format!("git {}", args.join(" "));
    let o = crate::unstarted(
        crate::git_out(dir, args),
        &format!("{asked}: did not start: "),
    )?;
    o.status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{asked}: {}", String::from_utf8_lossy(&o.stderr).trim()))
}

// The registry of the checkout with the coordinator's, the lane's and the correctness tier's trees reserved.
fn reserve(cut: &Cut, w: &World, now: &str) -> Result<(), String> {
    let mut trees = builder_pool::read_all(&cut.dest);
    for (role, holder) in [(COORDINATOR, COORDINATOR), ("land", LANE), ("check", CHECK)] {
        let at = w.tree(role);
        let entry = Tree {
            tree: at.clone(),
            feature: String::new(),
            tasks: vec![holder.to_owned()],
            since: now.to_owned(),
        };
        match trees
            .iter()
            .position(|t| entry_of(std::slice::from_ref(t), &at).is_some())
        {
            Some(i) => trees[i] = entry,
            None => trees.push(entry),
        }
    }
    builder_pool::write(&cut.dest, &trees)
}

// The steps of the move after its grounds stand (the module's doc); each done step's line pushed onto `done`, the first failure
// returned.
fn steps(w: &World, cut: &Cut, env: &Env, done: &mut Vec<String>) -> Result<(), String> {
    let head = git_in(&cut.clone, &["rev-parse", "HEAD"])
        .map(|s| s.trim().to_owned())
        .ok_or("the clone's HEAD names no commit")?;
    let refs = carried(w);
    let clone = cut.clone.to_string_lossy().into_owned();
    let specs: Vec<String> = refs.iter().map(|(r, _)| format!("{r}:{r}")).collect();
    let mut args = vec!["fetch", "-q", "--no-tags", clone.as_str(), "HEAD"];
    args.extend(specs.iter().map(String::as_str));
    git_ok(&w.checkout, &args)?;
    read_back(&refs, |r| at_checkout(w, r))?;
    done.push(format!(
        "carried the clone's HEAD and {} ref{}, each read back equal",
        refs.len(),
        if refs.len() == 1 { "" } else { "s" }
    ));
    for (name, rule) in entries() {
        let src = w.common.join(name);
        if std::fs::symlink_metadata(&src).is_ok() {
            done.push(carry(&src, &cut.home(name).join(name), rule)?);
        }
    }
    if let Some(line) = settle_in(&w.common.join(SETTLED), &cut.dest.join(SETTLED))? {
        done.push(line);
    }
    let coordinator = cut.coordinator().to_string_lossy().into_owned();
    git_ok(&cut.coordinator(), &["checkout", "-q", "--detach", &head])?;
    done.push(format!(
        "checked out {coordinator} detached at the clone's HEAD ({})",
        short(&head)
    ));
    if let Some(pages) = pages_clone(w) {
        let from = pages.to_string_lossy().into_owned();
        git_ok(
            &w.checkout,
            &[
                "fetch",
                "-q",
                "--no-tags",
                &from,
                &format!("HEAD:{PAGES_REF}"),
            ],
        )?;
        done.push(format!(
            "fetched the pages clone {from}'s HEAD into {PAGES_REF}"
        ));
    }
    reserve(cut, w, &env.now)?;
    done.push(format!(
        "named the trees in {} with `coordinator`, `lane` and `check` reserved",
        cut.dest.join(builder_pool::FILE).display()
    ));
    let marker = w.common.join(PARKED_PENDING);
    let text = json!({"since": env.now, "coordinator": cut.coordinator()}).to_string() + "\n";
    std::fs::write(&marker, text).map_err(io(&marker.display()))?;
    done.push(format!(
        "marked the clone parked-pending: {}",
        marker.display()
    ));
    Ok(())
}

pub fn r#move(p: &Pool, env: &Env) -> Reply {
    let w = World::of(p, env);
    let not: Vec<_> = grounds(&w)
        .into_iter()
        .filter_map(|g| g.fix.map(|f| (g.said, f)))
        .collect();
    if !not.is_empty() {
        let mut said = format!(
            "layout-move: refused - nothing written: step cutover (463 step 8) waits on {} precondition{} (make layout-check STEP=cutover lists them all):\n",
            not.len(),
            if not.len() == 1 { "" } else { "s" }
        );
        for (g, fix) in &not {
            let _ = writeln!(said, "  - {g} - {fix}");
        }
        return refused(said);
    }
    let cut = Cut::of(&w);
    let turns = (
        lock(&w.common, env.lock_tries),
        lock(&cut.dest, env.lock_tries),
    );
    let mut done = Vec::new();
    let failed = steps(&w, &cut, env, &mut done).err();
    drop(turns);
    let mut out = String::new();
    for d in &done {
        let _ = writeln!(out, "layout-move: {d}");
    }
    let line = json!({"verb": "move", "step": "cutover", "checkout": w.checkout, "clone": cut.clone, "done": done, "failed": failed});
    match lane_log::write::append(&cut.dest, &env.now, "layout", &line) {
        Ok(()) => {
            let _ = writeln!(
                out,
                "layout-move: a `layout` line written on the lane's log, {}",
                lane_log::write::path(&cut.dest).display()
            );
        }
        Err(e) => {
            let _ = writeln!(
                out,
                "layout-move: the `layout` line could NOT be written: {e}"
            );
        }
    }
    match failed {
        Some(f) => reply(
            out,
            format!("layout-move: STOPPED - {f}; what was done is named above and on the `layout` line - make layout-restore STEP=cutover (463 T119) undoes it, or fix the cause and run make layout-move STEP=cutover again\n"),
            1,
        ),
        None => reply(out, String::new(), 0),
    }
}

pub(super) mod restore;
mod unclassed;

#[cfg(test)]
mod tests;
