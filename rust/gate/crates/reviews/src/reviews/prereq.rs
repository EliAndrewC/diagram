//! May a settlement-review be dispatched now? Feature 240's decisions (ported from `scripts/reviews/review_prereq.py`, feature 449
//! T89). Before a review is dispatched, four things are asked of the RECORD, each decidable without reading a word of prose: FR-003
//! every finding the map's last verdict raised is dispositioned; FR-004 a review of FIXES does not overlap an unfinished gate; FR-005
//! every map the review will read is current with the engine and whole; FR-006 a measured figure the dispatch quotes resolves to a
//! record. And the reviewer's two calls: the paired gate's state, and the verdict record, the review's last act.
//!
//! `l7r-gate reviews prereq <check|accept|recorded|gate-state|verdict|named|content-key> --clone DIR [...]`. The generation cache's
//! answer is `l7r_gate_pool::is_current`, asked in process and read-only (feature 449 T221; `gencache.is_current` through
//! `scripts/bundle_door.py` before it, `ask:449-T89-reviews`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use super::owed::{owed, pool_map_names};
use super::{py_path, reply};
use crate::cohort::truthy;
use crate::record::args::{parse_with, Parsed, Spec};
use crate::record::bundle::{head, py_repr, py_str};
use crate::Reply;
use l7r_gate_pool::{walk, Walk, LIVE};
use l7r_shared::guards::event_log_hooks::common_git_dir;

const VERDICTS: [&str; 3] = ["PASS", "NEEDS-WORK", "NOT-REVIEWABLE"];
const ARTIFACTS: [&str; 4] = [".json", ".svg", ".png", ".html"];
const GATE_TARGETS: [&str; 4] = ["done", "verify", "maps", "test-full"];
const NR: &str = "NOT-REVIEWABLE";

fn re(pattern: &str) -> Regex {
    l7r_shared::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static BACKTICKS: LazyLock<Regex> = LazyLock::new(|| re(r"`[^`\n]*`"));
static KEY: LazyLock<Regex> = LazyLock::new(|| re(r"\bm:([a-z0-9][a-z0-9-]*)\b"));
/// Feature 239's dated one-shot label, read as the spec lint reads it (461 T185: its `CLAUSE_END` and `ONE_SHOT_LABEL` in
/// `l7r_gate_checks`' `spec_figures.rs`, copied - this crate builds on no checks crate): it labels the sentence or clause it stands
/// in, and no clause ends inside it, so `(observed <date>; method: <how>)` labels the clause it closes.
static ONE_SHOT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bobserved \d{4}-\d{2}-\d{2}\b[^.!?\n]*?method|\bmethod\b[^.!?\n]*?\bobserved \d{4}-\d{2}-\d{2}\b",
    )
});
/// Where a figure's own sentence or clause ends: a sentence's stop, a semicolon, or the start of the next list item.
static CLAUSE_END: LazyLock<Regex> =
    LazyLock::new(|| re(r"[.!?;](?=\s)|\n(?=[ \t]*(?:[-*+]|\d+\.)\s)"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"-?\d[\d,]*(?:\.\d+)?"));
static PARAGRAPH: LazyLock<Regex> = LazyLock::new(|| re(r"\n\s*\n"));
static UNIT: LazyLock<Regex> = LazyLock::new(|| re(r"\bUNIT:\s*([a-z][a-z0-9-]*)"));
static UNIT_SNAPSHOT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"review-snapshot/((?:settlement-review|building-review|glyph-check|size-audit|fix-check)--[a-z0-9-]+)",
    )
});

/// `_read_json`: the file's JSON, or None where it is unreadable or not JSON.
fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.as_object().and_then(|m| m.get(k))
}

fn text_of(v: &Value, k: &str, default: &str) -> String {
    get(v, k).map_or(default.to_owned(), py_str)
}

fn is(v: &Value, k: &str) -> bool {
    get(v, k).is_some_and(truthy)
}

/// The review state is the clone's, in its COMMON git directory, whichever tree of it asks (451 T275): a linked worktree's `.git` is a
/// file, and joined onto it every verdict, snapshot and pairing record was passed over.
fn verdict_dir(clone: &Path) -> PathBuf {
    common_git_dir(clone).join("review-verdicts")
}

fn disposition_dir(clone: &Path) -> PathBuf {
    common_git_dir(clone).join("review-dispositions")
}

/// The map's most recent verdict record, or None when no review has recorded one.
fn latest_verdict(clone: &Path, name: &str) -> Option<Value> {
    let rec = read_json(&verdict_dir(clone).join(format!("{name}.json")))?;
    let known = get(&rec, "verdict")
        .and_then(Value::as_str)
        .is_some_and(|v| VERDICTS.contains(&v));
    (rec.is_object() && known).then_some(rec)
}

/// The engine key a verdict's findings answer to: the one it carried from, on a NOT-REVIEWABLE verdict that carried some.
fn round_key(verdict: &Value) -> String {
    if get(verdict, "verdict") == Some(&json!(NR)) && is(verdict, "carried_from") {
        text_of(verdict, "carried_from", "")
    } else {
        text_of(verdict, "engine_key", "")
    }
}

/// The items of a JSON list (`list(x)`), none for anything else.
fn items(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// Finding ids `make review-accept` dispositioned for the verdict whose engine key is `key` (FR-003; feature 261).
fn accepted_ids(clone: &Path, name: &str, key: &str) -> BTreeSet<String> {
    let rec =
        read_json(&disposition_dir(clone).join(format!("{name}.json"))).unwrap_or(Value::Null);
    items(get(&rec, "accepted"))
        .iter()
        .filter(|i| {
            i.is_object()
                && is(i, "finding")
                && text_of(i, "reason", "").split_whitespace().count() >= 2
                && (key.is_empty() || (is(i, "round") && key.starts_with(&text_of(i, "round", ""))))
        })
        .map(|i| text_of(i, "finding", ""))
        .collect()
}

/// Every entry of every feature's `measurements.json`, each carrying its own key.
fn measurement_records(clone: &Path) -> Vec<Value> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(clone.join("specs"))
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.path().join("measurements.json"))
                .filter(|p| p.exists())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        if let Some(Value::Object(data)) = read_json(&path) {
            for (key, entry) in data {
                if let Value::Object(mut e) = entry {
                    e.insert("key".to_owned(), json!(key));
                    out.push(Value::Object(e));
                }
            }
        }
    }
    out
}

/// The findings a verdict leaves to be dispositioned: its own, or a NOT-REVIEWABLE verdict's carried ones (and its own where a red
/// gate downgraded a concluded review, feature 280).
fn raised_findings(verdict: &Value) -> Vec<Value> {
    let own: Vec<Value> = if get(verdict, "verdict") == Some(&json!(NR)) {
        let mut own = items(get(verdict, "carried")).to_vec();
        if is(verdict, "concluded") {
            own.extend_from_slice(items(get(verdict, "findings")));
        }
        own
    } else {
        items(get(verdict, "findings")).to_vec()
    };
    own.into_iter().filter(Value::is_object).collect()
}

/// The ids of the findings the map's last verdict raised that nothing verifies and nothing accepted (FR-003).
fn unverified_findings(clone: &Path, name: &str, records: &[Value]) -> Vec<String> {
    let Some(verdict) = latest_verdict(clone, name) else {
        return Vec::new();
    };
    let raised = raised_findings(&verdict);
    if raised.is_empty() {
        return Vec::new();
    }
    let key = round_key(&verdict);
    let strict = is(&verdict, "strict");
    let mut done: BTreeSet<String> = records
        .iter()
        .filter(|r| {
            is(r, "verifies")
                && get(r, "subject") == Some(&json!(name))
                && is(r, "quantity")
                && is(r, "source")
                && (!strict || {
                    let answers = text_of(r, "answers", "");
                    answers.chars().count() >= 12 && key.starts_with(&text_of(r, "answers", "None"))
                })
        })
        .map(|r| text_of(r, "verifies", ""))
        .collect();
    done.extend(accepted_ids(clone, name, &key));
    raised
        .iter()
        .map(|f| text_of(f, "id", "None"))
        .filter(|id| !done.contains(id))
        .collect()
}

/// The `answers` a record must carry for this map's last verdict, when that verdict is strict.
fn answers_hint(clone: &Path, name: &str) -> String {
    let verdict = latest_verdict(clone, name).unwrap_or(Value::Null);
    let key = round_key(&verdict);
    if is(&verdict, "strict") && !key.is_empty() {
        format!(" and \"answers\": \"{}\"", head(&key, 12))
    } else {
        String::new()
    }
}

fn has_findings(clone: &Path, name: &str) -> bool {
    latest_verdict(clone, name)
        .is_some_and(|v| get(&v, "verdict") != Some(&json!(NR)) && is(&v, "findings"))
}

/// The live map of that name - a hamlet, a generated compound or a hand sheet, each drawn by `make map` - from the one pool walk (feature
/// 449 T220; T221, where it was the folder whose listing held `<name>.gen.py`).
fn live_of<'a>(pool: &'a Walk, name: &str) -> Option<&'a l7r_gate_pool::Map> {
    pool.in_tree(LIVE)
        .find(|m| m.name == name && m.kind.is_live())
}

/// The generation cache's answer for a map's folder (from the clone's root): served as it stands, or not.
pub type Current<'a> = dyn FnMut(&str) -> bool + 'a;

fn same_bytes(a: &Path, b: &Path) -> bool {
    std::fs::read(a).ok() == std::fs::read(b).ok()
}

/// Each map the generation cache would not serve as it stands, or whose artifacts are not all where the reviewer will read them, with the
/// reason (FR-005).
fn stale_maps(
    skill: &Path,
    names: &[String],
    current: &mut Current,
    prompt: &str,
    snapshot_of: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut out = Vec::new();
    let snapshots = common_git_dir(skill).join("review-snapshot");
    let pool = walk(skill);
    for name in names {
        let Some(map) = live_of(&pool, name) else {
            out.push(format!("{name}: no live pool map by that name"));
            continue;
        };
        let parent = map.dir.clone();
        let snap = snapshot_of.get(name).unwrap_or(name);
        let in_snapshot = prompt.contains(&format!("review-snapshot/{snap}"));
        let at = if in_snapshot {
            snapshots.join(snap).join("clone")
        } else {
            parent.clone()
        };
        let file = |dir: &Path, ext: &str| dir.join(format!("{name}{ext}"));
        let sheet = !map.has(".json") && map.has(".svg");
        let missing: Vec<&str> = ARTIFACTS
            .iter()
            .copied()
            .filter(|ext| !(file(&at, ext).is_file() || (sheet && *ext == ".json")))
            .collect();
        let rel = map.rel();
        let older = in_snapshot
            && missing.is_empty()
            && [".json", ".svg"].iter().any(|ext| {
                file(&parent, ext).is_file() && !same_bytes(&file(&at, ext), &file(&parent, ext))
            });
        let gone = missing.join(" ");
        if !current(&rel) {
            out.push(format!("{name}: the generation cache does not serve it as it stands - the map on disk is not what the engine draws now - `make map MAP={rel}`"));
        } else if older {
            out.push(format!("{name}: the review snapshot the dispatch names is of an older map than the pool's - re-take it (`make verify`), or run `make map MAP={rel}` and dispatch against the pool folder without naming the snapshot"));
        } else if !missing.is_empty() && in_snapshot {
            out.push(format!("{name}: the review snapshot the dispatch names lacks {gone} - re-take it (`make verify`), or run `make map MAP={rel}` and dispatch against the pool folder without naming the snapshot"));
        } else if !missing.is_empty() {
            out.push(format!("{name}: its pool folder lacks {gone} - a reviewer would read an incomplete map - `make map MAP={rel}`"));
        }
    }
    out
}

fn number(text: &str) -> Option<f64> {
    let m = NUMBER.find(text).ok().flatten()?;
    m.as_str().replace(',', "").parse().ok()
}

/// The one definition of a figure (feature 239 spec D4), asked of the spec lint by command as the Python asked it (`check spec-lint
/// --figure-pattern`, whose run the tool-usage log records), Python's `\w` (which holds every numeric character) read as `\w\p{N}`.
///
/// # Errors
///
/// Where what it reads, writes or runs fails: the error says which and why.
pub fn figure_pattern(tree: &Path) -> Result<Regex, String> {
    let done = Command::new(tree.join("scripts/gates/l7r-gate.sh"))
        .args(["check", "spec-lint", "--figure-pattern"])
        .output()
        .map_err(|e| e.to_string())?;
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).into_owned());
    }
    let pattern = String::from_utf8_lossy(&done.stdout)
        .trim()
        .replace(r"\w", r"\w\p{N}");
    l7r_shared::regex::build(&pattern).map_err(|e| e.to_string())
}

/// Each measured figure in the dispatch that no record backs, by feature 239's convention (FR-006): the spec lint's own pattern.
fn unresolved_figures(prompt: &str, records: &[Value], figure: &Regex) -> Vec<String> {
    let by_key: BTreeMap<String, &Value> = records
        .iter()
        .map(|r| (text_of(r, "key", "None"), r))
        .collect();
    let mut out = Vec::new();
    for para in PARAGRAPH.split(prompt).map_while(Result::ok) {
        let values: Vec<Option<f64>> = KEY
            .captures_iter(para)
            .map_while(Result::ok)
            .filter_map(|c| {
                by_key
                    .get(&c[1])
                    .map(|r| number(&text_of(r, "value", "None")))
            })
            .collect();
        let bare = BACKTICKS.replace_all(para, " ");
        for m in unlabeled(&bare, figure) {
            let n = number(m.as_str());
            let backed = n.is_some_and(|n| {
                values
                    .iter()
                    .flatten()
                    .any(|v| (v - n).abs() <= 0.051_f64.max(v.abs() * 0.005))
            });
            if !backed {
                out.push(m.as_str().trim().to_owned());
            }
        }
    }
    out
}

/// Each figure of `bare` (a paragraph, its backtick spans blanked: a label quoted names one and labels nothing) whose own sentence
/// or clause carries no one-shot label (461 T185: one label anywhere in the paragraph skipped every figure of it).
fn unlabeled<'a>(bare: &'a str, figure: &'a Regex) -> Vec<fancy_regex::Match<'a>> {
    let labels: Vec<(usize, usize)> = ONE_SHOT
        .find_iter(bare)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end()))
        .collect();
    let mut ends: Vec<usize> = CLAUSE_END
        .find_iter(bare)
        .map_while(Result::ok)
        .map(|m| m.end())
        .filter(|end| !labels.iter().any(|(s, e)| s < end && end < e))
        .collect();
    ends.push(bare.len());
    let clauses: Vec<(usize, usize)> = std::iter::once(0).chain(ends.clone()).zip(ends).collect();
    let labeled = |at: usize| {
        clauses.iter().any(|(start, end)| {
            *start <= at && at < *end && labels.iter().any(|(s, e)| start <= s && e <= end)
        })
    };
    figure
        .find_iter(bare)
        .map_while(Result::ok)
        .filter(|m| !labeled(m.start()))
        .collect()
}

/// The owed units a dispatch asks a review of (feature 294): its `UNIT:` lines and snapshot folders, else the maps it names.
fn units_named(prompt: &str, pool: &[String]) -> Vec<String> {
    let mut units: BTreeSet<String> = BTreeSet::new();
    for re in [&*UNIT, &*UNIT_SNAPSHOT] {
        units.extend(
            re.captures_iter(prompt)
                .map_while(Result::ok)
                .map(|c| c[1].to_owned()),
        );
    }
    if units.is_empty() {
        maps_named(prompt, pool)
    } else {
        units.into_iter().collect()
    }
}

/// The maps a dispatch asks a review of (feature 248 FR-001): by their snapshot directory when the prompt names one, else by name.
fn maps_named(prompt: &str, pool: &[String]) -> Vec<String> {
    let names: BTreeSet<&String> = pool.iter().collect();
    let hit = |pattern: String| re(&pattern).is_match(prompt).unwrap_or(false);
    let by_snapshot: Vec<String> = names
        .iter()
        .filter(|n| {
            hit(format!(
                "review-snapshot/{}(?![A-Za-z0-9_-])",
                fancy_regex::escape(n)
            ))
        })
        .map(|n| (*n).clone())
        .collect();
    if !by_snapshot.is_empty() {
        return by_snapshot;
    }
    names
        .iter()
        .filter(|n| {
            hit(format!(
                "(?i)(?<![A-Za-z0-9_-]){}(?![A-Za-z0-9_-])",
                fancy_regex::escape(n)
            ))
        })
        .map(|n| (*n).clone())
        .collect()
}

/// Each owed unit's slug -> the map or sheet it is reviewed on (feature 294).
fn unit_maps(clone: &Path) -> BTreeMap<String, String> {
    owed(clone, true)
        .1
        .into_iter()
        .map(|u| (u.slug(), u.on))
        .collect()
}

/// Every reason this dispatch should not run, in the order a session would fix them. Empty means go.
fn check(
    clone: &Path,
    names: &[String],
    prompt: &str,
    gate_green: bool,
    current: &mut Current,
) -> Result<Vec<String>, String> {
    let records = measurement_records(clone);
    let mut problems = Vec::new();
    for name in names {
        let ids = unverified_findings(clone, name, &records);
        if !ids.is_empty() {
            problems.push(format!(
                "FR-003 {name}: finding(s) {} from its last review have no record verifying them - add a measurements.json entry with \
                 \"verifies\", \"subject\": \"{name}\"{}, or `make review-accept MAP={name} FINDING=<id> REASON=\"...\"` for one deliberately left",
                ids.join(", "),
                answers_hint(clone, name)
            ));
        }
    }
    if names.iter().any(|n| has_findings(clone, n)) && !gate_green {
        problems.push("FR-004 this is a review of FIXES, and the gate is not green for this engine key - run `make done` first".to_owned());
    }
    // a unit the review tree snapshotted is judged on its snapshot, drawn current in that tree at its commit: whole there, never asked
    // of the clone, where another builder's edit can stale the engine or drop the unit (451 T164)
    let (snapped, names): (Vec<&String>, Vec<&String>) = names
        .iter()
        .partition(|n| tree::of_unit(clone, n).is_some());
    for n in snapped {
        problems.extend(tree::lacking(clone, n).map(|gone| format!("FR-005 {gone}")));
    }
    let on = if names.is_empty() {
        BTreeMap::new()
    } else {
        unit_maps(clone)
    };
    let mut snapshot_of = BTreeMap::new();
    let mut maps = BTreeSet::new();
    for n in names {
        if !on.contains_key(n) && super::owed::is_unit_slug(n) {
            // a unit's slug is no map name (449 T312): the unit is not owed now, most often because a generated compound the cache does
            // not serve has no legend, so the elements new to it owe nothing until it is redrawn
            problems.push(format!(
                "FR-005 {n}: no review unit of that name is owed now - a generated compound the generation cache does not serve has no \
                 legend, so its glyph-check and size-audit units drop out until it is drawn: `make verify` redraws the maps and re-takes \
                 the snapshots; `scripts/gates/l7r-gate.sh reviews owed --root <clone> --units` lists the units owed and their slugs"
            ));
            continue;
        }
        let map = on.get(n).unwrap_or(n);
        if on.get(n).is_some_and(|m| !m.is_empty()) {
            snapshot_of.insert(map.clone(), n.clone());
        }
        if !map.is_empty() {
            maps.insert(map.clone());
        }
    }
    let maps: Vec<String> = maps.into_iter().collect();
    problems.extend(
        stale_maps(clone, &maps, current, prompt, &snapshot_of)
            .into_iter()
            .map(|p| format!("FR-005 {p}")),
    );
    let figure = figure_pattern(&crate::record::repo::tree_of(clone))?;
    let figures = unresolved_figures(prompt, &records, &figure);
    if !figures.is_empty() {
        problems.push(format!(
            "FR-006 figure(s) quoted with no record behind them: {} - cite the `m:` key or record it",
            figures.join("; ")
        ));
    }
    Ok(problems)
}

/// Record a finding deliberately left as it is (FR-003): the refusal, or None when recorded.
fn accept(clone: &Path, name: &str, finding: &str, reason: &str) -> Option<String> {
    if reason.split_whitespace().count() < 2 || reason.trim().chars().count() < 8 {
        return Some("an acceptance needs a REASON of at least two words and eight characters - it is what a later audit reads".to_owned());
    }
    let verdict = latest_verdict(clone, name).unwrap_or(Value::Null);
    let raised: BTreeSet<String> = raised_findings(&verdict)
        .iter()
        .map(|f| text_of(f, "id", "None"))
        .collect();
    if !raised.contains(finding) {
        let listed = raised.iter().cloned().collect::<Vec<_>>().join(", ");
        let listed = if listed.is_empty() {
            "none".to_owned()
        } else {
            listed
        };
        return Some(format!(
            "{name}'s last verdict raised no finding {} (it raised: {listed})",
            py_repr(finding)
        ));
    }
    let path = disposition_dir(clone).join(format!("{name}.json"));
    let _ = std::fs::create_dir_all(disposition_dir(clone));
    let rec = read_json(&path).unwrap_or(Value::Null);
    let key = head(&round_key(&verdict), 12).to_owned();
    let mut kept: Vec<Value> = items(get(&rec, "accepted"))
        .iter()
        .filter(|i| {
            i.is_object()
                && !(get(i, "finding") == Some(&json!(finding))
                    && get(i, "round") == Some(&json!(key)))
        })
        .cloned()
        .collect();
    kept.push(json!({"finding": finding, "round": key, "reason": reason.trim()}));
    let _ = super::write_json(&path, &json!({"map": name, "accepted": kept}));
    None
}

/// Has every one of these maps a PASS or NEEDS-WORK verdict for THIS engine key, or one [`carried`] to its sheet as it reads now? (FR-002)
fn recorded(clone: &Path, names: &[String], key: &str) -> bool {
    if names.is_empty() || key.is_empty() {
        return false;
    }
    names.iter().all(|name| {
        latest_verdict(clone, name).is_some_and(|v| {
            get(&v, "verdict") != Some(&json!(NR))
                && (text_of(&v, "engine_key", "") == key
                    || carried(&v, || unit_content_key(clone, name)))
        })
    })
}

/// Does the verdict record `v`, written at another engine key, still answer for its sheet - a PASS or NEEDS-WORK whose recorded
/// `content_key` is the sheet's drawing and notes as they hash `now` (451 T176)? The engine key covers every pool sheet's spec, so one
/// sheet's spec edit moved it and re-owed every other sheet's review on a drawing that had not changed (449 T351's bundle: the county's
/// edit re-owed the four PASS sheets); the push's review gate already carried such a verdict (`review-gate.sh`, feature 374 batch 4),
/// and the checkpoint, `recorded`, `answered` and the review tree's busy check read it as the push does. What it does not see: a
/// building-review also reads `docs/building-programs.md` and `docs/buildings.md`, so a change to those alone carries the verdict, as
/// the push's gate has since 374. `now` is asked only of a record that carries a key to compare.
///
/// A clean change-scoped round (`make review-fixed`, 451 T199) carries it too: the sheet moved only by an edit that round judged.
pub fn carried(v: &Value, now: impl FnOnce() -> String) -> bool {
    let at = text_of(v, "content_key", "");
    if !matches!(text_of(v, "verdict", "").as_str(), "PASS" | "NEEDS-WORK") || at.is_empty() {
        return false;
    }
    let now = now();
    at == now || scoped::carries(v, &at, &now)
}

/// Is `unit` answered at `key`: its last verdict a PASS or NEEDS-WORK at that engine key, or [`carried`] to its sheet as it reads now
/// (`reviews prereq answered`, the review tree's busy check, 451 T176)?
fn answered(clone: &Path, unit: &str, key: &str) -> bool {
    latest_verdict(clone, unit).is_some_and(|v| {
        let judged = matches!(text_of(&v, "verdict", "").as_str(), "PASS" | "NEEDS-WORK");
        (judged && !key.is_empty() && text_of(&v, "engine_key", "") == key)
            || carried(&v, || unit_content_key(clone, unit))
    })
}

/// The paired gate of `unit`: its snapshot's gate where the review tree took it (451 T164, `tree.rs`), else the clone's.
fn unit_gate_state(clone: &Path, unit: &str) -> &'static str {
    tree::of_unit(clone, unit).map_or_else(|| gate_state(clone), |snap| tree::gate(clone, &snap))
}

/// The state [`gate_state`] answers where the finished-run probe itself failed to run (474 T02): whether a gate is live is unknown, so
/// it is neither `running` nor `red`, and a verdict is not written beside it ([`PROBE_FIX`] says why and what to do).
pub const PROBE_FAILED: &str = "probe-failed";

/// What a reader of [`PROBE_FAILED`] does about it: the probe's usual failure is `l7r-guard.sh` failing open with no guard binary
/// (exit 1, no output) - in a tree never built, or a fixture that copies `scripts/` without `L7R_GUARD_TARGET` (test-pair-hooks.sh's,
/// read as red for a day: 451 T170's landing, 2026-11-23).
pub const PROBE_FIX: &str = "the paired gate is unknown, not red: the finished-run probe (`scripts/hooks/finished-run-hooks.sh live \
<clone>`) failed to run, usually because no guard binary is built for this tree. Build it - \
`L7R_GUARD_BUILD_SECS=600 L7R_GUARD_PRINT_FRESH=1 scripts/hooks/l7r-guard.sh </dev/null` in the tree - or, in a fixture that copies \
scripts/, export L7R_GUARD_TARGET as the real tree's target directory; then ask again (474 T02)\n";

/// `green` (a green gate has seen this engine content), `running` (a gate target is live in this clone), [`PROBE_FAILED`] (the probe
/// of live runs failed to run, 474 T02) or `red`.
fn gate_state(clone: &Path) -> &'static str {
    let fresh = Command::new(clone.join("scripts/gates/l7r-gate.sh"))
        .args(["stamp", "--fresh", "diagram"])
        .current_dir(clone)
        .output()
        .is_ok_and(|o| o.status.success());
    if fresh {
        return "green";
    }
    // a probe that did not run is no answer (474 T02): read as "nothing live", it made every such gate red, silently
    let Some(live) = Command::new("bash")
        .arg(clone.join("scripts/hooks/finished-run-hooks.sh"))
        .arg("live")
        .arg(clone)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    else {
        return PROBE_FAILED;
    };
    let running = live
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| l.split_whitespace().last())
        .any(|t| GATE_TARGETS.contains(&t));
    if running {
        "running"
    } else {
        "red"
    }
}

/// The map or sheet an owed review unit is judged on, or "" where the unit is not owed now.
fn unit_sheet(clone: &Path, unit: &str) -> String {
    owed(clone, true)
        .1
        .into_iter()
        .find(|u| u.slug() == unit)
        .map(|u| u.on)
        .unwrap_or_default()
}

/// A hash of what a review of `sheet` read: its drawing and its notes, wherever its folder is in the pool trees; "" with none.
#[must_use]
pub fn content_key(clone: &Path, sheet: &str) -> String {
    if sheet.is_empty() {
        return String::new();
    }
    let pool = walk(clone);
    let Some(folder) = pool.folder(sheet).map(|m| &m.dir) else {
        return String::new();
    };
    folder_key(folder, sheet)
}

/// [`content_key`] of the sheet's files in `folder`.
fn folder_key(folder: &Path, sheet: &str) -> String {
    let read = |ext: &str| std::fs::read(folder.join(format!("{sheet}.{ext}"))).unwrap_or_default();
    files_key(sheet, &read("svg"), &read("notes.md"))
}

/// [`content_key`] of a sheet whose drawing and notes are these bytes (an absent file's are none), wherever they were read from: the
/// folder, or a version in git history (451 T214, `scoped::recover`).
fn files_key(sheet: &str, svg: &[u8], notes: &[u8]) -> String {
    let mut data = Vec::new();
    for (name, bytes) in [
        (format!("{sheet}.svg"), svg),
        (format!("{sheet}.notes.md"), notes),
    ] {
        data.extend_from_slice(name.as_bytes());
        data.push(0);
        data.extend_from_slice(bytes);
        data.push(0);
    }
    l7r_shared::sha256::hex(&data)[..16].to_owned()
}

/// A unit's content key, its sheet looked up (`content-key`): what the review gate and the round arbiter ask.
#[must_use]
pub fn unit_content_key(clone: &Path, unit: &str) -> String {
    content_key_on(clone, unit, || unit_sheet(clone, unit))
}

/// [`unit_content_key`] where the caller knows the sheet the unit is judged `on`, which is asked only where the review tree did not
/// snapshot the unit (the checkpoint, which has every owed unit in hand, 451 T176).
pub fn content_key_on(clone: &Path, unit: &str, on: impl FnOnce() -> String) -> String {
    // a unit the review tree snapshotted: what its review read, the snapshot's copy (451 T164)
    match tree::of_unit(clone, unit) {
        Some(snap) => folder_key(&snap.copy, &snap.on),
        None => content_key(clone, &on()),
    }
}

/// The folder whose files [`unit_content_key`] hashes, and the sheet's name: the snapshot's copy, else the sheet's pool folder.
fn unit_folder(clone: &Path, unit: &str) -> Option<(PathBuf, String)> {
    unit_folder_on(clone, unit, || unit_sheet(clone, unit))
}

/// [`unit_folder`] where the caller knows the sheet the unit is judged `on`, asked only where the review tree did not snapshot the unit.
fn unit_folder_on(
    clone: &Path,
    unit: &str,
    on: impl FnOnce() -> String,
) -> Option<(PathBuf, String)> {
    if let Some(snap) = tree::of_unit(clone, unit) {
        return Some((snap.copy, snap.on));
    }
    let sheet = on();
    let dir = walk(clone).folder(&sheet).map(|m| m.dir.clone())?;
    Some((dir, sheet))
}

/// Write the map's verdict record, the review's last act (FR-001): `(what was recorded, the record)`.
fn write_verdict(
    clone: &Path,
    name: &str,
    verdict: &str,
    mut findings: Vec<Map<String, Value>>,
    state: &str,
) -> (String, Value) {
    let pairing =
        read_json(&common_git_dir(clone).join("pairing-state.json")).unwrap_or(Value::Null);
    // a unit the review tree snapshotted is keyed to that tree's engine key, never the clone's last dispatch (451 T164)
    let key = if let Some(snap) = tree::of_unit(clone, name) {
        snap.key
    } else if pairing.is_object() {
        text_of(&pairing, "review_dispatch_key", "")
    } else {
        String::new()
    };
    for (i, f) in findings.iter_mut().enumerate() {
        f.entry("id")
            .or_insert_with(|| json!(format!("F{}", i + 1)));
    }
    let mut rec = Map::new();
    rec.insert("map".to_owned(), json!(name));
    rec.insert("unit".to_owned(), json!(name));
    rec.insert("engine_key".to_owned(), json!(key));
    rec.insert("verdict".to_owned(), json!(verdict));
    rec.insert("gate".to_owned(), json!(state));
    rec.insert(
        "findings".to_owned(),
        Value::Array(findings.into_iter().map(Value::Object).collect()),
    );
    rec.insert("strict".to_owned(), json!(true));
    // the content key's own folder, which [`unit_content_key`] hashes
    if let Some((folder, on)) = unit_folder(clone, name) {
        rec.insert("content_key".to_owned(), json!(folder_key(&folder, &on)));
        // what the review read, kept: a later change-scoped round pairs it with the sheet as edited (451 T199)
        scoped::keep(clone, name, &folder, &on);
    }
    if verdict != NR && state == "red" {
        rec.insert("verdict".to_owned(), json!(NR));
        rec.insert("concluded".to_owned(), json!(verdict));
        rec.insert(
            "why".to_owned(),
            json!("the paired gate was red when the verdict was written"),
        );
    }
    if rec["verdict"] == json!(NR) {
        if let Some(prior) = latest_verdict(clone, name) {
            rec.insert("carried".to_owned(), Value::Array(raised_findings(&prior)));
            rec.insert(
                "carried_from".to_owned(),
                json!(text_of(&prior, "engine_key", "")),
            );
        }
    }
    let _ = std::fs::create_dir_all(verdict_dir(clone));
    let rec = Value::Object(rec);
    let _ = super::write_json(&verdict_dir(clone).join(format!("{name}.json")), &rec);
    (text_of(&rec, "verdict", ""), rec)
}

const COMMANDS: [&str; 10] = [
    "check",
    "standing",
    "fixed",
    "accept",
    "recorded",
    "answered",
    "gate-state",
    "verdict",
    "named",
    "content-key",
];

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("l7r-gate reviews prereq: {why}\n"),
        2,
    )
}

fn read_prompt(file: &str) -> Result<String, Reply> {
    std::fs::read_to_string(py_path(file))
        .map(|t| crate::record::repo::universal(&t))
        .map_err(|e| {
            reply(
                String::new(),
                format!("l7r-gate reviews prereq: {file}: {e}\n"),
                1,
            )
        })
}

/// The command line's options.
fn specs() -> [Spec; 12] {
    [
        Spec::value("--scope"),
        Spec::value("--verdict"),
        Spec::value("--findings-file"),
        Spec::value("--key"),
        Spec::value("--clone"),
        Spec::value("--maps"),
        Spec::value("--prompt-file"),
        Spec::value("--gate-green"),
        Spec::value("--map"),
        Spec::value("--unit"),
        Spec::value("--finding"),
        Spec::value("--reason"),
    ]
}

/// `review_prereq.py`'s command line.
pub fn cli(args: &[String]) -> Reply {
    let p = match parse_with(args, &specs(), 1) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let Some(command) = p.positional.first().map(String::as_str) else {
        return usage("the following arguments are required: command, --clone");
    };
    if !COMMANDS.contains(&command) {
        return usage(&format!(
            "argument command: invalid choice: {}",
            py_repr(command)
        ));
    }
    if !p.has("--clone") {
        return usage("the following arguments are required: --clone");
    }
    let green = p.text("--gate-green", "no");
    if !matches!(green, "yes" | "no") {
        return usage(&format!(
            "argument --gate-green: invalid choice: {}",
            py_repr(green)
        ));
    }
    run(command, &p)
}

fn run(command: &str, p: &Parsed) -> Reply {
    let clone = py_path(p.text("--clone", ""));
    let map = p.last_of(&["--map", "--unit"], "").to_owned();
    match command {
        "content-key" => reply(unit_content_key(&clone, &map) + "\n", String::new(), 0),
        "gate-state" => {
            let state = unit_gate_state(&clone, &map);
            let fix = if state == PROBE_FAILED {
                format!("l7r-gate reviews prereq gate-state: {PROBE_FIX}")
            } else {
                String::new()
            };
            reply(format!("{state}\n"), fix, 0)
        }
        "verdict" => verdict_cli(&clone, &map, p),
        "recorded" => {
            let maps: Vec<String> = p
                .text("--maps", "")
                .split_whitespace()
                .map(str::to_owned)
                .collect();
            reply(
                String::new(),
                String::new(),
                i32::from(!recorded(&clone, &maps, p.text("--key", ""))),
            )
        }
        "fixed" => {
            let named: Vec<String> = p
                .text("--finding", "")
                .split([' ', ','])
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            match scoped::declare(&clone, &map, &named) {
                Ok(scoped::Fixed::Declared(prompt)) => reply(
                    scoped::declared_text(&scoped::unit_of(&map), &prompt),
                    String::new(),
                    0,
                ),
                Ok(scoped::Fixed::NotOwed(said)) => reply(said, String::new(), 0),
                Err(why) => reply(String::new(), format!("make review-fixed: {why}\n"), 1),
            }
        }
        "standing" => reply(
            stands::standing(&clone, p.text("--maps", "")),
            String::new(),
            0,
        ),
        "answered" => reply(
            String::new(),
            String::new(),
            i32::from(!answered(&clone, &map, p.text("--key", ""))),
        ),
        "named" => {
            let maps = p.text("--maps", "");
            let pool: Vec<String> = if maps.is_empty() {
                pool_map_names(&clone)
            } else {
                maps.split_whitespace().map(str::to_owned).collect()
            };
            match read_prompt(p.text("--prompt-file", "")) {
                Ok(prompt) => reply(
                    units_named(&prompt, &pool)
                        .iter()
                        .map(|n| n.clone() + "\n")
                        .collect(),
                    String::new(),
                    0,
                ),
                Err(r) => r,
            }
        }
        "accept" => {
            let (finding, reason) = (p.text("--finding", ""), p.text("--reason", ""));
            accept(&clone, &map, finding, reason).map_or_else(
                || reply(format!("accepted {finding} on {map}\n"), String::new(), 0),
                |r| reply(r + "\n", String::new(), 1),
            )
        }
        _ => check_cli(&clone, p),
    }
}

fn check_cli(clone: &Path, p: &Parsed) -> Reply {
    check_asking(clone, p, &mut |map| {
        Ok(Value::Bool(l7r_gate_pool::is_current(clone, map)))
    })
}

/// `check` with the generation cache's answers from `ask`: the pool crate's cache, asked in process, in a run (feature 449 T221); a
/// stand-in in the tests.
fn check_asking(
    clone: &Path,
    p: &Parsed,
    ask: &mut dyn FnMut(&str) -> Result<Value, String>,
) -> Reply {
    let prompt = match read_prompt(p.text("--prompt-file", "")) {
        Ok(t) => t,
        Err(r) => return r,
    };
    let maps: Vec<String> = p
        .text("--maps", "")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let mut failed: Option<String> = None;
    let mut current = |gen: &str| match ask(gen) {
        Ok(v) => v.as_bool().unwrap_or(false),
        Err(why) => {
            failed.get_or_insert(why);
            false
        }
    };
    let problems = check(
        clone,
        &maps,
        &prompt,
        p.text("--gate-green", "no") == "yes",
        &mut current,
    );
    let problems = match (problems, failed) {
        (Ok(p), None) => p,
        (Err(why), _) | (_, Some(why)) => return reply(String::new(), why, 1),
    };
    let mut out = String::new();
    for line in &problems {
        let _ = writeln!(out, "{line}");
    }
    reply(out, String::new(), i32::from(!problems.is_empty()))
}

pub mod scoped;
mod verdict;
use verdict::verdict_cli;
pub mod stands;
pub mod tree;

#[cfg(test)]
mod tests;
