// A tooling fix's record: what is open, the settling of one, and the nit an accepted round's words ask for (from `hm_arbiter.py`, split from `arbiter.rs` at the file-scale bar).

use std::path::{Path, PathBuf};

use l7r_base::env::Rooted;
use l7r_check_rounds::checks;
use l7r_check_rounds::checks::arbiter as core;
use l7r_gate_core::spec_dir;
use serde_json::{json, Map, Value};

use super::{
    accept_answers, append_jsonl, gm_question, py_repr, py_str, text, utc_now, Stop, HOUR_TRIGGER,
};

// `open_fixes` and `fix_hold` moved to `reviews::closing` (feature 449 T127): the closing check reads them in process, and `reviews`
// cannot build on this crate; `arbiter.rs` re-exports them.
use l7r_gate_reviews::reviews::closing::{landing, open_fixes};

// `make arbiter-fix-done ... LANDING=<task> FILES="<the fix's files>" [F=<feature>]` (feature 451 T182): the fix lands with that task.
pub(super) struct Landing {
    pub task: String,
    pub feature: String,
    pub files: Vec<String>,
    // Asked by the task's own hand-in ([`pend_at_hand_in`], 461 T144): the fix's files and test stand in the builder's tree
    // uncommitted, and the hand-in's commit carries them.
    pub hand_in: bool,
}

// THE HAND-IN'S FORM OF `make arbiter-fix-done ... LANDING=` (461 T144; `make builder-done ... ARBITER_FIX=<trigger> NOTE= TEST=`):
// the fix `trigger`, built in the pool tree `root` inside `task` of `feature`, DONE by its row in its home's `arbiter.jsonl`,
// naming the task (486 T11, plan D8: [`pend_fix`]), written in the tree before the hand-in's first pass, which then holds no open
// fix, and committed with the work - so the fix is done where its hand-in is and open where it is not; a tree released with no
// commit takes the row with it. A rerun after a refused pass finds its row standing and writes none ([`done_here`]). `files` is
// the hand-in's own delta: nothing is asked committed, since the hand-in's commit holds the tree whole. WHY: a builder makes no
// commit by hand in a pool tree, so `LANDING=`, which wants the fix committed first, could not be answered there, and the hand-in's
// first pass refused the open fix - 461 T125 (2026-11-28) stood built and CLEAR until the session carried it by hand and landed it
// with `LAND_HERE_OK`.
//
// # Errors
// Each refusal of `fix done ... --landing` but the committed one, in its words: no such open fix, a short note, a test that is no
// test file, a task that is not open.
pub fn pend_at_hand_in(
    root: &Rooted,
    trigger: &str,
    (note, test): (&str, &str),
    (feature, task): (&str, &str),
    files: &[String],
) -> Result<(), String> {
    if done_here(root, trigger, (feature, task)) {
        return Ok(());
    }
    let landing = Landing {
        task: task.to_owned(),
        feature: feature.to_owned(),
        files: files.to_vec(),
        hand_in: true,
    };
    match settle_fix(root, trigger, "done", note, test, Some(&landing)) {
        Ok(_) => Ok(()),
        Err(Stop::Declined(why) | Stop::Refused(why)) => Err(why),
    }
}

// The feature directory whose log holds `trigger` open: the active feature, the one an hour trigger names, every feature of the
// tree, then the clone's that the tree lacks ([`landing::held_homes`], 477 T254) - a ruling whose feature `make file-staged` held
// back stands in the clone alone, and a pool tree at `staging`'s tip handing its fix in found none ("no open tooling fix in 477",
// `ask:report-over-size-bar`, its ruling in 484).
pub(super) fn fix_home(root: &Rooted, trigger: &str) -> Option<PathBuf> {
    let active = core::feature_dir_in(root, "", root.reader());
    let named = HOUR_TRIGGER
        .captures(trigger)
        .ok()
        .flatten()
        .map(|c| spec_dir::dir(root, &c[1]));
    let all = core::spec_dirs(root, "");
    [active, named]
        .into_iter()
        .flatten()
        .chain(all)
        .chain(landing::held_homes(root))
        .find(|d| d.is_dir() && open_fixes(d).iter().any(|(t, _)| t == trigger))
}

fn git_output(root: &Path, args: &[&str]) -> Option<String> {
    let done = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

// `hm_arbiter.committed_here`: committed at HEAD exactly as it stands in the tree.
fn committed_here(root: &Path, path: &str) -> bool {
    git_output(
        root,
        &["rev-parse", "-q", "--verify", &format!("HEAD:{path}")],
    )
    .is_some()
        && git_output(root, &["status", "--porcelain", "--", path])
            .is_some_and(|out| out.is_empty())
}

// `hm_arbiter.on_main`: on main (after a fetch) with the same content as at the clone's HEAD.
fn on_main(root: &Path, path: &str) -> bool {
    let _ = git_output(root, &["fetch", "-q", "origin"]);
    let here = git_output(
        root,
        &["rev-parse", "-q", "--verify", &format!("HEAD:{path}")],
    );
    here.is_some_and(|h| {
        !h.is_empty()
            && git_output(
                root,
                &[
                    "rev-parse",
                    "-q",
                    "--verify",
                    &format!("origin/main:{path}"),
                ],
            )
            .is_some_and(|m| m == h)
    })
}

// A test that proves a fix: a file under `tests/`, or a Rust crate's own tests under `rust/` - a `tests.rs` or a file in a `tests/`
// directory. WHY the second: feature 449 moved the tooling into Rust crates, each tested from its own `src/`, and deleted the Python
// tests (FR-001b), so the round arbiter's fix to `rust/gate/crates/claims/src/claims/ports.rs` had no `tests/` file to name
// (ask:449-T184-elongated-retired-2, observed 2026-11-18).
fn is_test_file(root: &Path, test: &str) -> bool {
    if test.is_empty() {
        return false;
    }
    let t = checks::resolved(&root.join(test));
    if !t.is_file() {
        return false;
    }
    let tests = checks::resolved(&root.join("tests"));
    let rust = checks::resolved(&root.join("rust"));
    let rust_test = t.ancestors().skip(1).any(|p| p == rust)
        && (t.file_name().is_some_and(|n| n == "tests.rs")
            || t.ancestors()
                .skip(1)
                .any(|p| p.file_name().is_some_and(|n| n == "tests")));
    t.ancestors().skip(1).any(|p| p == tests) || rust_test
}

// `hm_arbiter.settle_fix`: close an open tooling fix in the feature that holds it; a declined one becomes a question for the GM; one
// that lands with its task ([`Landing`]) is left pending for that landing ([`pend_fix`]).
pub(super) fn settle_fix(
    root: &Rooted,
    trigger: &str,
    status: &str,
    note: &str,
    test: &str,
    landing: Option<&Landing>,
) -> Result<Value, Stop> {
    let home = fix_home(root, trigger).or_else(|| core::feature_dir_in(root, "", root.reader()));
    let d =
        home.ok_or_else(|| Stop::Refused("no active feature (.tooling/feature.json)".to_owned()))?;
    let name = d
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let fix = open_fixes(&d)
        .into_iter()
        .find(|(t, _)| t == trigger)
        .map(|(_, f)| f)
        .ok_or_else(|| {
            Stop::Refused(format!(
                "{trigger} has no open tooling fix in {name} - `make tick` names the open ones"
            ))
        })?;
    if note.split_whitespace().count() < 2 || note.chars().count() < 8 {
        return Err(Stop::Refused(
            "the NOTE (or REASON) needs two words and eight characters - it is what the GM reads"
                .to_owned(),
        ));
    }
    if status == "done" && !is_test_file(root, test) {
        return Err(Stop::Refused(format!(
            "TEST={} is not a file under tests/ or a Rust crate's tests - a fix is done with the test that proves it",
            if test.is_empty() { "<none>" } else { test }
        )));
    }
    if let Some(l) = landing {
        return pend_fix(root, &d, trigger, (status, note, test), l);
    }
    if status == "done" {
        // ENGINE=1, which settled a fix committed here before it landed, gave way to LANDING= (451 T182): its done row was on main
        // before its code, and the task's landing was still refused until then
        if !on_main(root, test) {
            return Err(Stop::Refused(format!("{test} is not on main as it is here - land and settle it in one command: the same make arbiter-fix-done with LAND=\"<the fix's files>\" (it runs make land-tooling on them first); a fix in rust/, which land-tooling refuses, lands with its task: commit it and its test, then the same command with LANDING=<the task> FILES=\"<the fix's files>\" in place of LAND=")));
        }
    } else if status != "declined" {
        return Err(Stop::Refused("status is done or declined".to_owned()));
    }
    let when = utc_now();
    let mut row = Map::new();
    row.insert("fix_of".to_owned(), json!(trigger));
    row.insert("status".to_owned(), json!(status));
    row.insert("note".to_owned(), json!(note));
    if status == "done" {
        row.insert("test".to_owned(), json!(test));
    }
    row.insert("utc".to_owned(), json!(when));
    let value = Value::Object(row);
    append_jsonl(&d.join("arbiter.jsonl"), &value)?;
    if status == "declined" {
        gm_question(&d, &format!("Build this tooling fix the round arbiter asked for, which the session declined? The fix: {fix} Declined because: {note}"), trigger, &when)?;
    }
    Ok(value)
}

// The task `LANDING=` names and the feature it names it in: `<feature>:<task>` (477 T250) or `<task>` with `F=` (`named`), never
// two different features. Each is resolved to its directory before they are compared (477 T259, tier finding f422), so one feature
// named by its number in one and its directory in the other (`F=998-y LANDING=998:T05`) is one feature.
// A task the map moved is read where it stands now, each side resolved before the two are compared (489 T27, plan D10 (b)).
fn landing_task(
    root: &Path,
    home: &Path,
    landing: &str,
    named: &str,
) -> Result<(String, String), Stop> {
    let now = |f: &str, t: &str| {
        l7r_records::features::moved::moved_to(root, f, t)
            .unwrap_or_else(|| (f.to_owned(), t.to_owned()))
    };
    let Some((feature, task)) = landing.split_once(':') else {
        return Ok(now(named, landing));
    };
    let (feature, id) = now(feature, task);
    if !named.is_empty() {
        let (named, _) = now(named, task);
        if feature_dir(root, &named, home)? != feature_dir(root, &feature, home)? {
            return Err(Stop::Refused(format!("LANDING={landing} names feature {feature} and F={named} another - name the task's feature once")));
        }
    }
    Ok((feature, id))
}

// The feature directory `named` names - its directory name or number, the fix's `home` when empty.
fn feature_dir(root: &Path, named: &str, home: &Path) -> Result<PathBuf, Stop> {
    if named.is_empty() {
        return Ok(home.to_path_buf());
    }
    let dir = spec_dir::dir(root, named);
    if dir.is_dir() {
        return Ok(dir);
    }
    match core::spec_dirs(root, &format!("{named}-")).as_slice() {
        [one] => Ok(one.clone()),
        _ => Err(Stop::Refused(format!(
            "no feature {named} under specs/ - F= names the feature whose task lands the fix"
        ))),
    }
}

// Is `task` open in the feature directory `d`'s tasks.md?
fn open_in(d: &Path, task: &str) -> bool {
    // read whole, a rolled-over tasks.md's parts too (477 T330)
    l7r_records::features::archive::tasks_parts::full(d)
        .lines()
        .any(|l| {
            l.trim_start()
                .strip_prefix("- [ ] ")
                .is_some_and(|r| r.split_whitespace().next() == Some(task))
        })
}

// Where `LANDING=`'s task stands in the feature `named` (its directory name or number; the fix's `home` when empty): that feature's
// directory and whether the task is TICKED there (open, `false`), or why not. WHY THE TICKED (477 T250): a fix whose task is already
// ticked has nothing left to land with - 477 T245, `ask:report-over-size-bar`'s fix, was refused "no open task" and its fix stayed
// open in 484 until its test reached main; its box is the record that its work landed (477 T204's `ticked_here`), so it settles now.
fn landing_feature(
    root: &Path,
    named: &str,
    home: &Path,
    task: &str,
) -> Result<(PathBuf, bool), Stop> {
    let d = feature_dir(root, named, home)?;
    if open_in(&d, task) {
        return Ok((d, false));
    }
    if l7r_records::features::tasks::all_text(&d)
        .is_ok_and(|t| l7r_records::features::tasks::archived(&t, task))
    {
        return Ok((d, true));
    }
    // 477 T250: `F=484`, the ruling's feature, given for 477's T245 - name where the task is open
    let elsewhere: Vec<String> = core::spec_dirs(root, "")
        .iter()
        .filter(|o| **o != d && open_in(o, task))
        .map(|o| super::home::name_of(o))
        .collect();
    let hint = elsewhere.iter().fold(String::new(), |mut s, f| {
        use std::fmt::Write as _;
        let _ = write!(s, ": {task} is open in {f} (LANDING={f}:{task})");
        s
    });
    Err(Stop::Refused(format!(
        "{task} is no open task of {} - LANDING= names the task whose make land carries the fix, F= the task's own feature, not the ruling's{hint}",
        super::home::name_of(&d)
    )))
}

// A fix whose task `task` of `d` is already ticked (477 T250): its done row written now to its `home`'s log, naming the tick as a
// landing's names its landing.
fn settle_ticked_now(
    (home, d): (&Path, &Path),
    trigger: &str,
    (note, test): (&str, &str),
    task: &str,
) -> Result<Value, Stop> {
    let row = json!({
        "fix_of": trigger,
        "status": "done",
        "note": format!("{note} (ticked with {} {task})", super::home::name_of(d)),
        "test": test,
        "task": task_named(&super::home::name_of(d), task),
        "utc": utc_now(),
    });
    append_jsonl(&home.join("arbiter.jsonl"), &row)?;
    let said = format!(
        "{} {task} is ticked, its done row written to specs/{}/arbiter.jsonl",
        super::home::name_of(d),
        super::home::name_of(home)
    );
    Ok(json!({"settled": said}))
}

// A fix that lands with its task (feature 451 T182), its task open: its files and test committed here as they stand, its PENDING
// row (`status` `pending`, the task named) appended to its home's log in this tree for the filing onto staging that carries it -
// or, asked by the task's hand-in, standing in its tree for the hand-in's commit (461 T144), its DONE row, which that commit
// carries (486 T11, plan D8). The row is returned.
fn pend_fix(
    root: &Rooted,
    home: &Path,
    trigger: &str,
    (status, note, test): (&str, &str, &str),
    l: &Landing,
) -> Result<Value, Stop> {
    if status != "done" {
        return Err(Stop::Refused(
            "LANDING= settles a fix that is done - a declined fix is a question for the GM, never a landing".to_owned(),
        ));
    }
    if l.files.is_empty() {
        return Err(Stop::Refused("FILES= names the fix's files - LANDING= settles a fix whose files and test its task's landing carries".to_owned()));
    }
    let uncommitted = |p: &&str| !l.hand_in && !committed_here(root, p);
    if let Some(p) = l
        .files
        .iter()
        .map(String::as_str)
        .chain([test])
        .find(uncommitted)
    {
        return Err(Stop::Refused(format!("{p} is not committed as it stands - commit the fix and its test first, then the same make arbiter-fix-done")));
    }
    let (named, task) = landing_task(root, home, &l.task, &l.feature)?;
    let (named, task) = (named.as_str(), task.as_str());
    let (d, ticked) = landing_feature(root, named, home, task)?;
    if ticked {
        // a hand-in's fix stands uncommitted in its tree: a done row now would run ahead of its work, which no landing yet carries
        if l.hand_in {
            return Err(Stop::Refused(format!("{task} of {} is ticked - a hand-in's fix is kept on the open task it builds, its hand-in writing its done row", super::home::name_of(&d))));
        }
        return settle_ticked_now((home, &d), trigger, (note, test), task);
    }
    // A RULING HELD BACK FROM STAGING (477 T254's held home, the clone's alone) cannot take its done row into the hand-in's commit,
    // whose tree has no such directory (486 T11's plan review: a row in the clone's log would be done on a branch lacking the work,
    // and stay done when the hand-in is ejected)
    if l.hand_in && !home.starts_with(&**root) {
        return Err(Stop::Refused(format!("{trigger}'s ruling stands in {}, a feature directory make file-staged held back from staging, so its done row cannot ride this hand-in's commit (486 T11): the fix stays open until {0} stands on staging (make file-staged files it once nothing holds it back), then a hand-in with ARBITER_FIX= carries its done row with the work; where {0} is held back for this very fix, the session asks the round arbiter (make arbiter-ask)", super::home::name_of(home))));
    }
    // 486 T11 (plan D8): the fix's state is a ROW of its home's tracked log, written into the commit that carries it - the hand-in's
    // done row, `LANDING=`'s pending row in the clone for its filing onto staging - never the entry in the clone's git directory
    // this wrote before (461 T144, T151, 477 T172: retired), which a landing settled and no branch carried
    let status = if l.hand_in { "done" } else { "pending" };
    let mut row = Map::new();
    row.insert("fix_of".to_owned(), json!(trigger));
    row.insert("status".to_owned(), json!(status));
    row.insert("note".to_owned(), json!(note));
    row.insert("test".to_owned(), json!(test));
    row.insert(
        "task".to_owned(),
        json!(task_named(&super::home::name_of(&d), task)),
    );
    row.insert("utc".to_owned(), json!(utc_now()));
    let row = Value::Object(row);
    append_jsonl(&home.join("arbiter.jsonl"), &row)?;
    Ok(row)
}

// The `task` a fix's row names: `<feature> <task>`, the feature by its number (`486 T11`), as the project names a task (486 T11,
// plan D8); a directory with no number, by its whole name.
fn task_named(feature: &str, task: &str) -> String {
    let number = feature.split('-').next().unwrap_or(feature);
    format!("{number} {task}")
}

// Is `trigger` already DONE by a row naming `task` of feature `d` in its home's log (486 T11)? A hand-in's first pass that refused
// left its done row in the tree, uncommitted, and its rerun asks the fix again: the row stands, so nothing is written twice.
fn done_here(root: &Rooted, trigger: &str, (feature, task): (&str, &str)) -> bool {
    let named = task_named(feature, task);
    core::spec_dirs(root, "").into_iter().any(|h| {
        let rows = std::fs::read_to_string(h.join("arbiter.jsonl")).unwrap_or_default();
        rows.lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .any(|r| {
                text(&r, "fix_of") == trigger
                    && text(&r, "status") == "done"
                    && text(&r, "task") == named
            })
    })
}

// `hm_arbiter.nit_answers`: the wording an `accept` ruling asked to fix in passing, made, answers the accepted unit again.
pub(super) fn nit_answers(
    root: &Rooted,
    trigger: &str,
    old: &str,
    new: &str,
) -> Result<Vec<String>, Stop> {
    // the rulings of the feature the trigger names (a spec review's round, `asked_feature`), else the active one's (483 T34)
    let ruled = core::rulings_in(root, trigger, root.reader());
    let r = ruled
        .get(trigger)
        .filter(|r| text(r, "ruling") == "accept" && text(r, "kind") == "round");
    let Some(r) = r else {
        return Err(Stop::Refused(format!(
            "{trigger} has no `accept` ruling on a round - a nit is made only under one"
        )));
    };
    let what = py_str(r.get("what"));
    if old.trim().is_empty() || new.trim().is_empty() || !what.contains(old) || !what.contains(new)
    {
        let shown: String = what.chars().take(300).collect();
        return Err(Stop::Refused(format!(
            "the ruling's `what` must quote both OLD and NEW - it reads: {shown}"
        )));
    }
    let unit = text(r, "unit");
    let (check, subject) = unit.split_once('|').unwrap_or((unit, ""));
    let (named, body) = nit_body(root, check, subject);
    if !body.contains(new) || body.contains(old) {
        return Err(Stop::Refused(format!("{named} must hold NEW and no longer OLD - make the edit first (a page's nit is not this target's)")));
    }
    accept_answers(
        root,
        &format!("{check}|{subject}"),
        &format!(
            "the wording the round arbiter's accept asked for ({trigger}): {} -> {}",
            py_repr(old),
            py_repr(new)
        ),
    )
}

// What a nit's unit names and the words it holds now: a pop-up's (`modal:<kind>/<name>`) its page; a spec review's
// (`spec-fidelity|<NNN-slug>#<pass>`) every `spec*.md` of that feature's directory, the spec and its dated amendments, read as one
// (483 T34: the accept on `round:spec-fidelity|483-process-ident-format#spec@5` asked a nit in `spec-2026-12-12.md`, and with no
// body read it was refused after the edit was made); a plan review's (`spec-fidelity|plan:<NNN-slug>#<Tnn>`) that task's section
// of the plan read whole, plan.md and its rolled-over `plan/` parts (483 T56: a plan round's nit was refused after its edit); any
// other unit, its subject named and nothing read.
fn nit_body(root: &Path, check: &str, subject: &str) -> (String, String) {
    if let Some(name) = subject.strip_prefix("modal:") {
        let p = root.join(format!("l7r/diagram/interactive/assets/modals/{name}.md"));
        return (
            p.to_string_lossy().into_owned(),
            std::fs::read_to_string(&p).unwrap_or_default(),
        );
    }
    let (feature, pass) = subject.split_once('#').unwrap_or((subject, ""));
    if let Some(slug) = feature
        .strip_prefix("plan:")
        .filter(|_| check == "spec-fidelity")
    {
        let whole = l7r_records::features::archive::plan_parts::full(&spec_dir::dir(root, slug));
        let section = l7r_base::plan_text::task_sections(&whole).remove(pass);
        return (
            format!("{}'s plan section {pass}", spec_dir::rel(root, slug)),
            section.unwrap_or_default(),
        );
    }
    if check != "spec-fidelity" || feature.is_empty() || feature.contains(':') {
        return (subject.to_owned(), String::new());
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(spec_dir::dir(root, feature))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "md")
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("spec"))
        })
        .collect();
    files.sort();
    let body = files
        .iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect::<Vec<_>>()
        .join("\n");
    let at = spec_dir::rel(root, feature);
    (format!("{at}'s spec files (spec*.md)"), body)
}

#[cfg(test)]
mod tests;
