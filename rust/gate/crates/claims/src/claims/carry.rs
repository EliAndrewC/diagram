// The findings on code the change left unchanged, which are carried - filed into an open task - rather than held against the
// change; and the push's claims gate. The carry's record is `specs/open/features/<feature>/claims-carried.jsonl`. Here too are the known
// drifts, and what the gate refuses and what it warns of.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use l7r_records::features::{lookup, rulings, task_file, task_view, tasks};
use l7r_text::names::{key_for, STANDALONE};

use super::index::{field, is, live_rows, owed, Cur, Index, INDEX};
use super::report::{base_tree, classify, load_deferred, open_findings, Base};
use crate::record::repo::{fail, git, read_text, Fail};
use crate::record::units::re;

pub const RECORD: &str = "claims-carried.jsonl";
// The standing feature that fixes claims findings: a landing with no engine code files its carries here.
pub const CLAIMS_FEATURE: &str = "405";
const LANDS_OPEN: &str = " [lands-open]";
// The kind of a gm-review.jsonl row that records an admitted known drift.
pub const KNOWN_KIND: &str = "known-drift";
// The words an accept records when the round arbiter accepts a known drift.
pub const ACCEPTED: &str = "a known drift accepted by the round arbiter";
const BY_ARBITER: &str = "accepted by the round arbiter";

static BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[( |x)\] ([ST]\d+)\b(.*)$"));
// The task a claim's text names: a feature's, or a standalone one.
static TASK_NAMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"feature (\d{3}) (T\d+)|\b(?:standalone|task) (S\d+)\b"));
static KNOWN_LINE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\Aknown: (.*) - a known drift \((\d{3}|standalone) ([ST]\d+[a-z]?)\) to record")
});
// This module's patterns, for the command's start to compile side by side ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 3] = [&BOX, &TASK_NAMED, &KNOWN_LINE];

fn canon(p: &Path) -> PathBuf {
    let real = std::fs::canonicalize(p);
    real.unwrap_or_default()
}

fn git_lines(root: &Path, args: &[&str]) -> Vec<String> {
    git(root, args)
        .lines()
        .map(|l| l7r_text::py_text::strip(l).to_owned())
        .filter(|l| !l.is_empty())
        .collect()
}

// Whether this tree's delta changes engine code, as the gate's one list decides it: every engine path the delta names counts, an
// untracked one and a change of comments alone among them. At a hand-in the delta starts at the base the hand-in names: from the
// merge base, another task's staged engine code would send a builder's carries into its own feature, not the claims feature's.
// PROCESS: RESEARCH_CLAIMS_CHECKED.carried_filed
pub fn touches_engine(root: &Path) -> bool {
    delta_paths(root).iter().any(|p| crate::delta::is_engine(p))
}

// Every path the working tree changes against its base, a moved file's old path and untracked ones among them: the base a hand-in names, else the merge base
// with the branch work is compared with (`l7r_gate_core::delta_base`), else HEAD.
pub fn delta_paths(root: &Path) -> Vec<String> {
    let base = Some(l7r_gate_core::delta_base::of(root))
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "HEAD".to_owned());
    let mut paths = git_lines(root, &["diff", "--no-renames", "--name-only", &base]);
    paths.extend(l7r_base::untracked::under(root, &[]));
    paths
}

fn read_or_empty(path: &Path) -> Result<String, Fail> {
    if path.is_file() {
        read_text(path)
    } else {
        Ok(String::new())
    }
}

// The open task ids of a feature's tasks.md.
pub fn open_ids(d: &Path) -> Result<HashSet<String>, Fail> {
    let text = read_or_empty(&d.join("tasks.md"))?;
    // read whole, a rolled-over tasks.md's parts and the tasks that are files of their own too
    let files = l7r_records::features::task_view::of_dir(d);
    let text = if l7r_records::features::archive::tasks_parts::listed(&text).is_empty() {
        text
    } else {
        l7r_records::features::archive::tasks_parts::full(d)
    };
    Ok(open_in(&tasks::joined(
        &text,
        &l7r_records::features::task_view::lines(&files, true),
    )))
}

// The open task ids of a tasks.md's whole `text`.
fn open_in(text: &str) -> HashSet<String> {
    BOX.captures_iter(text)
        .map_while(Result::ok)
        .filter(|c| &c[1] == " ")
        .map(|c| c[2].to_owned())
        .collect()
}

// The rows of a feature's carry record.
pub fn rows(d: &Path) -> Result<Vec<Value>, Fail> {
    rows_in(&read_or_empty(&d.join(RECORD))?)
}

// The rows of a carry record's `text`.
fn rows_in(text: &str) -> Result<Vec<Value>, Fail> {
    text.lines()
        .filter(|l| !l7r_text::py_text::strip(l).is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| format!("json.decoder.JSONDecodeError: {e}")))
        .collect()
}

// The feature carried findings are filed into: the claims feature for a delta with no engine code, while it has an open task; the active one otherwise.
// PROCESS: RESEARCH_CLAIMS_CHECKED.carried_filed
pub fn target(root: &Path) -> Result<Option<PathBuf>, Fail> {
    if !touches_engine(root) {
        if let Some(claims) = crate::plan::resolve_feature(CLAIMS_FEATURE, root) {
            if !open_ids(&claims)?.is_empty() {
                return Ok(Some(claims));
            }
        }
    }
    Ok(crate::plan::active_feature(root))
}

// key -> its open task, for every key filed in the carry record of `target`, the feature carries are filed into.
pub fn filed(target: Option<&Path>) -> Result<HashMap<String, String>, Fail> {
    let Some(d) = target else {
        return Ok(HashMap::new());
    };
    let mut out = keyed(&rows(d)?, &open_ids(d)?);
    // ...and every key a landing filed onto `staging`, on its way to main: read beside the tree's own
    let (text, record) = staged::carried(d);
    for (k, task) in keyed(&rows_in(&record)?, &open_in(&text)) {
        out.entry(k).or_insert(task);
    }
    Ok(out)
}

// key -> its task, for every row of `rows` whose task is one of `live`.
fn keyed(rows: &[Value], live: &HashSet<String>) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for r in rows {
        let task = r.get("task").and_then(Value::as_str).unwrap_or_default();
        if !live.contains(task) {
            continue;
        }
        for k in r
            .get("keys")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            out.insert(k.as_str().unwrap_or_default().to_owned(), task.to_owned());
        }
    }
    out
}

fn ruled(d: &Path, ruling: &str) -> bool {
    rulings::text(d)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .any(|r| is(&r, "trigger", ruling))
}

fn file_into(text: &str, task: &str, keys: &[String], by: &str) -> Result<String, String> {
    for c in BOX.captures_iter(text).map_while(Result::ok) {
        if &c[2] != task {
            continue;
        }
        if &c[1] != " " {
            return Err(format!(
                "{task} is ticked; file into an open task, or leave T= off for a new one"
            ));
        }
        let whole = c.get(0).unwrap_or_else(|| unreachable!());
        let line = whole.as_str();
        return Ok(format!(
            "{}{}{}",
            &text[..whole.start()],
            carrying(line, keys, by),
            &text[whole.end()..]
        ));
    }
    Err(format!("no task {task} in tasks.md"))
}

// A new open task for the carried keys in the feature directory `d`, a file of its own: its path and its id, one past every id in `all`,
// the feature's tasks, and past those a filing in another tree has reserved.
fn new_task(
    d: &Path,
    all: &str,
    keys: &[String],
    ruling: &str,
) -> Result<(PathBuf, String), String> {
    let top = BOX
        .captures_iter(all)
        .map_while(Result::ok)
        .filter_map(|c| c[2][1..].parse::<u128>().ok())
        .chain(tasks::reserved(d))
        .max()
        .unwrap_or(0);
    let task = if lookup::is_home_dir(d) {
        format!("S{}", top + 1)
    } else {
        format!("T{:02}", top + 1)
    };
    let by = if ruling.is_empty() {
        "the claims gate (385 FR-013): findings on code the change left unchanged".to_owned()
    } else {
        format!("the round arbiter's ruling {ruling}: findings it carried")
    };
    let title = format!(
        "Carried by {by} - fix the code or the claim and re-check each: {}{LANDS_OPEN}",
        keys.join(", ")
    );
    Ok((task_view::open_new(d, &task, &title, "Map")?, task))
}

// The claims switch: `report` (absent, or no `claims` entry) or `clean`; a malformed file or entry closes to `clean`.
// PROCESS: RESEARCH_CLAIMS_CHECKED.switch_decides
pub fn claims_mode(root: &Path) -> String {
    let path = root.join("docs/settings/switches.json");
    if !path.is_file() {
        return "report".to_owned();
    }
    let Ok(Ok(data)) = read_text(&path).map(|t| serde_json::from_str::<Value>(&t)) else {
        return "clean".to_owned();
    };
    let state = match &data {
        Value::Object(m) => match m.get("claims") {
            None => Some(json!("report")),
            Some(c) if !super::index::truthy(Some(c)) => Some(json!("report")),
            Some(Value::Object(c)) => c.get("state").cloned(),
            Some(_) => return "clean".to_owned(),
        },
        _ => None,
    };
    match state.as_ref().and_then(Value::as_str) {
        Some(s @ ("report" | "clean")) => s.to_owned(),
        _ => "clean".to_owned(),
    }
}

// Why no carried finding is filed while the claims switch stands at `report`; None at `clean`.
fn refused_at_report(root: &Path) -> Option<String> {
    (claims_mode(root) == "report").then(|| "the claims switch is at report: a carried finding is a row of `make claims-report`, filed nowhere (feature 445); `make claims-clean REASON=` when the claims are closed out".to_owned())
}

// Where a carry named for `feature` and its `task` files: the feature's directory and the task, or the refusal naming what to do
// instead. Neither refusal depends on what is carried, so `make claims-carry` asks this before it reads a claim: a landing asks each
// feature of its batch in turn, and all but one of them are refused here.
// PROCESS: RESEARCH_CLAIMS_CHECKED.carried_filed
pub fn files_into(
    root: &Path,
    feature: &str,
    task: &str,
) -> Result<Result<(PathBuf, String), String>, Fail> {
    if let Some(why) = refused_at_report(root) {
        return Ok(Err(why));
    }
    // a task the map of moved tasks names is read where it stands now
    let moved = l7r_records::features::moved::moved_to(root, feature, task);
    let (feature, task) = moved
        .as_ref()
        .map_or((feature, task), |(f, t)| (f.as_str(), t.as_str()));
    let mut d = crate::plan::resolve_feature(feature, root);
    let here = target(root)?;
    let active = crate::plan::active_feature(root);
    if let (Some(dd), Some(h), Some(a)) = (&d, &here, &active) {
        if canon(dd) == canon(a) {
            d = Some(h.clone());
        }
    }
    let wrong = match (&d, &here) {
        (Some(dd), Some(h)) => canon(dd) != canon(h),
        _ => true,
    };
    if wrong {
        let moved = matches!((&here, &active), (Some(h), Some(a)) if canon(h) != canon(a));
        let place = if moved {
            "the claims feature's - this delta holds no engine code"
        } else {
            "the active task's"
        };
        let name = here.as_ref().map_or_else(
            || "none: `make task-start F=<n> T=<Txx>` first".to_owned(),
            |h| {
                h.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            },
        );
        return Ok(Err(format!(
            "a carried finding is filed only into {place} ({name}), not {feature}"
        )));
    }
    Ok(Ok((d.unwrap_or_default(), task.to_owned())))
}

// Files `keys` into the feature directory `d` that [`files_into`] gave; what was done, or the error naming what to do instead.
// PROCESS: RESEARCH_CLAIMS_CHECKED.carried_filed
pub fn carry(d: &Path, task: &str, keys: &[String], ruling: &str) -> Result<String, String> {
    if !ruling.is_empty() && !ruled(d, ruling) {
        let name = d.file_name().unwrap_or_default().to_string_lossy();
        return Err(format!("RULING={ruling} is no trigger ruled on in {name} - name the round arbiter's recorded ruling that carried these findings"));
    }
    if keys.is_empty() {
        return Ok("claims-carry: no carried finding is unfiled".to_owned());
    }
    file_keys(d, task, keys, ruling)
}

// The task line, or the title of a task's own file, `line` with `keys` carried into it by `by`.
fn carrying(line: &str, keys: &[String], by: &str) -> String {
    let (body, tail) = line
        .strip_suffix(LANDS_OPEN)
        .map_or((line, ""), |b| (b, LANDS_OPEN));
    format!("{body}; carried by {by}: {}{tail}", keys.join(", "))
}

// `keys` carried into the open `task` of the feature directory `d` where it stands: its own file, tasks.md or a rolled-over part, whose
// path it gives. `done` is the feature's archived tasks.
fn into_open(
    d: &Path,
    done: &str,
    task: &str,
    keys: &[String],
    ruling: &str,
) -> Result<PathBuf, String> {
    let own = task_view::file_of(d, task);
    let at = own.as_ref().map_or_else(
        || l7r_records::features::archive::tasks_parts::holding(d, task),
        |(path, _)| path.clone(),
    );
    let text = read_text(&at)?;
    let by = if ruling.is_empty() {
        "the claims gate (385 FR-013)".to_owned()
    } else {
        format!("the round arbiter's ruling {ruling}")
    };
    // a ticked task archived in tasks-done.md is ticked, not missing
    if tasks::archived(done, task) {
        return Err(format!(
            "{task} is ticked; file into an open task, or leave T= off for a new one"
        ));
    }
    let text = if own.is_some() {
        let faults = |why: Vec<String>| why.join("; ");
        let (fields, _) = task_file::split(&text).map_err(faults)?;
        let title = fields.iter().find(|(key, _)| *key == "title");
        let title = carrying(title.map_or("", |(_, title)| title), keys, &by);
        task_file::with_field(&text, "title", &title).map_err(faults)?
    } else {
        file_into(&text, task, keys, &by)?
    };
    std::fs::write(&at, text).map_err(fail)?;
    Ok(at)
}

// `keys` filed into feature directory `d`: into its open `task`, or a new one's own file where `task` is "" - the task and the carry
// record written; what was done. The landing replays a carry onto `staging` through it
// (`rust/gate/crates/land_run/src/carry_filed.rs`).
//
// # Errors
//
// A ticked or missing `task`, or a file that cannot be read or written.
pub fn file_keys(d: &Path, task: &str, keys: &[String], ruling: &str) -> Result<String, String> {
    let done = tasks::done_text(d)?;
    let (at, task) = if task.is_empty() {
        // the next id over every task, a rolled-over part's too
        let all = tasks::joined(&task_view::open_tasks(d), &done);
        new_task(d, &all, keys, ruling)?
    } else {
        (into_open(d, &done, task, keys, ruling)?, task.to_owned())
    };
    let mut row = Map::new();
    row.insert("task".into(), json!(task));
    row.insert("keys".into(), json!(keys));
    row.insert("utc".into(), json!(crate::record::repo::utc_now()));
    if !ruling.is_empty() {
        row.insert("ruling".into(), json!(ruling));
    }
    let line = crate::logs::one_line(&Value::Object(row)) + "\n";
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(d.join(RECORD))
        .map_err(fail)?;
    std::io::Write::write_all(&mut f, line.as_bytes()).map_err(fail)?;
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    Ok(format!("claims-carry: {} finding(s) filed into {name} {task}; commit {} and {RECORD} with the landing", keys.len(), at.strip_prefix(d).unwrap_or(&at).display()))
}

// The claim key a classified line names (the verdict padded to 14 characters, then `<key> - <note>`).
pub fn key_of(line: &str) -> String {
    let rest: String = line.chars().skip(14).collect();
    l7r_text::py_text::strip(rest.split(" - ").next().unwrap_or_default()).to_owned()
}

// key -> `<feature> <task>` for every DRIFTED claim whose text names an open task row naming its unit; key -> [`BY_ARBITER`] for
// every other DRIFTED claim the arbiter accepted.
// PROCESS: RESEARCH_CLAIMS_CHECKED.known_drift_recorded
pub fn known_drifts(
    cur: &Cur,
    index: &Index,
    root: &Path,
) -> Result<HashMap<String, String>, Fail> {
    let mut cand: Vec<(String, (String, String))> = Vec::new();
    for (key, v) in index {
        let found: Vec<(String, String)> = match cur.get(key) {
            Some(row) if is(v, "verdict", "DRIFTED") => TASK_NAMED
                .captures_iter(&row.claim.account)
                .map_while(Result::ok)
                .map(|c| {
                    let group = |i: usize| c.get(i).map_or("", |m| m.as_str());
                    let id = if group(3).is_empty() {
                        group(2)
                    } else {
                        group(3)
                    };
                    (key_for(group(1), id).to_owned(), id.to_owned())
                })
                .collect(),
            _ => Vec::new(),
        };
        if let Some(last) = found.last() {
            cand.push((key.clone(), last.clone()));
        }
    }
    let named: HashSet<&String> = cand.iter().map(|(k, _)| k).collect();
    let mut out: HashMap<String, String> = index
        .iter()
        .filter(|(k, v)| {
            !named.contains(k)
                && cur.contains(k)
                && is(v, "verdict", "DRIFTED")
                && field(v, "note").contains(ACCEPTED)
        })
        .map(|(k, _)| (k.clone(), BY_ARBITER.to_owned()))
        .collect();
    let mut boxes: HashMap<(String, String), String> = HashMap::new();
    for (key, (feat, task)) in cand {
        if let std::collections::hash_map::Entry::Vacant(slot) =
            boxes.entry((feat.clone(), task.clone()))
        {
            let specs = spec_glob(root, &feat, Some("tasks.md"));
            let found = match specs.first() {
                Some(p) => {
                    // the standalone tasks' home has no list
                    read_or_empty(p)?;
                    // read whole, a rolled-over tasks.md's parts too
                    let text =
                        l7r_records::features::task_view::open_tasks(p.parent().unwrap_or(p));
                    re(&format!(r"(?m)^- \[ \] {task} .*$"))
                        .find(&text)
                        .ok()
                        .flatten()
                        .map(|m| m.as_str().to_owned())
                }
                None => None,
            };
            slot.insert(found.unwrap_or_default());
        }
        let uid = key.rsplit_once('#').map_or(key.as_str(), |p| p.0);
        let tail = uid.split_once("::").map_or(uid, |p| p.1);
        let name = tail.rsplit_once('.').map_or(tail, |p| p.1);
        let row = &boxes[&(feat.clone(), task.clone())];
        let pat = re(&format!(r"(?<![\w.]){}(?!\w)", fancy_regex::escape(name)));
        if !row.is_empty() && pat.is_match(row).unwrap_or(false) {
            out.insert(key, format!("{feat} {task}"));
        } else if field(&index[&key], "note").contains(ACCEPTED) {
            out.insert(key, BY_ARBITER.to_owned());
        }
    }
    Ok(out)
}

// The directories of the features numbered `feat`, sorted, directly under `specs/` or under `specs/closed/features/`; with a
// `leaf`, that file of each that has it. The standalone tasks' home by their word, its file whether or not it is there.
pub fn spec_glob(root: &Path, feat: &str, leaf: Option<&str>) -> Vec<PathBuf> {
    if feat == STANDALONE {
        let home = l7r_records::features::spec_dir::dir(root, feat);
        return vec![leaf.map_or(home.clone(), |l| home.join(l))];
    }
    let prefix = format!("{feat}-");
    let mut out: Vec<PathBuf> = l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .filter(|d| l7r_records::features::py_name(d).starts_with(&prefix))
        .map(|d| leaf.map_or_else(|| d.clone(), |l| d.join(l)))
        .filter(|p| leaf.is_none() || p.exists())
        .collect();
    out.sort();
    out
}

// Every claim key a feature's `gm-review.jsonl` records as an admitted known drift.
pub fn recorded_known(root: &Path) -> Result<HashSet<String>, Fail> {
    let mut files: Vec<PathBuf> = l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .chain(spec_glob(root, STANDALONE, None))
        .map(|d| d.join("gm-review.jsonl"))
        .filter(|p| p.exists())
        .collect();
    files.sort();
    let mut out = HashSet::new();
    for f in files {
        known_in(&read_text(&f)?, &mut out)?;
    }
    // a drift is written with its task since S1526, beside the rulings
    let homes = l7r_records::features::feature_dirs(&root.join("specs")).into_iter();
    for home in homes.chain(spec_glob(root, STANDALONE, None)) {
        known_in(&rulings::text(&home), &mut out)?;
    }
    // ...and every row a landing filed onto `staging`, on its way to main
    for text in staged::gm_reviews(root) {
        known_in(&text, &mut out)?;
    }
    Ok(out)
}

// Every claim key a `gm-review.jsonl`'s `text` records as an admitted known drift, put in `out`.
fn known_in(text: &str, out: &mut HashSet<String>) -> Result<(), Fail> {
    for ln in super::units::splitlines(text) {
        let Ok(r) = serde_json::from_str::<Value>(&ln) else {
            continue;
        };
        let r = r.as_object().ok_or("AttributeError: 'get'")?;
        let claim = r.get("claim");
        if r.get("kind").and_then(Value::as_str) == Some(KNOWN_KIND) && super::index::truthy(claim)
        {
            out.insert(claim.map(crate::record::bundle::py_str).unwrap_or_default());
        }
    }
    Ok(())
}

// (owed refusals, introduced, pre-existing, carried (key, line)).
pub type Classified = (Vec<String>, Vec<String>, Vec<String>, Vec<(String, String)>);

// What the gate reads of a tree: the rows now and the index.
pub struct Reading {
    pub cur: Cur,
    pub index: Index,
}

// (owed refusals, introduced, pre-existing, carried) at `root` against the base a hand-in names, else the merge base with
// the branch work is compared with (`l7r_gate_core::delta_base`), else HEAD.
pub fn classified(root: &Path, at: &Reading) -> Result<Classified, Fail> {
    let store = super::landing::store(root)?;
    let due = owed(
        &at.cur,
        &at.index,
        Some(&root.join("research").join("questions")),
        Some(&store),
    )?;
    // a rebuilt file's old claims wait on what is owed under its `as` paths
    let owed_keys: Vec<String> = due.iter().map(|(k, _)| k.clone()).collect();
    // at a hand-in, the base it names: a finding on another task's staged code below it is not the work's
    let hand_in = l7r_gate_core::delta_base::named(root);
    let mut mb = hand_in
        .clone()
        .unwrap_or_else(|| l7r_gate_core::delta_base::of(root));
    if mb.is_empty() {
        l7r_text::py_text::strip(&git(root, &["rev-parse", "HEAD"])).clone_into(&mut mb);
    }
    let base_index = if mb.is_empty() {
        Index::new()
    } else {
        let text = git(root, &["show", &format!("{mb}:{INDEX}")]);
        let parsed = serde_json::from_str::<Value>(if text.is_empty() { "{}" } else { &text });
        let parsed = parsed.map_err(|e| format!("json.decoder.JSONDecodeError: {e}"));
        let parsed = parsed?;
        parsed.as_object().cloned().ok_or("AttributeError: 'get'")?
    };
    let tmp = super::temp_dir("base");
    std::fs::create_dir_all(&tmp).map_err(fail)?;
    let judged = (|| -> Result<_, Fail> {
        let pairs = if mb.is_empty() {
            Vec::new()
        } else {
            base_tree(root, &mb, &tmp)?;
            super::scope::all_units(&tmp, true)?
        };
        let cores: HashMap<String, String> = pairs
            .iter()
            .map(|(u, _)| (u.uid(), u.core.clone()))
            .collect();
        let texts: HashMap<String, String> = pairs
            .iter()
            .flat_map(|(u, _)| u.claims.iter().map(|c| (u.key(c), c.normalized())))
            .collect();
        let uids: HashSet<String> = cores.keys().cloned().collect();
        // the base index's rows of `.py` units are of units no longer read: none is in `uids`, so `unported` never asks whether
        // one is gone
        let before = super::ports::Before {
            index: &base_index,
            uids: &uids,
            texts: &texts,
            owed: &owed_keys,
        };
        let map = super::ports::load(root)?;
        let unported =
            super::ports::unported(&at.cur, &at.index, &before, &map, &mut every_unit_gone);
        let answered = super::index::answered(&at.cur, &at.index, root)?;
        let deferred = load_deferred(&root.join(super::index::DEFERRED))?;
        let qdir = tmp.join("research").join("questions");
        // ...and at a hand-in an owed claim the work leaves as the base held it is the landing's to ask
        let due = if hand_in.is_some() && !due.is_empty() {
            let rows = super::index::rows_of(pairs.clone(), &qdir)?;
            let base = super::hand_in::Base {
                rows: &rows,
                index: &base_index,
                tree: &tmp,
            };
            super::hand_in::split(root, due, &at.cur, &at.index, &base)
        } else {
            (due, Vec::new())
        };
        let judged = classify(
            &at.cur,
            &at.index,
            &Base {
                index: &base_index,
                cores: &cores,
                qdir: &qdir,
                deferred: &deferred,
                answered: &answered,
            },
        )?;
        Ok((judged, unported, due))
    })();
    let ((intro, mut pre, carried), unported, (due, left)) = judged?;
    let mut refuse: Vec<String> = due
        .into_iter()
        .map(|(k, why)| format!("owed ({why}): {k}"))
        .collect();
    // said as the base's, never as `owed (`: the first pass reads that as the builder's to cure (`claims_wait::claims_cure`)
    pre.extend(left.into_iter().map(|(k, why)| {
        format!("owed below the hand-in base, the landing's to ask (461 T40; {why}): {k}")
    }));
    refuse.extend(unported);
    Ok((refuse, intro, pre, carried))
}

// (key, refusal) for every open finding `make claims-report` lists: what the gate refuses at `clean`.
pub fn open_lines(root: &Path, at: &Reading) -> Result<Vec<(String, String)>, Fail> {
    let rows = live_rows(&at.cur, &at.index);
    // a finding its relabel answered is not open
    let answered = super::index::answered(&at.cur, &at.index, root)?;
    Ok(open_findings(&rows, &load_deferred(&root.join(super::index::DEFERRED))?)?
        .into_iter()
        .filter(|(_, k, _)| !answered.contains(k))
        .map(|(v, k, note)| {
            let cut: String = note.chars().take(160).collect();
            let line = format!("open ({v}): {k} - {cut} - fix it or its claim here: `make claims-bundle UNITS=\"{k}\"`");
            (k, line)
        })
        .collect())
}

// (refusals, warnings) for the push. Owed and unported claims are always refused. Introduced findings, carried ones not yet filed
// and unrecorded known drifts are warned of with the claims switch at `report` and refused at `clean`, where every other open
// finding is refused too.
// PROCESS: RESEARCH_CLAIMS_CHECKED.owed_refused
// PROCESS: RESEARCH_CLAIMS_CHECKED.switch_decides
// PROCESS: RESEARCH_CLAIMS_CHECKED.introduced_refused
// PROCESS: RESEARCH_CLAIMS_CHECKED.known_drift_recorded
pub fn gate(root: &Path, at: &Reading) -> Result<(Vec<String>, Vec<String>), Fail> {
    let (refuse, intro, pre, carried) = classified(root, at)?;
    let known = known_drifts(&at.cur, &at.index, root)?;
    let (revealed, intro): (Vec<String>, Vec<String>) = intro
        .into_iter()
        .partition(|x| known.contains_key(&key_of(x)));
    let done_known = recorded_known(root)?;
    let unrecorded: Vec<&String> = revealed
        .iter()
        .filter(|x| known[&key_of(x)] != BY_ARBITER && !done_known.contains(&key_of(x)))
        .collect();
    let mut pre = pre;
    pre.extend(
        revealed
            .iter()
            .filter(|x| !unrecorded.contains(x))
            .map(|x| format!("known drift ({}): {x}", known[&key_of(x)])),
    );
    let d = target(root)?;
    let done = filed(d.as_deref())?;
    let dname = d.as_ref().map(|p| {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    });
    let how = dname.as_ref().map_or_else(
        || "`make task-start F=<n> T=<Txx>`, then `make claims-carry F=<n>`".to_owned(),
        |n| {
            format!(
                "`make claims-carry F={}`",
                n.split('-').next().unwrap_or_default()
            )
        },
    );
    let mut flagged: Vec<String> = intro.iter().map(|x| format!("introduced: {x}")).collect();
    flagged.extend(carried.iter().filter(|(k, _)| !done.contains_key(k)).map(|(_, line)| format!("carry: {line} - a finding on code the change left unchanged: file it with {how} (make land files it itself)")));
    flagged.extend(unrecorded.iter().map(|x| format!("known: {x} - a known drift ({}) to record with its task: `make claims-known` (make land runs it)", known[&key_of(x)])));
    let warn: Vec<String> = carried
        .iter()
        .filter(|(k, _)| done.contains_key(k))
        .map(|(k, line)| {
            format!(
                "carried ({} {}): {line}",
                dname.clone().unwrap_or_default(),
                done[k]
            )
        })
        .collect();
    let pre_lines: Vec<String> = pre.iter().map(|x| format!("pre-existing: {x}")).collect();
    if claims_mode(root) == "report" {
        let mut w = flagged;
        w.extend(pre_lines);
        w.extend(warn);
        return Ok((refuse, w));
    }
    let mut named: BTreeSet<String> = intro.iter().map(|x| key_of(x)).collect();
    named.extend(carried.iter().map(|(k, _)| k.clone()));
    named.extend(revealed.iter().map(|x| key_of(x)));
    let listed: Vec<String> = open_lines(root, at)?
        .into_iter()
        .filter(|(k, _)| !named.contains(k) || done.contains_key(k))
        .map(|(_, l)| l)
        .collect();
    let mut r = refuse;
    r.extend(flagged);
    r.extend(listed);
    let mut w = pre_lines;
    w.extend(warn);
    Ok((r, w))
}

// `make claims-known`: each known drift the gate would refuse unrecorded, written as a row with its task ([`rulings`]); the lines
// written.
// PROCESS: GM_REVIEW_AFTER_LANDING.rows_by_tool
// PROCESS: RESEARCH_CLAIMS_CHECKED.known_drift_recorded
pub fn record_known(root: &Path, at: &Reading) -> Result<Vec<String>, Fail> {
    let (refuse, _) = gate(root, at)?;
    let mut written = Vec::new();
    let found = refuse
        .iter()
        .filter_map(|l| KNOWN_LINE.captures(l).ok().flatten());
    for m in found {
        let (key, feat, task) = (key_of(&m[1]), m[2].to_owned(), m[3].to_owned());
        let finding: String = l7r_text::py_text::strip(&m[1]).chars().take(400).collect();
        for spec in spec_glob(root, &feat, None).into_iter().take(1) {
            let row = json!({"kind": KNOWN_KIND, "claim": key, "task": task, "finding": finding, "utc": crate::record::repo::utc_now()});
            rulings::append(&spec, &row, &l7r_text::pyjson::dumps(&row, None, false))?;
            let name = spec.file_name().unwrap_or_default().to_string_lossy();
            written.push(format!("{name} {task}: {key}"));
        }
    }
    Ok(written)
}

#[cfg(test)]
mod more;
mod staged;
// Whether a unit the base held is gone from the tree: always, since `unported` asks it of a `.py` unit alone and no `.py` unit is
// read at the base.
fn every_unit_gone(_: &str) -> bool {
    true
}

#[cfg(test)]
mod tests;
