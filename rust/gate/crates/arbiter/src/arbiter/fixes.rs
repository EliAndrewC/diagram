// A tooling fix's record: what is open, the settling of one, and the nit that an accepted round's words ask for.

use std::path::{Path, PathBuf};

use karo_check_rounds::checks;
use karo_check_rounds::checks::arbiter as core;
use karo_gate_core::spec_dir;
use karo_os::work_base;
use karo_text::env::Rooted;
use serde_json::{json, Map, Value};

use super::{
    accept_answers, gm_question, py_repr, py_str, text, utc_now, written, Stop, HOUR_TRIGGER,
};

// These are in `reviews::closing` because the closing check reads them too and `reviews` cannot build on this crate.
use karo_gate_reviews::reviews::closing::{landing, open_fixes};

// `make arbiter-fix-done ... LANDING=<task> FILES="<the fix's files>" [F=<feature>]`: the fix lands with that task.
pub(super) struct Landing {
    pub task: String,
    pub feature: String,
    pub files: Vec<String>,
    // Asked by the task's own hand-in ([`pend_at_hand_in`]): the fix's files and test stand in the builder's tree uncommitted, and
    // the hand-in's commit carries them.
    pub hand_in: bool,
}

// The hand-in's form of `make arbiter-fix-done ... LANDING=` (`make builder-done ... ARBITER_FIX=<trigger> NOTE= TEST=`), for the fix
// `trigger` built in the pool tree `root` inside `task` of `feature`. `LANDING=` wants the fix committed first, and a builder makes
// no commit by hand in a pool tree.
//
// The fix's done row, naming the task, is written beside its ruling in the tree ([`pend_fix`]) before the hand-in's
// first pass, which would refuse the fix as open, and is committed with the work. So the fix is done where its hand-in is and open
// where it is not; a tree released with no commit takes the row with it. A rerun after a refused pass finds its row standing and
// writes none ([`done_here`]). `files` is the hand-in's own delta, and nothing is asked to be committed.
//
// It refuses what `fix done ... --landing` refuses, except files not committed. It also refuses a task already ticked, and a ruling
// whose feature directory stands in the clone alone.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_state_in_tracked_row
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
// tree and the standalone tasks' home, then the clone's that the tree lacks ([`landing::held_homes`]). Those last are features that `make file-staged` held back,
// which stand in the clone alone, so that a pool tree handing in such a fix would otherwise find none.
pub(super) fn fix_home(root: &Rooted, trigger: &str) -> Option<PathBuf> {
    let active = core::feature_dir_in(root, "", root.reader());
    let named = HOUR_TRIGGER
        .captures(trigger)
        .ok()
        .flatten()
        .map(|c| spec_dir::dir(root, &c[1]));
    let all = karo_records::features::rulings::homes(root);
    [active, named]
        .into_iter()
        .flatten()
        .chain(all)
        .chain(landing::held_homes(root))
        .find(|d| d.is_dir() && open_fixes(d).iter().any(|(t, _)| t == trigger))
}

fn git_output(root: &Path, args: &[&str]) -> Option<String> {
    let mut ask = std::process::Command::new("git");
    ask.arg("-C").arg(root).args(args);
    let done = karo_os::spawn::output(&mut ask).ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

// Committed at HEAD exactly as it stands in the tree.
fn committed_here(root: &Path, path: &str) -> bool {
    git_output(
        root,
        &["rev-parse", "-q", "--verify", &format!("HEAD:{path}")],
    )
    .is_some()
        && git_output(root, &["status", "--porcelain", "--", path])
            .is_some_and(|out| out.is_empty())
}

// On the branch work is compared with (`karo_os::work_base`), or on main, where `make land-tooling` puts it, after a fetch, with the
// same content as at the clone's HEAD.
fn landed_as_here(root: &Path, path: &str) -> bool {
    let _ = git_output(root, &["fetch", "-q", "origin"]);
    let held = |rev: &str| {
        let ask = ["rev-parse", "-q", "--verify", &format!("{rev}:{path}")];
        git_output(root, &ask).filter(|h| !h.is_empty())
    };
    let here = held("HEAD");
    here.is_some()
        && [work_base::of(root), work_base::MAIN]
            .map(held)
            .contains(&here)
}

// A test that proves a fix: a file under `tests/`, or a Rust crate's own tests under `rust/`, which stand beside its source as a
// `tests.rs` or a file in a `tests/` directory.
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

// Close an open tooling fix in the feature that holds it. A declined one becomes a question for the GM; one that lands with its task
// ([`Landing`]) is recorded for that landing ([`pend_fix`]).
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
    if !karo_base::escape::enough(note) {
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
        // a done row settled before its code has landed could reach main without it
        if !landed_as_here(root, test) {
            return Err(Stop::Refused(format!("{test} is not on {} as it is here - land and settle it in one command: the same make arbiter-fix-done with LAND=\"<the fix's files>\" (it runs make land-tooling on them first); a fix in rust/, which land-tooling refuses, lands with its task: commit it and its test, then the same command with LANDING=<the task> FILES=\"<the fix's files>\" in place of LAND=", work_base::word(work_base::of(root)))));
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
    written(&d, &value)?;
    // PROCESS: GM_REVIEW_AFTER_LANDING.for_gm_asked
    if status == "declined" {
        gm_question(&d, &format!("Build this tooling fix the round arbiter asked for, which the session declined? The fix: {fix} Declined because: {note}"), trigger, &when)?;
    }
    Ok(value)
}

// The task `LANDING=` names and the feature it names it in: `<feature>:<task>`, or `<task>` with `F=` (`named`), never two different
// features. A task that the map moved is read where it stands now, and each feature is resolved to its directory before the two are
// compared, so that a feature named by its number in one and by its directory in the other is one feature.
fn landing_task(
    root: &Path,
    home: &Path,
    landing: &str,
    named: &str,
) -> Result<(String, String), Stop> {
    let now = |f: &str, t: &str| {
        karo_records::features::moved::moved_to(root, f, t)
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
    // tasks.md's lines and the tasks that are files
    karo_records::features::task_view::open_tasks(d)
        .lines()
        .any(|l| {
            l.trim_start()
                .strip_prefix("- [ ] ")
                .is_some_and(|r| r.split_whitespace().next() == Some(task))
        })
}

// Where `LANDING=`'s task stands in the feature `named` (its directory name or number; the fix's `home` when empty): that feature's
// directory and whether the task is ticked there, or why neither. A ticked task is taken because its box says that its work landed:
// the fix has nothing left to land with, so it settles now and would stay open if it were refused.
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
    if karo_records::features::tasks::all_text(&d)
        .is_ok_and(|t| karo_records::features::tasks::archived(&t, task))
    {
        return Ok((d, true));
    }
    // `F=` is easily given as the ruling's feature and not the task's, so the refusal names where the task is open
    let elsewhere: Vec<String> = karo_records::features::rulings::homes(root)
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
        "{task} is no open task of {} - LANDING= names the task whose hand-in carries the fix, F= the task's own feature, not the ruling's{hint}",
        super::home::name_of(&d)
    )))
}

// A fix whose task `task` of `d` is already ticked: its done row written now to its `home`'s log, naming the tick as a landing's
// names its landing.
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
    written(home, &row)?;
    let ruled = super::home::name_of(home);
    let said = format!(
        "{} {task} is ticked, its done row written beside its ruling in feature {}",
        super::home::name_of(d),
        ruled.split('-').next().unwrap_or_default()
    );
    Ok(json!({"settled": said}))
}

// A fix that lands with its task, whose row is appended to its home's log and returned. For `LANDING=`, its files and test are
// committed here as they stand, and the row is a pending one that names the task, for the filing onto staging that carries it. Asked
// by the task's own hand-in, they stand in its tree for the hand-in's commit, and so does the row, which is a done one.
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
        return Err(Stop::Refused("FILES= names the fix's files - LANDING= is for a fix whose files and test its task's hand-in carries".to_owned()));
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
    // a ruling held back from staging, whose feature directory is in the clone alone: the hand-in's commit cannot carry its done row,
    // and a row in the clone's log would say done on a branch that lacks the work, and go on saying it if the hand-in is ejected
    if l.hand_in && !home.starts_with(&**root) {
        return Err(Stop::Refused(format!("{trigger}'s ruling stands in {}, a feature directory make file-staged held back from staging, so its done row cannot ride this hand-in's commit (486 T11): the fix stays open until {0} stands on staging (make file-staged files it once nothing holds it back), then a hand-in with ARBITER_FIX= carries its done row with the work; where {0} is held back for this very fix, the session asks the round arbiter (make arbiter-ask)", super::home::name_of(home))));
    }
    // the fix's state is a row of its home's tracked log, so that the branches carry it: a hand-in's done row goes into the commit that
    // holds the fix, and a `LANDING=` pending row into the next filing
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
    written(home, &row)?;
    Ok(row)
}

// The `task` a fix's row names: `<feature> <task>`, the feature by its number, as the project names a task; a directory with no
// number, by its whole name.
fn task_named(feature: &str, task: &str) -> String {
    let number = feature.split('-').next().unwrap_or(feature);
    format!("{number} {task}")
}

// Is `trigger` already done by a row naming `task` of feature `d` in its home's log? A hand-in's first pass that refused leaves its
// done row in the tree, uncommitted, and its rerun asks the fix again: the row stands, so nothing is written twice.
fn done_here(root: &Rooted, trigger: &str, (feature, task): (&str, &str)) -> bool {
    let named = task_named(feature, task);
    karo_records::features::rulings::homes(root)
        .into_iter()
        .any(|h| {
            let rows = karo_records::features::rulings::text(&h);
            rows.lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .any(|r| {
                    text(&r, "fix_of") == trigger
                        && text(&r, "status") == "done"
                        && text(&r, "task") == named
                })
        })
}

// The rulings a nit is looked up in: those of the feature `trigger` names, as a spec review's round does; else, for a record check's
// round, the active feature's and its unit's home's, where the ruling is filed.
fn nit_rulings(root: &Rooted, trigger: &str) -> Map<String, Value> {
    let own = core::rulings_in(root, trigger, root.reader());
    if own.contains_key(trigger) {
        return own;
    }
    let state =
        checks::state_path(&root.to_string_lossy()).map_or(Value::Null, |p| checks::load(&p));
    checks::rounds::unit_rulings(&state, root, &core::unit_of(trigger), root.reader())
}

// The wording that an `accept` ruling asked to fix in passing, once made, answers the accepted unit again.
pub(super) fn nit_answers(
    root: &Rooted,
    trigger: &str,
    old: &str,
    new: &str,
) -> Result<Vec<String>, Stop> {
    let ruled = nit_rulings(root, trigger);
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
    // NEW may hold OLD ("tub" to "one tub"): there, what counts is OLD outside NEW
    let left = if new.contains(old) {
        body.replace(new, "").contains(old)
    } else {
        body.contains(old)
    };
    if !body.contains(new) || left {
        return Err(Stop::Refused(format!("{named} must hold NEW and no longer OLD - make the edit first (a page's nit is not this target's)")));
    }
    // a plan review's verdict is the record of the section's digest, which this edit has just voided
    if let Some(slug) = subject
        .split_once('#')
        .and_then(|(feature, _)| feature.strip_prefix("plan:"))
        .filter(|_| check == "spec-fidelity")
    {
        return crate::plan::arbiter_nit_listed(&spec_dir::dir(root, slug), trigger, old, new)
            .map_err(Stop::Refused);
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

// What a nit's unit names and the words it holds now, against which the edit is judged:
//
// - A pop-up (`modal:<kind>/<name>`): its page.
// - A spec review (`spec-fidelity|<NNN-slug>#<pass>`): every `spec*.md` of that feature's directory read as one, since a nit may be
//   in an amendment with a file of its own.
// - A plan review (`spec-fidelity|plan:<NNN-slug>#<Tnn>`): that task's section of the plan, its repairs' with it (`<Tnn>-r<m>`),
//   `plan.md` and its rolled-over `plan/` parts read whole.
// - Any other unit: its subject, and nothing read.
fn nit_body(root: &Path, check: &str, subject: &str) -> (String, String) {
    if let Some(name) = subject.strip_prefix("modal:") {
        let p = root.join(format!("map-data/interactive/assets/modals/{name}.md"));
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
        let whole = karo_records::features::archive::plan_parts::full(&spec_dir::dir(root, slug));
        let section = core::subject_parts(pass)
            .and_then(|(task, _)| karo_os::plan_text::task_sections(&whole).remove(&task));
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
