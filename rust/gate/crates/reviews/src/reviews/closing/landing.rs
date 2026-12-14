//! A round-arbiter tooling fix that lands WITH its task (feature 451 T182).
//!
//! WHY: a fix built in Rust inside the very task being landed could not be settled (observed 2026-11-23, 451 T177 and
//! `ask:guard-wordings-sleep-and-slot`): `make arbiter-fix-done` wants its test on main; `LAND=` goes through `make land-tooling`, which
//! rightly refuses `rust/` (it skips the full gate); and the task's own `make land` was refused by [`super::fix_hold`] until the fix was
//! settled. So `make arbiter-fix-done ... LANDING=<task>` records the fix as PENDING here - its files and test committed in the clone,
//! no done row written - and the landing of that task ([`fix_hold_landing`] at its first pass, [`settle_landing`] before its ticks)
//! writes the done row into its own tick commit: fix and tick reach main in one push, or neither does ([`Settled::undo`], and a failed
//! push's revert). The rows go in BEFORE the ticks because the closing check at a feature's last tick reads the open fixes too.
//!
//! The pending entries live in the clone's git directory (`arbiter-fix-landing.json`), never in the tree: they are the clone's
//! landing's, and the done row that ends them is what main reads.
//!
//! AN ENTRY A HAND-IN WROTE IS TIED TO THAT HAND-IN (461 T151; `make builder-done ... ARBITER_FIX=`, 461 T144): it names the pool
//! `tree` whose hand-in asked it, then the `commit` that hand-in ended in, and only a landing that carries that work reads it
//! ([`carries`]). WHY: T144 wrote the entry before the hand-in's first pass and kept it across a refusal, tied to the task alone,
//! so a builder that gave the form and never handed in (its tree released) left an entry the task's LATER landing - another
//! builder's work - would settle with the first builder's note and test, a done row for work that never landed (T144's plan
//! review, 2026-11-28). An entry's four states, each with what ends it:
//!
//! | the entry names | it is | a landing carries it | ended by |
//! |---|---|---|---|
//! | neither | one written before 461 T151 (none stood when it landed) | always, as before | its landing's push |
//! | `tree` | a hand-in not yet ended | only one rooted at that tree: the hand-in's own first pass, and its rerun | [`kept`] (to `commit`), or [`released`], which DROPS it |
//! | `commit` | a hand-in ended in that commit, or `make arbiter-fix-done LANDING=`'s (451 T182), naming the commit a tier holds the fix in - its own, the newest at HEAD that touched its files or test, or where staging holds that only as `make file-staged`'s copy, the copy (477 T172) - or re-pointed to that copy by the filing that makes it, where `LANDING=` ran first ([`refiled`], 477 T173) | where the landing's HEAD holds the commit (the callers' [`Held`]) | its landing's push |
//! | both | that commit's work applied in a tree handed out to build on it ([`built_on`]) | at that tree, or where the commit is held | [`kept`] (to the new commit), or [`released`] (the `tree` alone goes) |

#[cfg(test)]
mod tests;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_shared::checks;
use l7r_shared::speckit::marks::same_tree;
use serde_json::{Map, Value};

use super::super::gm_review::name;
use super::{hold_made, open_fixes};

/// The pending entries' file, under the clone's git directory.
pub const PENDING: &str = "arbiter-fix-landing.json";

#[expect(
    clippy::needless_pass_by_value,
    reason = "`map_err` hands the error by value"
)]
fn io(e: std::io::Error) -> String {
    format!("{PENDING}: {e}")
}

fn text(e: &Value, k: &str) -> String {
    e.get(k).and_then(Value::as_str).unwrap_or("").to_owned()
}

fn file(root: &Path) -> PathBuf {
    checks::common_dir(root).join(PENDING)
}

/// Every pending entry, oldest first; a file missing or not a JSON list reads as none.
#[must_use]
pub fn pending(root: &Path) -> Vec<Value> {
    std::fs::read_to_string(file(root))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

fn save(root: &Path, entries: &[Value]) -> Result<(), String> {
    let path = file(root);
    if entries.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(e)),
            _ => Ok(()),
        };
    }
    std::fs::write(&path, Value::Array(entries.to_vec()).to_string() + "\n").map_err(io)
}

/// `entry` kept pending, in place of any entry for its trigger.
///
/// # Errors
/// The file cannot be written.
pub fn add(root: &Path, entry: Value) -> Result<(), String> {
    let trigger = text(&entry, "trigger");
    let mut all = pending(root);
    all.retain(|e| text(e, "trigger") != trigger);
    all.push(entry);
    save(root, &all)
}

/// Does the rev named (the second word: `HEAD`, or [`MAIN`]) of the landing's tree (its root, the first word) hold the commit named
/// (the third) - the one rule of "carried", the author's time and the subject, which a cherry-pick keeps
/// (`l7r_gate_task::builder_done::holds_at`, which each caller hands in)? `task` builds on this crate, so the rule cannot be asked
/// from here, and a second copy of it would drift.
pub type Held<'a> = &'a dyn Fn(&Path, &str, &str) -> bool;

/// The rev whose holding an entry's commit settles it whatever the landing ticks (477 T518, [`on_main`]).
pub const MAIN: &str = "origin/main";

/// Does a landing rooted at `root` carry the work `e` was written for (461 T151, the module's table)? An entry naming neither a
/// tree nor a commit was written before 461 T151 and is carried as it always was.
fn carries(e: &Value, root: &Path, held: Held) -> bool {
    let (tree, commit) = (text(e, "tree"), text(e, "commit"));
    (tree.is_empty() && commit.is_empty())
        || (!tree.is_empty() && same_tree(Path::new(&tree), root))
        || (!commit.is_empty() && held(root, "HEAD", &commit))
}

/// Has the commit `e` names reached main - does [`MAIN`] hold it by the landing's one rule (477 T518)? WHY: a fix pending on a task
/// was settled only by a landing that ticks that task, and each task's tick was refused for the fixes pending on the others - in
/// lane-469 (2026-12-14) 477 T476, T480 and T500 reached main with their ticks refused, so four fixes stayed open and refused every
/// tick of 477 until settled by hand. The fix's change on main is the fix landed, whatever its tick.
fn on_main(e: &Value, root: &Path, held: Held) -> bool {
    let commit = text(e, "commit");
    !commit.is_empty() && held(root, MAIN, &commit)
}

/// One task a landing ticks: its feature's directory name and its plain id (468 T167).
pub type Ticked = (String, String);

/// `tasks` of the feature whose directory is `d`, each qualified by the directory's name.
#[must_use]
pub fn of(d: &Path, tasks: &[String]) -> Vec<Ticked> {
    let feature = name(d);
    tasks.iter().map(|t| (feature.clone(), t.clone())).collect()
}

/// The pending entries that land with the feature named `feature` in a landing rooted at `root` that carries their work
/// ([`carries`]), `tasks` the landing's tasks of EVERY feature: an entry pending on one of them whose feature is `feature`, or whose
/// home is (468 T167). WHY THE HOME: a fix made in one feature's task for another feature's ruling (464 T156 for 463's) is open in
/// its home's log, so the home's hold refused every tick of the home - in the very batch that carried the fix, which then could not
/// land (ask:468-tick-guard-deadlock: lane-170 and lane-171 landed nothing, 63.2 min, four ejection repairs).
///
/// AN ENTRY WHOSE TASK IS TICKED IN `root` IS CARRIED BY ANY LANDING THERE (477 T204, [`ticked_here`]): the box is the record that
/// its work landed, whatever commit the entry names. AND ONE WHOSE COMMIT MAIN HOLDS (477 T518, [`on_main`]): its change landed,
/// whatever task the landing ticks.
fn landing<'a>(
    all: &'a [Value],
    feature: &str,
    tasks: &[Ticked],
    (root, held): (&Path, Held),
) -> Vec<&'a Value> {
    all.iter()
        .filter(|e| feature == text(e, "feature") || feature == text(e, "home"))
        .filter(|e| {
            let on = (text(e, "feature"), text(e, "task"));
            (tasks.contains(&on) && carries(e, root, held))
                || ticked_here(e, root)
                || on_main(e, root, held)
        })
        .collect()
}

/// Is the task `e` is pending on ticked in `root`'s own tree - its feature's tasks.md and archive as they stand (477 T204)? WHY:
/// after 477 T198 a lane landing ticks nothing, and the promotion onto develop ticks only the hand-ins it moves; 477 T187 was ticked
/// by hand (its box [x] in the clone's tasks-done.md alone, develop and staging still open), so its fix `ask:r376-t24-unrevertable`
/// stayed pending and refused every tick of 484 (T33, 2026-12-08). The tick is recorded here, so here is where it is read.
fn ticked_here(e: &Value, root: &Path) -> bool {
    use l7r_shared::speckit::tasks::{all_text, archived};
    let (feature, task) = (text(e, "feature"), text(e, "task"));
    !feature.is_empty()
        && !task.is_empty()
        && all_text(&root.join("specs").join(feature)).is_ok_and(|t| archived(&t, &task))
}

/// The entries `gone` names, taken out of the file; those taken.
fn drop_where(root: &Path, gone: &dyn Fn(&Value) -> bool) -> Result<Vec<Value>, String> {
    let (out, all): (Vec<Value>, Vec<Value>) = pending(root).into_iter().partition(gone);
    if !out.is_empty() {
        save(root, &all)?;
    }
    Ok(out)
}

/// Each entry `of` names changed by `to`, the file written where one was.
fn change(
    root: &Path,
    of: &dyn Fn(&Value) -> bool,
    to: &dyn Fn(&mut Map<String, Value>),
) -> Result<(), String> {
    let mut all = pending(root);
    let before = all.clone();
    all.iter_mut()
        .filter(|e| of(e))
        .filter_map(Value::as_object_mut)
        .for_each(to);
    if all == before {
        return Ok(());
    }
    save(root, &all)
}

/// The one line each dropped entry is said in.
fn dropped(out: &[Value], why: &str) -> String {
    out.iter().fold(String::new(), |mut said, e| {
        let _ = writeln!(said, "arbiter-fix: {} is no longer pending on {} {} - {why}; the hand-in that carries the fix names it again (ARBITER_FIX=, NOTE=, TEST=)", text(e, "trigger"), text(e, "feature"), text(e, "task"));
        said
    })
}

fn in_tree(e: &Value, tree: &Path) -> bool {
    same_tree(Path::new(&text(e, "tree")), tree)
}

/// A HAND-IN ENDED (461 T151; `builder_done`'s `Found::kept`, before it releases the tree): each entry of `tree` now names
/// `commit`, the hand-in's, and no tree - so the landing that holds that commit settles it, and no other. ANOTHER HAND-IN OF THE
/// TASK SUPERSEDES AN UNENDED ONE: an entry another tree's hand-in wrote and never ended, on a task `same` says is this hand-in's
/// (asked the entry's feature and task), is dropped, a line each returned.
///
/// # Errors
/// The file cannot be written.
pub fn kept(
    root: &Path,
    tree: &Path,
    commit: &str,
    same: &dyn Fn(&str, &str) -> bool,
) -> Result<String, String> {
    let unended = |e: &Value| !text(e, "tree").is_empty() && text(e, "commit").is_empty();
    let out = drop_where(root, &|e| {
        unended(e) && !in_tree(e, tree) && same(&text(e, "feature"), &text(e, "task"))
    })?;
    change(root, &|e| in_tree(e, tree), &|o| {
        o.remove("tree");
        o.insert("commit".to_owned(), Value::from(commit));
    })?;
    let why = format!(
        "{} hands the task in, and the hand-in that asked it in another tree never ended",
        tree.display()
    );
    Ok(dropped(&out, &why))
}

/// A TREE HANDED OUT TO BUILD ON `commit` (461 T09's `builds-on`; 461 T151): the commit's work stands in `tree` uncommitted, and
/// the tree's own hand-in will commit it again - so each entry naming `commit` names `tree` too, and that hand-in's first pass
/// reads it there.
///
/// # Errors
/// The file cannot be written.
pub fn built_on(root: &Path, tree: &Path, commit: &str) -> Result<(), String> {
    let at = tree.to_string_lossy().into_owned();
    change(root, &|e| text(e, "commit") == commit, &|o| {
        o.insert("tree".to_owned(), Value::from(at.as_str()));
    })
}

/// A POOL TREE'S HOLD ENDED (461 T151; `make builder-tree-release`, a builder's `make builder-done` or `make land`'s release): an
/// entry its hand-in wrote and never ended is DROPPED, a line each returned - that work was never committed, and no landing may settle it;
/// an entry whose commit stands keeps the commit and names the tree no longer.
///
/// # Errors
/// The file cannot be written.
pub fn released(root: &Path, tree: &Path) -> Result<String, String> {
    let out = drop_where(root, &|e| in_tree(e, tree) && text(e, "commit").is_empty())?;
    change(root, &|e| in_tree(e, tree), &|o| {
        o.remove("tree");
    })?;
    let why = format!(
        "{} was released with the hand-in that asked it never ended",
        tree.display()
    );
    Ok(dropped(&out, &why))
}

/// A FIX FILED AS A COPY (477 T173, finding f382): `make file-staged` held a directory back, so `staging` took `copy`, a commit of
/// its own, in place of the clone's work - each entry whose `commit` `unfiled` says is that work (the clone's HEAD or under it, and
/// not on `staging`) names `copy` from now, a line each returned. WHY: `make arbiter-fix-done LANDING=` run before the filing (one
/// stopped, or a fix committed by hand) names the clone's own commit, which no tier holds by the landing's one rule ([`Held`]), and
/// the tick it pends on was refused again (ask:t11-held-by-open-fix).
///
/// # Errors
/// The file cannot be written.
pub fn refiled(root: &Path, unfiled: &dyn Fn(&str) -> bool, copy: &str) -> Result<String, String> {
    let moved: Vec<Value> = pending(root)
        .into_iter()
        .filter(|e| !text(e, "commit").is_empty() && text(e, "commit") != copy)
        .filter(|e| unfiled(&text(e, "commit")))
        .collect();
    change(root, &|e| moved.contains(e), &|o| {
        o.insert("commit".to_owned(), Value::from(copy));
    })?;
    Ok(moved.iter().fold(String::new(), |mut said, e| {
        let short = |s: &str| s.chars().take(10).collect::<String>();
        let _ = writeln!(said, "arbiter-fix: {}, pending on {} {} (LANDING=), now names {}, the commit staging holds its fix in, in place of the clone's own {}, which no tier holds", text(e, "trigger"), text(e, "feature"), text(e, "task"), short(copy), short(&text(e, "commit")));
        said
    }))
}

/// [`super::fix_hold`] of `d`, the fixes pending on one of `tasks` (the landing's, of every feature: [`landing`]) left out: the
/// landing, rooted at `root`, carries them ([`carries`], `held` its HEAD's answer).
#[must_use]
pub fn fix_hold_landing(d: &Path, root: &Path, tasks: &[Ticked], held: Held) -> String {
    let (fixes, all) = uncarried(d, root, tasks, held);
    // A FIX MADE AND PENDING ON A TASK THIS LANDING DOES NOT TICK (477 T196) is named with that task and its commit, and asked made
    // by no one: lane-327 refused 484's ticks with "make it" for a fix 477 T187 had made, pending on f90e39e56b
    let made = |t: &str| {
        all.iter().find(|e| text(e, "trigger") == t).map(|e| {
            let commit: String = text(e, "commit").chars().take(10).collect();
            let at = if commit.is_empty() { String::new() } else { format!(" ({commit})") };
            format!("made, pending on {} {}{at}: settled by the landing that ticks that task - this tick waits for the batch that carries it", text(e, "feature"), text(e, "task"))
        })
    };
    hold_made(&fixes, &made)
}

/// The open fixes of `d` a landing rooted at `root` ticking `tasks` does not carry, and every pending entry.
fn uncarried(
    d: &Path,
    root: &Path,
    tasks: &[Ticked],
    held: Held,
) -> (Vec<(String, String)>, Vec<Value>) {
    let all = pending(root);
    let carried: Vec<String> = landing(&all, &name(d), tasks, (root, held))
        .iter()
        .map(|e| text(e, "trigger"))
        .collect();
    let fixes = open_fixes(d)
        .into_iter()
        .filter(|(t, _)| !carried.contains(t))
        .collect();
    (fixes, all)
}

/// THE PENDING ENTRIES A LANDING WAITS ON (477 T196): each fix open in `d` that a landing rooted at `root` ticking `tasks` does not
/// carry, made and pending on another task - so `d`'s ticks would be refused ([`fix_hold_landing`]) until a landing carrying that task
/// settles it. The lane's snapshot batch holds such a feature's changes out before its gate, for the batch that carries the fix
/// (lane-327, 2026-12-08: 3.5 minutes run to refuse 484 T25-T27 and T29). A fix open and not yet made is none of these.
#[must_use]
pub fn waiting(d: &Path, root: &Path, tasks: &[Ticked], held: Held) -> Vec<Value> {
    let (fixes, all) = uncarried(d, root, tasks, held);
    fixes
        .iter()
        .filter_map(|(t, _)| all.iter().find(|e| text(e, "trigger") == *t).cloned())
        .collect()
}

/// What [`settle_landing`] wrote: every trigger the landing carries (`triggers`, forgotten once it pushes), the (trigger, task) of each
/// done row written, and each log written with its content before.
pub struct Settled {
    pub triggers: Vec<String>,
    pub rows: Vec<(String, String)>,
    pub homes: Vec<(PathBuf, Vec<u8>)>,
    /// Each row written to the CLONE's log of a home the landing's tree lacks ([`held_homes`], 477 T254): its trigger, the log and
    /// the log's content before - never added to the tick commit, whose tree has no such path.
    pub in_clone: Vec<(String, PathBuf, Vec<u8>)>,
}

impl Settled {
    /// Every log put back as it was: the landing did not push. The clone's, the last written first, so each ends as it began.
    ///
    /// # Errors
    /// A log cannot be written.
    pub fn undo(&self) -> Result<(), String> {
        let clone = self.in_clone.iter().rev().map(|(_, p, b)| (p, b));
        for (path, before) in self.homes.iter().map(|(p, b)| (p, b)).chain(clone) {
            std::fs::write(path, before).map_err(io)?;
        }
        Ok(())
    }

    /// The landing's line for its rows, "" for none.
    #[must_use]
    pub fn said(&self) -> String {
        self.rows.iter().fold(String::new(), |mut out, (t, task)| {
            let tail = format!("(the round arbiter's tooling fix, landed with {task})");
            let _ = match self.in_clone.iter().find(|(c, _, _)| c == t) {
                Some((_, log, _)) => {
                    let home = log.parent().map(name).unwrap_or_default();
                    writeln!(out, "land: {t} settled in {}, the clone's ({home} held back from staging): its next commit and make file-staged carry the row {tail}", log.display())
                }
                None => writeln!(out, "land: {t} settled in the tick commit {tail}"),
            };
            out
        })
    }
}

/// The done row of each fix pending on one of `tasks` (the landing's, of every feature) for feature `d` ([`landing`]: its own, or
/// one whose home it is) whose work this landing carries ([`carries`]), appended to its home's `arbiter.jsonl` where it is still
/// open there - so a fix two groups of one landing carry gets ONE row, from whichever group settles first, and one settled
/// meanwhile by hand is only forgotten.
///
/// # Errors
/// A log cannot be written.
pub fn settle_landing(
    root: &Path,
    d: &Path,
    tasks: &[Ticked],
    when: &str,
    held: Held,
) -> Result<Settled, String> {
    let feature = name(d);
    let all = pending(root);
    let mut out = Settled {
        triggers: Vec::new(),
        rows: Vec::new(),
        homes: Vec::new(),
        in_clone: Vec::new(),
    };
    for e in landing(&all, &feature, tasks, (root, held)) {
        row_of(root, e, (when, "landed"), &mut out)?;
    }
    Ok(out)
}

/// THE CLONE'S FEATURE DIRECTORIES `root`'s TREE LACKS (477 T254): a feature `make file-staged` held back stands in the clone (the
/// coordinator's tree) alone, so a pool or lane tree at `staging`'s tip has none of it - none where `root` is the clone. WHY: 484
/// was held back, closed and owing `ask:report-over-size-bar`'s open fix, so the ruling's row was the clone's alone; 477 T245's
/// hand-in in a pool tree was refused "no open tooling fix in 477", and a landing whose tree lacks the home forgot the entry with no
/// done row - the fix open for good, and 484 held back for it. Its readers: the arbiter's `fix_home`, after the tree's own
/// directories, and [`row_of`], which writes the done row to the clone's log ([`Settled::in_clone`]).
#[must_use]
pub fn held_homes(root: &Path) -> Vec<PathBuf> {
    let clone = l7r_shared::layout::Layout::of(root)
        .map(|l| l.coordinator())
        .filter(|c| !same_tree(c, root));
    let mut out: Vec<PathBuf> = clone
        .and_then(|c| std::fs::read_dir(c.join("specs")).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|d| d.is_dir() && !root.join("specs").join(name(d)).exists())
        .collect();
    out.sort();
    out
}

/// `e`'s trigger added to `out`, and its done row - its note ending `(<how> with <feature> <task>)` - appended to its home's
/// `arbiter.jsonl` where the fix is still open there, the log's content before kept once.
fn row_of(
    root: &Path,
    e: &Value,
    (when, how): (&str, &str),
    out: &mut Settled,
) -> Result<(), String> {
    let (trigger, task, of) = (text(e, "trigger"), text(e, "task"), text(e, "feature"));
    out.triggers.push(trigger.clone());
    let named = text(e, "home");
    let held = held_homes(root).into_iter().find(|d| name(d) == named);
    let home = held
        .clone()
        .unwrap_or_else(|| root.join("specs").join(&named));
    if !open_fixes(&home).iter().any(|(t, _)| *t == trigger) {
        return Ok(());
    }
    let log = home.join("arbiter.jsonl");
    let before = std::fs::read(&log).map_err(io)?;
    if held.is_some() {
        out.in_clone
            .push((trigger.clone(), log.clone(), before.clone()));
    } else if !out.homes.iter().any(|(p, _)| *p == log) {
        out.homes.push((log.clone(), before.clone()));
    }
    let mut row = Map::new();
    row.insert("fix_of".to_owned(), Value::from(trigger.as_str()));
    row.insert("status".to_owned(), Value::from("done"));
    let note = format!("{} ({how} with {of} {task})", text(e, "note"));
    row.insert("note".to_owned(), Value::from(note));
    row.insert("test".to_owned(), Value::from(text(e, "test")));
    row.insert("utc".to_owned(), Value::from(when));
    let mut bytes = before;
    if bytes.last().is_some_and(|b| *b != b'\n') {
        bytes.push(b'\n');
    }
    bytes.extend(Value::Object(row).to_string().into_bytes());
    bytes.push(b'\n');
    std::fs::write(&log, bytes).map_err(io)?;
    out.rows.push((trigger, task));
    Ok(())
}

/// A HAND TICK SETTLES EVERY FIX PENDING ON A TASK TICKED IN ITS TREE (477 T204; the round arbiter's ruling on
/// ask:ticks-blocked-pending-fix, 2026-12-08): each pending entry whose task is ticked in `root` ([`ticked_here`]), of any feature,
/// gets its done row in its home's log where the fix is still open there, and is forgotten; a line each returned. `make tick` asks it
/// before its refusals, so a fix whose task was ticked by hand holds no later tick, and after its own write, so the task's own tick
/// settles the fix pending on it. Rows and ticks both stand in the tree for its filing, as the tick's box does; a landing's tick
/// commit settles its own through [`settle_landing`] instead. An entry whose fix its home already holds settled - a stale one - is
/// forgotten with no row. AND EVERY ONE WHOSE COMMIT MAIN HOLDS (477 T518, [`on_main`], `held` the landing's rule), its task ticked
/// or not, its note `(landed with ...)`.
///
/// # Errors
/// A log or the pending file cannot be written; rows written before it stand, and their entries stay pending, each written once.
pub fn settle_ticked(root: &Path, when: &str, held: Held) -> Result<String, String> {
    let mut out = Settled {
        triggers: Vec::new(),
        rows: Vec::new(),
        homes: Vec::new(),
        in_clone: Vec::new(),
    };
    let all = pending(root);
    let ticked: Vec<(&Value, bool)> = all
        .iter()
        .filter_map(|e| {
            let here = ticked_here(e, root);
            (here || on_main(e, root, held)).then_some((e, here))
        })
        .collect();
    for (e, here) in &ticked {
        let how = if *here { "ticked" } else { "landed" };
        row_of(root, e, (when, how), &mut out)?;
    }
    if ticked.is_empty() {
        return Ok(String::new());
    }
    forget(root, &out.triggers)?;
    Ok(ticked.iter().fold(String::new(), |mut said, (e, here)| {
        let (t, of, task) = (text(e, "trigger"), text(e, "feature"), text(e, "task"));
        let row = out.rows.iter().any(|(r, _)| *r == t);
        let what = if row {
            format!(
                "its done row written to specs/{}/arbiter.jsonl",
                text(e, "home")
            )
        } else {
            "its home already held it settled".to_owned()
        };
        let why = if *here {
            "is ticked here".to_owned()
        } else {
            let commit: String = text(e, "commit").chars().take(10).collect();
            format!("reached {MAIN} ({commit})")
        };
        let _ = writeln!(
            said,
            "arbiter-fix: {t} settled - {of} {task} {why} ({what})"
        );
        said
    }))
}

/// `triggers` no longer pending: their landing pushed.
///
/// # Errors
/// The file cannot be written.
pub fn forget(root: &Path, triggers: &[String]) -> Result<(), String> {
    let mut all = pending(root);
    all.retain(|e| !triggers.contains(&text(e, "trigger")));
    save(root, &all)
}
