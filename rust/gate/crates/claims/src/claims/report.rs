// The report and the push's reading of the index: counts by verdict, the open findings, the form check, and whether a finding is
// introduced, pre-existing or carried against the base: the merge base with origin/main, or the one a hand-in names.

#![expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "Python's `str.endswith`, which this port keeps, is case-sensitive"
)]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_os::spawn;
use serde_json::Value;

use super::bundle::{cited_pages, read_pages};
use super::grammar::GRAMMAR;
use super::index::{
    field, is, live_rows, load_map, owed, research_fp, Cur, Index, Store, QUESTIONS,
};
use super::reply::{FINDINGS, VERDICTS};
use super::units::Pair;
use crate::record::repo::{fail, git, Fail};
use crate::record::units::re;

// A constant's name as a decision names it.
static CONSTANT: LazyLock<Regex> = LazyLock::new(|| re(r"\b[A-Z][A-Z0-9_]{2,}\b"));
static CONSTANT_WHOLE: LazyLock<Regex> = LazyLock::new(|| re(r"\A(?:\b[A-Z][A-Z0-9_]{2,}\b)\z"));
// This module's patterns, for the command's start to compile side by side ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 2] = [&CONSTANT, &CONSTANT_WHOLE];
// What the base read needs: the engine, the procedure documents with the parts each is read whole from, and the questions. Every path
// that holds claimed units must be here: of one left out the base holds no unit, and a finding on its unchanged code would read as
// INTRODUCED where it is pre-existing. The push's claims gate keeps a list of its own (`push::judges` in the `cohort` crate), and a path
// that holds claimed units belongs in both.
pub const BASE_PATHS: [&str; 9] = [
    "l7r",
    // the map data, where the base has it behind the link `l7r/diagram` (`l7r_text::map_data`)
    "map-data",
    "rust",
    "docs/guidance/maps/buildings.md",
    "docs/guidance/maps/buildings",
    "docs/guidance/maps/building-programs.md",
    "docs/guidance/maps/building-programs",
    "docs/buildings",
    QUESTIONS,
];

// Every coverage failure: a unit with no claim own or inherited, a claim that does not parse, a pointer to no question file.
// PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
pub fn coverage(units: &[Pair], questions: &HashSet<String>) -> Vec<String> {
    let found = form_problems(units, questions).into_iter();
    found.map(|(_, said)| said).collect()
}

// The same failures, each with the file it stands in: the file is carried beside the wording, never read back out of it.
// PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
fn form_problems(units: &[Pair], questions: &HashSet<String>) -> Vec<(String, String)> {
    let mut problems = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for (unit, module_errors) in units {
        let place = format!("{}:{} {}", unit.path, unit.lineno, unit.qualname);
        let mut found = Vec::new();
        for err in module_errors {
            if seen.insert((unit.path.clone(), err.clone())) {
                found.push(format!("{} module docstring: {err}", unit.path));
            }
        }
        found.extend(unit.errors.iter().map(|e| format!("{place}: {e}")));
        if unit.claims.is_empty() && unit.errors.is_empty() {
            let what = if unit.kind == "section" {
                "a `<!-- Research: <label> - <backing> -->` comment"
            } else {
                "a `Research:` claim (own, or in its module docstring)"
            };
            found.push(format!("{place}: no claim - add {what}"));
        }
        for claim in &unit.claims {
            // every page the claim cites, its account's too, as its bundle reads them
            for name in cited_pages(claim) {
                if !questions.contains(&name) {
                    found.push(format!("{place}: `{QUESTIONS}/{name}` names no question file (find it with a glob on its heading id; `make fragment-move` renames)"));
                }
            }
        }
        problems.extend(found.into_iter().map(|said| (unit.path.clone(), said)));
    }
    problems
}

// The question files' names under `root`.
pub fn question_names(root: &Path) -> HashSet<String> {
    std::fs::read_dir(root.join(QUESTIONS))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".html"))
        .collect()
}

// Each form problem whose file the branch's commits change since the merge base with the branch
// work is compared with (`l7r_gate_core::delta_base`); a form is fixed, never carried. At a
// hand-in, the changed files are those the working tree changes against the base it names: the branch's commits would name every staged
// batch's files and none of the builder's own uncommitted ones.
// PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
pub fn delta_form_problems(root: &Path, pairs: &[Pair]) -> Vec<String> {
    let diff = match l7r_gate_core::delta_base::named(root) {
        Some(_) => super::carry::delta_paths(root).join("\n"),
        None => git(
            root,
            &[
                "diff",
                "--name-only",
                &l7r_gate_core::delta_base::range(root),
            ],
        ),
    };
    // a split procedure document's part changed is its document changed, whose path its sections' problems name
    let heads: Vec<String> = diff
        .split_whitespace()
        .filter_map(l7r_gate_core::split_doc::head_of)
        .collect();
    let changed: HashSet<&str> = diff
        .split_whitespace()
        .chain(heads.iter().map(String::as_str))
        .collect();
    if changed.is_empty() {
        return Vec::new();
    }
    form_problems(pairs, &question_names(root))
        .into_iter()
        .filter(|(path, _)| changed.contains(path.as_str()))
        .map(|(_, x)| format!("{x} - the claims grammar: {GRAMMAR}"))
        .collect()
}

// The units and single claims whose findings are DEFERRED (`docs/settings/claims-deferred.json`), or none.
pub fn load_deferred(path: &Path) -> Result<HashSet<String>, Fail> {
    let doc = Value::Object(load_map(path)?);
    let mut out = HashSet::new();
    for part in ["units", "keys"] {
        out.extend(
            doc.get(part)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned)),
        );
    }
    Ok(out)
}

// A MISLABELED finding its claim's relabel answered ([`super::index::relabel_answered`]), as the report counts it.
pub const ANSWERED: &str = "ANSWERED";

// A finding's verdict as the report shows it: DEFERRED where it or its unit is deferred, else its own.
pub fn shown(key: &str, verdict: &str, deferred: &HashSet<String>) -> String {
    let unit = key.rsplit_once('#').map_or(key, |p| p.0);
    if FINDINGS.contains(&verdict) && (deferred.contains(key) || deferred.contains(unit)) {
        "DEFERRED".to_owned()
    } else {
        verdict.to_owned()
    }
}

// A row's verdict; an error where it has none, or one that is no string.
pub fn verdict_of(v: &Value) -> Result<&str, Fail> {
    match v.get("verdict") {
        Some(Value::String(s)) => Ok(s),
        Some(other) => Err(format!("TypeError: a verdict {other}")),
        None => Err("KeyError: 'verdict'".to_owned()),
    }
}

// (verdict as shown, key, note), sorted by key, for every finding but the deferred and an UNCLAIMED whose decision a claim now covers;
// the callers leave out those a relabel answered.
// PROCESS: RESEARCH_CLAIMS_CHECKED.switch_decides
pub fn open_findings(
    rows: &Index,
    deferred: &HashSet<String>,
) -> Result<Vec<(String, String, String)>, Fail> {
    let mut keys: Vec<&String> = rows.keys().collect();
    keys.sort();
    let claimed = in_step_constants(rows);
    let mut out = Vec::new();
    for k in keys {
        let v = &rows[k.as_str()];
        let verdict = shown(k, verdict_of(v)?, deferred);
        if verdict == "IN-STEP"
            || verdict == "DEFERRED"
            || (verdict == "UNCLAIMED" && names_claimed(k, &claimed))
        {
            continue;
        }
        out.push((verdict, k.clone(), field(v, "note").to_owned()));
    }
    Ok(out)
}

// (path, NAME) of each constant whose every claim stands IN-STEP.
pub fn in_step_constants(rows: &Index) -> HashSet<(String, String)> {
    let mut seen: HashMap<(String, String), bool> = HashMap::new();
    for (k, v) in rows {
        let (path, rest) = k.split_once("::").unwrap_or((k, ""));
        let name = rest.split_once('#').map_or(rest, |p| p.0);
        if CONSTANT_WHOLE.is_match(name).unwrap_or(false) && !is(v, "verdict", "UNCLAIMED") {
            let e = seen
                .entry((path.to_owned(), name.to_owned()))
                .or_insert(true);
            *e = *e && is(v, "verdict", "IN-STEP");
        }
    }
    seen.into_iter()
        .filter(|(_, ok)| *ok)
        .map(|(k, _)| k)
        .collect()
}

// Whether an UNCLAIMED decision names a constant of its own file whose claims stand IN-STEP.
pub fn names_claimed(key: &str, claimed: &HashSet<(String, String)>) -> bool {
    let (path, rest) = key.split_once("::").unwrap_or((key, ""));
    let decision = rest.split_once('#').map_or("", |p| p.1);
    CONSTANT
        .find_iter(decision)
        .map_while(Result::ok)
        .any(|n| claimed.contains(&(path.to_owned(), n.as_str().to_owned())))
}

// `text` padded with spaces to 14 characters.
pub fn padded(text: &str) -> String {
    let n = text.chars().count();
    format!("{text}{}", " ".repeat(14usize.saturating_sub(n)))
}

// Counts by verdict, the owed count, then the open findings (with `show_deferred`, the deferred and the answered too) and every
// UNRESEARCHED claim.
pub fn report(
    cur: &Cur,
    index: &Index,
    qdir: &Path,
    store: &Store,
    deferred: &HashSet<String>,
    show_deferred: bool,
) -> Result<String, Fail> {
    let rows: Index = live_rows(cur, index)
        .into_iter()
        .filter(|(_, v)| v.get("verdict").is_some())
        .collect();
    let due = owed(cur, index, Some(qdir), Some(store))?;
    // a MISLABELED its relabel answered is counted apart and not listed: the report lists what stands
    let root = qdir.parent().and_then(Path::parent).unwrap_or(qdir);
    let answered = super::index::answered(cur, &rows, root)?;
    let seen = |k: &str, v: &Value| -> Result<String, Fail> {
        Ok(if answered.contains(k) {
            ANSWERED.to_owned()
        } else {
            shown(k, verdict_of(v)?, deferred)
        })
    };
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (k, v) in &rows {
        *counts.entry(seen(k, v)?).or_default() += 1;
    }
    let count = |v: &str| counts.get(v).copied().unwrap_or(0);
    let tally: Vec<String> = VERDICTS
        .iter()
        .chain(&["DEFERRED", ANSWERED])
        .filter(|v| count(v) > 0)
        .map(|v| format!("{v} {}", count(v)))
        .collect();
    let tally = if tally.is_empty() {
        "no verdicts yet".to_owned()
    } else {
        tally.join(", ")
    };
    let mut lines = vec![format!(
        "claims: {} in scope; {tally}; owed {}",
        cur.len(),
        due.len()
    )];
    if show_deferred {
        let mut keys: Vec<&String> = rows.keys().collect();
        keys.sort();
        for key in keys {
            let v = &rows[key.as_str()];
            let verdict = seen(key, v)?;
            if verdict != "IN-STEP" {
                lines.push(format!(
                    "  {} {key} - {}",
                    padded(&verdict),
                    field(v, "note")
                ));
            }
        }
    } else {
        for (verdict, key, note) in open_findings(&rows, deferred)? {
            if !answered.contains(&key) {
                lines.push(format!("  {} {key} - {note}", padded(&verdict)));
            }
        }
    }
    if count(ANSWERED) > 0 && !show_deferred {
        lines.push(format!(
            "({} MISLABELED findings answered by their claim's relabel not listed: make claims-report ALL=1 lists them)",
            count(ANSWERED)
        ));
    }
    if count("DEFERRED") > 0 && !show_deferred {
        lines.push(format!(
            "({} DEFERRED findings not listed: make claims-report ALL=1 lists them)",
            count("DEFERRED")
        ));
    }
    let mut unres: Vec<&String> = cur
        .iter()
        .filter(|r| r.claim.backing == "UNRESEARCHED")
        .map(|r| &r.key)
        .collect();
    unres.sort();
    if !unres.is_empty() {
        lines.push(format!(
            "UNRESEARCHED claims (the open research): {}",
            unres.len()
        ));
        lines.extend(unres.iter().map(|k| format!("  {k}")));
    }
    Ok(lines.join("\n"))
}

// The engine, procedures and questions at `base`, extracted under `into`.
pub fn base_tree(root: &Path, base: &str, into: &Path) -> Result<(), Fail> {
    // which of the paths the base holds, asked of one `git ls-tree` rather than a process a path; `git archive` fails whole on one
    // missing pathspec, so only these are archived
    let mut list = Command::new("git");
    list.arg("-C")
        .arg(root)
        .args(["ls-tree", "--name-only", base, "--"])
        .args(BASE_PATHS);
    let listed = spawn::output(&mut list)
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let present: Vec<&str> = BASE_PATHS
        .iter()
        .copied()
        .filter(|p| listed.lines().any(|l| l == *p))
        .collect();
    if !present.is_empty() {
        let mut pack = Command::new("git");
        pack.arg("-C")
            .arg(root)
            .args(["archive", "--format=tar", base, "--"])
            .args(&present);
        let archive = spawn::output(&mut pack).map_err(fail)?;
        if !archive.status.success() {
            return Err(format!(
                "RuntimeError: claims: the base tree could not be read at {base}: {}",
                l7r_text::py_text::strip(&String::from_utf8_lossy(&archive.stderr))
            ));
        }
        let tar = into.join("base.tar");
        std::fs::write(&tar, &archive.stdout).map_err(fail)?;
        let mut unpack = Command::new("tar");
        // what tar has to say goes to the session, as it did
        unpack
            .arg("-xf")
            .arg(&tar)
            .arg("-C")
            .arg(into)
            .stderr(Stdio::inherit());
        spawn::output(&mut unpack).map_err(fail)?;
    }
    std::fs::create_dir_all(into.join("l7r/diagram/hamletgen")).map_err(fail)
}

// What `classify` judges against: the base's index, cores and questions, the deferred and the answered.
pub struct Base<'a> {
    pub index: &'a Index,
    pub cores: &'a HashMap<String, String>,
    pub qdir: &'a Path,
    pub deferred: &'a HashSet<String>,
    pub answered: &'a HashSet<String>,
}

// (introduced, pre-existing, carried (key, line)).
pub type Judged = (Vec<String>, Vec<String>, Vec<(String, String)>);

// (introduced, pre-existing, carried) findings.
// PROCESS: RESEARCH_CLAIMS_CHECKED.introduced_refused
// PROCESS: RESEARCH_CLAIMS_CHECKED.carried_filed
pub fn classify(cur: &Cur, index: &Index, base: &Base) -> Result<Judged, Fail> {
    let head_uids = cur.uids();
    let gone_cores: HashSet<&str> = base
        .cores
        .iter()
        .filter(|(u, _)| !head_uids.contains(*u))
        .map(|(_, c)| c.as_str())
        .collect();
    let mut memo = HashMap::new();
    let (mut intro, mut pre, mut carried) = (Vec::new(), Vec::new(), Vec::new());
    let rows: BTreeMap<String, Value> = live_rows(cur, index).into_iter().collect();
    for (key, v) in &rows {
        let verdict = verdict_of(v)?;
        if !FINDINGS.contains(&verdict)
            || base.answered.contains(key)
            || shown(key, verdict, base.deferred) == "DEFERRED"
        {
            continue;
        }
        // a row re-keyed when its Python unit became a Rust one (`ports.rs`) is looked up at the base under its old key
        let was = base.index.get(key).or_else(|| {
            v.get("ported")
                .and_then(Value::as_str)
                .and_then(|k| base.index.get(k))
        });
        let line = format!("{} {key} - {}", padded(verdict), field(v, "note"));
        if was
            .and_then(|w| w.get("verdict"))
            .and_then(Value::as_str)
            .is_some_and(|w| FINDINGS.contains(&w))
        {
            pre.push(line);
            continue;
        }
        let same_claim = was.is_some_and(|w| {
            super::index::truthy(w.get("claim")) && w.get("claim") == v.get("claim")
        });
        if super::index::truthy(v.get("outside")) && (verdict == "UNCLAIMED" || same_claim) {
            carried.push((key.clone(), line));
            continue;
        }
        let uid = key.rsplit_once('#').map_or(key.as_str(), |p| p.0);
        let core = field(v, "core");
        let row = cur.get(key);
        if let Some(was) = was {
            if row.is_some_and(|r| is(was, "code", &r.code)) {
                carried.push((key.clone(), line));
            } else {
                intro.push(line);
            }
            continue;
        }
        let research_changed = match row {
            Some(r) => {
                research_fp(&read_pages(&r.claim, base.qdir), base.qdir, &mut memo)? != r.research
            }
            None => false,
        };
        let same_core = base.cores.get(uid).is_some_and(|c| c == core);
        if same_core && research_changed {
            carried.push((key.clone(), line));
        } else {
            let code_changed = !(same_core || gone_cores.contains(core));
            if code_changed || research_changed {
                intro.push(line);
            } else {
                pre.push(line);
            }
        }
    }
    Ok((intro, pre, carried))
}

// A notice for each NEW unit whose only claim is its module's inherited `NONE`.
pub fn inherited_none(cur: &Cur, due: &[(String, String)]) -> Vec<String> {
    due.iter()
        .filter(|(k, why)| why == "new" && cur.get(k).is_some_and(|r| r.unit.inherited && r.claim.backing == "NONE"))
        .map(|(k, _)| {
            let uid = cur.get(k).map(super::index::Row::uid).unwrap_or_default();
            format!("claims-owed: {uid} is new and carries only its module's NONE - if it decides anything about the place, give it its own `Research:` line before the check")
        })
        .collect()
}

// The claim keys a `sep`-separated `text` names, a label's own separator joined back into the longest run that is a known key.
pub fn split_keys(text: &str, sep: char, known: &dyn Fn(&str) -> bool) -> Vec<String> {
    let parts: Vec<&str> = text.split(sep).collect();
    let mut keys = Vec::new();
    let mut i = 0;
    let joined = |a: usize, b: usize| parts[a..b].join(&sep.to_string());
    while i < parts.len() {
        let j = (i + 1..=parts.len())
            .rev()
            .find(|&j| known(l7r_text::py_text::strip(&joined(i, j))))
            .unwrap_or(i + 1);
        let key = joined(i, j);
        let key = l7r_text::py_text::strip(&key);
        if !key.is_empty() {
            keys.push(key.to_owned());
        }
        i = j;
    }
    keys
}

#[cfg(test)]
mod tests;
