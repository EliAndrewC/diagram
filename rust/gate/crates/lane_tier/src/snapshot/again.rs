// THE REPORT OF A TEST THAT FAILED AND THEN PASSED. Promotion runs a failed test again at once, alone
// (`rust/gate/crates/rustc/src/rustc/again.rs`), and says each rerun on a line of the attempt's file, [`SAID`] and a JSON record. As the
// next batch begins, its lines are read here - its run's, its search's and those of its questions to `develop`, every file
// `check-<n>*.log` - and each test that passed is reported ([`report`]):
//
// - Its two outputs are copied to `karo-lane/again/<batch>/`, since the runs keep only their last 50. The folder's [`TASKS`] names the tasks
//   filed from it, and it goes when none of them is open on `staging` any more ([`swept`]). One whose filing failed keeps its folder.
// - It is filed as a standalone task by the program behind `make task-add`, in the coordinator's tree: with the outputs, the load, whether
//   `develop` holds the test and each change the failed run held that touched its crate. The task's header names the test (`again: <crate>
//   <test>`), by which an open task of the same test is found on `staging`; the new case is then a note in it (`FOLD_INTO=`).
// - Each case names the commit its run was at, and the changes named are those that run held (`again/ran.rs`). Where the run lacked a change
//   that has closed the test's own task since, no task is filed, and the row says so (`why`).
// - A test reported within the last [`SOON_S`] goes to the front of the queue (`PRIORITY=first`).
// - One `test-again` row a test goes into the lane's log, a test that failed again too, with `passed` false and no task. The rows count the
//   reruns, and they show what was reported: a runner stopped before it filed leaves lines with no row, and the next batch takes them up.
// - A test that failed that second time too, passed on `develop` and passed on the batch the third time (`asked.rs`) is reported alike.
// - A filing that fails, or outlasts [`LIMIT_S`], writes one `owed` line with the command that files it.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_gate_core::program::answering;
use karo_gate_land_base::branches::{short, STAGING};
use karo_os::tool::{ask, Said};
use karo_records::features::lookup::{home, Kind};
use karo_text::layout::Layout;
use serde_json::{json, Value};

use self::ran::{Case, Ran};
use super::beside::Files;
use crate::git::git;
use crate::log;
use crate::tier::{at, line, lines};

pub(super) mod ran;

// What opens a rerun's line in an attempt's file.
pub(super) const SAID: &str = "rust-checks: AGAIN ";

// The lane log's event, and the `owed` line's `why`.
const EVENT: &str = "test-again";

// The kept outputs' directory in the lane's, and in a batch's folder the file that names its tasks.
const KEPT: &str = "again";
const TASKS: &str = "tasks";

// How long a filing may take, in seconds.
// PROCESS: GUESS - ten minutes; `make quick`'s checks and a commit take well under one
const LIMIT_S: &str = "600";

// How soon a second report puts the test's task first.
// PROCESS: GUESS - seven days
const SOON_S: f64 = 7.0 * 86_400.0;

// A batch: its id, its snapshot and the `develop` it stood on.
struct Batch<'a> {
    id: &'a str,
    s: &'a str,
    d: &'a str,
}

// A test of a crate, by the crate's directory and the test's name.
type Test = (String, String);

// The reruns' records in `text`, an attempt's output.
pub(super) fn said(text: &str) -> Vec<Value> {
    on_lines(text, SAID)
}

// The records on the lines of `text` that open `open`.
pub(super) fn on_lines(text: &str, open: &str) -> Vec<Value> {
    let said = text.lines().filter_map(|l| l.strip_prefix(open));
    said.filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

// The tests `passed` of the crate at `dir`, which failed twice in the run whose output is `whole` and passed when run a third time, said in
// `attempt` as a rerun of that run is, so that [`report`] files each; `asked.rs` runs them.
//
// # Errors
//
// `attempt` could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop
pub(super) fn third(
    attempt: &Path,
    whole: &str,
    dir: &str,
    passed: &[String],
) -> Result<(), String> {
    let mut text = String::new();
    for mut r in said(whole).into_iter().filter(|r| r["crate"] == dir) {
        let failed = names(&r, "failed").into_iter();
        let now: Vec<String> = failed
            .filter(|n| passed.iter().any(|p| p == n))
            .map(str::to_owned)
            .collect();
        if !now.is_empty() {
            (r["passed"], r["failed"], r["third"]) = (json!(now), json!([]), json!(true));
            text.push_str(&format!("{SAID}{r}\n"));
        }
    }
    super::append_to(attempt, &text)
}

// The strings of a record's list `key`.
pub(super) fn names<'v>(record: &'v Value, key: &str) -> Vec<&'v str> {
    let list = record[key].as_array().into_iter().flatten();
    list.filter_map(Value::as_str).collect()
}

// The tests that `key` names over `found`, each with the places of the cases that name it.
fn tests(found: &[Case], key: &str) -> BTreeMap<Test, Vec<usize>> {
    let mut all: BTreeMap<Test, Vec<usize>> = BTreeMap::new();
    for (n, Case { record: r, .. }) in found.iter().enumerate() {
        let krate = r["crate"].as_str().unwrap_or_default();
        for test in names(r, key) {
            let test = (krate.to_owned(), test.to_owned());
            all.entry(test).or_default().push(n);
        }
    }
    all
}

// The reruns of the ended batch `check-<nth>` reported, and those of the batch before it that a stopped runner left (the module's doc).
//
// # Errors
//
// A file or a line of the log that could not be written.
pub(super) fn report(t: &Files, nth: usize) -> Result<(), String> {
    for n in [nth.saturating_sub(1), nth] {
        let id = format!("check-{n}");
        let found = ran::cases(t.common, &id);
        if !found.is_empty() {
            reported(t, &id, &found)?;
        }
    }
    swept(t.common);
    Ok(())
}

// Whether the lane's row `r` reports `test`.
fn names_test(r: &Value, (krate, test): &Test) -> bool {
    r["event"] == EVENT && r["crate"] == krate.as_str() && r["test"] == test.as_str()
}

// Each test of `found`, the reruns of the batch `id`, that has no row yet: filed where it passed, and given its row.
fn reported(t: &Files, id: &str, found: &[Case]) -> Result<(), String> {
    let log = lines(t.common);
    let told = |test: &Test| log.iter().any(|r| names_test(r, test) && r["id"] == id);
    let row = log
        .iter()
        .find(|r| r["event"] == "snapshot" && r["id"] == id);
    let sha = |key: &str| row.and_then(|r| r[key].as_str()).unwrap_or_default();
    let (s, d) = (sha("snapshot"), sha("develop"));
    let batch = Batch { id, s, d };
    let now = t.now;
    // one that failed twice and passed the third time is told once, as passed
    let passed = tests(found, "passed");
    for (test, cases) in tests(found, "failed") {
        if !told(&test) && !passed.contains_key(&test) {
            let row = json!({"id": id, "crate": test.0, "test": test.1, "passed": false, "cases": cases.len(), "at": now});
            line(t.common, EVENT, &row)?;
        }
    }
    let dir = t.common.join(log::DIR).join(KEPT).join(id);
    for (n, (test, cases)) in passed.into_iter().enumerate() {
        if told(&test) {
            continue;
        }
        let tree = Layout::from_common(t.common).coordinator();
        let count = cases.len();
        let (cases, why) = unmended(&tree, &batch, &test, (found, cases));
        if cases.is_empty() {
            let row = json!({"id": id, "crate": test.0, "test": test.1, "passed": true, "cases": count, "at": now,
                             "task": null, "first": false, "why": why});
            line(t.common, EVENT, &row)?;
            continue;
        }
        at(&dir, std::fs::create_dir_all(&dir))?;
        let shas = held(&batch, found, &cases);
        let cases: Vec<String> = cases.iter().map(|r| case(&dir, *r, &found[*r])).collect();
        let soon = log.iter().any(|r| {
            let then = r["at"].as_f64().unwrap_or(f64::MIN);
            names_test(r, &test) && r["passed"] == true && r["why"].is_null() && now - then < SOON_S
        });
        let section = dir.join(format!("{n}.md"));
        let filing = filing(t.common, &batch, &test, (&cases, &shas), (soon, &section))?;
        let filed = filing.filed(t.common);
        note(&dir, filed.as_ref().map_or("not filed", String::as_str))?;
        let row = json!({"id": id, "crate": test.0, "test": test.1, "passed": true, "cases": count, "at": now,
                         "task": filed.as_ref().ok(), "first": soon});
        line(t.common, EVENT, &row)?;
        if let Err(why) = filed {
            let said = format!(
                "lane: `{}` of {} failed in {id} and passed when run again alone, and could not be filed as a task ({why}) - file it from the coordinator's tree, {}: {}",
                test.1,
                test.0,
                tree.display(),
                filing.command()
            );
            let owed = json!({"id": id, "snapshot": s, "why": EVENT, "line": said});
            line(t.common, "owed", &owed)?;
        }
    }
    Ok(())
}

// Those of `cases`, places in `found`, whose run lacked no mend of `test`, and why the others are not filed, in words.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone
fn unmended(
    tree: &Path,
    batch: &Batch,
    test: &Test,
    (found, mut cases): (&[Case], Vec<usize>),
) -> (Vec<usize>, String) {
    let mut why = Vec::new();
    cases.retain(|n| {
        let Some(ran) = &found[*n].ran else {
            return true;
        };
        let Some((task, by)) = ran::mended(tree, batch, test, ran) else {
            return true;
        };
        let (by, at) = (short(&by), short(&ran.sha));
        why.push(format!(
            "{task} was closed by {by}, which the failed run, at {at}, did not hold"
        ));
        false
    });
    (cases, why.join("; "))
}

// The commits `cases`, places in `found`, were run at; the snapshot for one whose run the lane's log does not name.
fn held<'a>(batch: &Batch<'a>, found: &'a [Case], cases: &[usize]) -> Vec<&'a str> {
    let ran = cases.iter().map(|n| found[*n].ran.as_ref());
    ran.map(|r| r.map_or(batch.s, |r| r.sha.as_str())).collect()
}

// The commit a case ran at, in words.
fn ran_at(ran: Option<&Ran>) -> String {
    let Some(ran) = ran else {
        return "at a commit the lane's log does not name".to_owned();
    };
    let mut said = format!("at {}", short(&ran.sha));
    if !ran.with.is_empty() {
        let with: Vec<String> = ran.with.iter().map(|c| short(c)).collect();
        said.push_str(&format!(" with {} applied", with.join(" and ")));
    }
    if let Some(out) = &ran.without {
        said.push_str(&format!(" with {} taken out", short(out)));
    }
    said
}

// The case `c`, the `n`th of its batch, as its task tells it: the commit that ran, its two outputs copied into `dir` and named there, the load
// and what the failed run left behind.
fn case(dir: &Path, n: usize, c: &Case) -> String {
    let r = &c.record;
    let kept = |key: &str| {
        let to = dir.join(format!("{n}-{key}.txt"));
        let from = r[key].as_str().unwrap_or_default();
        std::fs::copy(from, &to).map_or("not kept".to_owned(), |_| format!("`{}`", to.display()))
    };
    let left = names(r, "left").join(" ");
    let left = if left.is_empty() {
        left
    } else {
        format!(", left behind by the failed run: {left}")
    };
    let third = if r["third"] == true {
        ", it failed that second time too, `develop` passed it, and it passed on the batch when run a third time, so the cause is likely the machine"
    } else {
        ""
    };
    format!(
        "{}, the failed output {}, the second one {}, the load {}{left}{third}",
        ran_at(c.ran.as_ref()),
        kept("first"),
        kept("second"),
        r["load"].as_str().unwrap_or_default()
    )
}

// `id` on the batch's list of tasks in `dir`.
fn note(dir: &Path, id: &str) -> Result<(), String> {
    let path = dir.join(TASKS);
    let had = std::fs::read_to_string(&path).unwrap_or_default();
    at(&path, std::fs::write(&path, format!("{had}{id}\n")))
}

// One filing: the program's words and its variables, and the task it goes into where that is open already.
pub(super) struct Filing {
    pub(super) args: Vec<String>,
    pub(super) env: Vec<(&'static str, String)>,
    pub(super) into: Option<String>,
}

// The filing of `test`, its `cases` told and the commits they ran at (`shas`), put first where `soon`, its text written to `section` where it
// is a task of its own.
fn filing(
    common: &Path,
    batch: &Batch,
    test: &Test,
    (cases, shas): (&[String], &[&str]),
    (soon, section): (bool, &Path),
) -> Result<Filing, String> {
    let (krate, name) = test;
    let tree = Layout::from_common(common).coordinator();
    let leaf = format!("fn {}", name.rsplit("::").next().unwrap_or(name));
    let on_develop = ["grep", "-q", "-w", "-F", &leaf, batch.d, "--", krate];
    let held = if git(&tree, &on_develop).is_some() {
        "`develop` holds the test"
    } else {
        "`develop` does not hold the test: this batch brought it"
    };
    let not = format!("^{}", batch.d);
    let log = ["log", "--first-parent", "--format=%h %s", &not];
    let log = [&log[..], shas, &["--", krate]].concat();
    let changes = git(&tree, &log).unwrap_or_default();
    let place = if soon { "first" } else { "no" };
    let mut env = vec![("TASK_PRIORITY", place.to_owned())];
    if let Some(into) = open_task(&tree, test) {
        // a note is one line, and a filing reads its words: the changes by their commits alone, not their subjects
        let commits = changes.lines().filter_map(|l| l.split(' ').next());
        let commits = commits.collect::<Vec<_>>().join(", ");
        let title = format!(
            "it failed and passed again in {}: {}; {held}; the changes to the crate that the failed run held: {}",
            batch.id,
            cases.join("; "),
            if commits.is_empty() { "none" } else { &commits }
        );
        env.extend([("TASK_TITLE", title), ("TASK_FOLD_INTO", into.clone())]);
        return Ok(Filing {
            args: vec!["task-add".to_owned()],
            env,
            into: Some(into),
        });
    }
    let text = text(batch.id, test, cases, (held, &changes));
    at(section, std::fs::write(section, text))?;
    let title = format!("`{name}` in {krate} fails now and then: in {} it failed and then passed when run again alone, so what makes it fail is found and mended", batch.id);
    env.extend([
        ("TASK_TITLE", title),
        ("TASK_KIND", "local/tooling".to_owned()),
        ("TASK_BLOCKING", "0".to_owned()),
        ("TASK_TYPE", "Check".to_owned()),
        ("TASK_SORT", "a test".to_owned()),
        (
            "TASK_LANDS_CODE",
            "the test, or the code it tests".to_owned(),
        ),
        ("TASK_DOCS_MINUTES", "0".to_owned()),
        ("TASK_FILES", krate.clone()),
        // the test's name may speak of time or memory, of which a filing is asked whether it is a speed-up
        ("TASK_SPEEDUP", "no: a failed test's own filing".to_owned()),
        ("TASK_RESEARCH", "rendering".to_owned()), // a test decides nothing drawn, and searches nothing
    ]);
    let section = section.display().to_string();
    let args = ["task-add", "--form", "file", "--section", &section];
    Ok(Filing {
        args: args.map(str::to_owned).to_vec(),
        env,
        into: None,
    })
}

// The text of a test's own task.
fn text(id: &str, (krate, name): &Test, cases: &[String], (held, changes): (&str, &str)) -> String {
    let cases: String = cases.iter().map(|c| format!("- In {id}: {c}.\n")).collect();
    let changes = if changes.is_empty() {
        "No change of the batch that the failed run held touched the crate.\n".to_owned()
    } else {
        let list: String = changes.lines().map(|l| format!("- {l}\n")).collect();
        format!("Start from the changes the failed run held that touched the crate, the likeliest cause:\n\n{list}")
    };
    format!(
        "---\nagain: {krate} {name}\n---\n\n### {{T}} (a test that failed in promotion and passed when run again alone)\n\nThe test `{name}` of `{krate}`. {held}.\n\n{cases}\n{changes}\nThe task is closed by a cause found and mended, in the test or in the code, never by the test passing again.\n"
    )
}

// The open standalone task on `staging` whose header names `test`.
fn open_task(tree: &Path, (krate, name): &Test) -> Option<String> {
    open_with(tree, &format!("again: {krate} {name}"))
}

// The open standalone task on `staging` whose header holds the line `header`.
pub(super) fn open_with(tree: &Path, header: &str) -> Option<String> {
    open_at(tree, STAGING, header)
}

// The same in the commit or branch `rev`.
pub(super) fn open_at(tree: &Path, rev: &str, header: &str) -> Option<String> {
    with_header(tree, rev, &home(Kind::Standalone), header)
        .into_iter()
        .next()
}

// The tasks under `dir` in `rev` whose header holds the line `header`.
pub(super) fn with_header(tree: &Path, rev: &str, dir: &str, header: &str) -> Vec<String> {
    let found = git(tree, &["grep", "-F", header, rev, "--", dir]).unwrap_or_default();
    let paths = whole_header(&found, header);
    paths.map(|p| id_of(p).to_owned()).collect()
}

// The `<branch>:<path>` of each line of `found`, what `git grep` said, that is `header` whole: the name of one test may open another's.
fn whole_header<'f>(found: &'f str, header: &str) -> impl Iterator<Item = &'f str> {
    let whole = format!(":{header}");
    found.lines().filter_map(move |l| l.strip_suffix(&whole))
}

// The id of the task file at `path`.
pub(super) fn id_of(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or_default();
    name.strip_suffix(".md").unwrap_or(name)
}

// `words` run in `tree`, ended after `seconds` with every process it started: one left running would hold the output open, and the
// runner with it.
pub(super) fn within(tree: &Path, seconds: &str, words: &[&str]) -> Said {
    let words = [&["-k", "10", seconds][..], words].concat();
    ask(tree, "timeout", &words, "")
}

impl Filing {
    // The task it was filed as or into, or why it was not.
    pub(super) fn filed(&self, common: &Path) -> Result<String, String> {
        let gate = answering(&std::env::current_exe().unwrap_or_default(), "task");
        // as the Makefile's `UNBUILT` has it: `develop`'s kept tools, nothing built
        let kept = ["KARO_GATE_TOOLS=1", "KARO_GATE_STALE_OK=1"];
        let mut words = vec!["env".to_owned()];
        words.extend(kept.map(str::to_owned));
        words.extend(self.env.iter().map(|(k, v)| format!("{k}={v}")));
        words.push(gate.display().to_string());
        words.extend(self.args.iter().cloned());
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let tree = Layout::from_common(common).coordinator();
        let said = within(&tree, LIMIT_S, &words);
        let id = self.into.clone().or_else(|| {
            let mut filed = said
                .out
                .lines()
                .filter_map(|l| l.strip_prefix("task-add: "));
            filed.find_map(|l| l.split_once(" filed in ").map(|(id, _)| id.to_owned()))
        });
        id.filter(|_| said.code == 0).ok_or_else(|| {
            let last = said
                .err
                .lines()
                .rfind(|l| !l.is_empty())
                .unwrap_or_default();
            format!("exit {}: {last}", said.code)
        })
    }

    // The `make` command of it.
    pub(super) fn command(&self) -> String {
        let quoted = |v: &str| v.replace('`', "\\`").replace('"', "\\\"");
        let mut words = vec!["make task-add".to_owned()];
        for (k, v) in &self.env {
            words.push(format!(
                "{}=\"{}\"",
                k.trim_start_matches("TASK_"),
                quoted(v)
            ));
        }
        if let [_, _, form, _, section] = &self.args[..] {
            words.push(format!("FORM={form} SECTION=\"{section}\""));
        }
        words.join(" ")
    }
}

// Each batch's folder whose every test was filed and whose every task is no longer open on `staging`, removed.
fn swept(common: &Path) {
    let kept = std::fs::read_dir(common.join(log::DIR).join(KEPT));
    let kept = kept.into_iter().flatten().flatten();
    let folders: Vec<PathBuf> = kept.map(|e| e.path()).collect();
    if folders.is_empty() {
        return;
    }
    let tree = Layout::from_common(common).coordinator();
    let dir = home(Kind::Standalone);
    let within = format!("{dir}/");
    let Some(open) = git(&tree, &["ls-tree", "--name-only", STAGING, &within]) else {
        return;
    };
    let open: Vec<&str> = open.lines().map(id_of).collect();
    for folder in folders {
        let tasks = std::fs::read_to_string(folder.join(TASKS)).unwrap_or_default();
        let done = |id: &str| id.starts_with('S') && !open.contains(&id);
        if !tasks.is_empty() && tasks.lines().all(done) {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}
