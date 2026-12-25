// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks
//
// Why a feature may not close. A feature closes in three ways - its last `make tick`, a status line turned `Done` (or `Superseded by`,
// `Withdrawn`), `make gm-reviewed` - and each asks this one check, since a step that someone must remember is a step that is missed.
// The push asks it again for every feature it touches that reads closed, and `make file-staged` before it files one.
//
// What it asks for: the feature's `report.md`; every measurement another spec has carried to it (`Carried: SC-nnn -> NNN <key>`) as a
// key of its `measurements.json`; the implementation check of a feature tagged `research record`; and no open tooling fix of the round
// arbiter. The features that had closed before this check existed are not asked. They are listed by name ([`GRANDFATHERED`]) and not by
// a range of numbers, because features close out of order.
//
// It is in this crate so that `gm_review`, which closes a feature on its last ticked box, calls it in process, and so that the crates
// built on this one ask the same check. It is not in `core`, where an edit would rebuild every gate crate.
//
// An implementation check that an open standalone task holds is no reason ([`follow_ups`]). One that none holds is, for a route that only
// reads; a route that closes the feature itself asks [`closes`] and files the task ([`Closes::hold`]) as it closes.
//
// The implementation check lives in the `claims` crate, which is built on this one, so each caller hands it in as a function
// ([`ImplCheck`]): the binary for `l7r-gate close-check` and `l7r-gate gm-review`, and `task`, which builds on `claims`, for the tick.

pub mod follow_ups;
pub mod landing;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::py_text::{split, strip};
use serde_json::Value;

use super::gm_review::name;

// The names of the features that had closed before this check existed, a file of the tree whose tools run.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.earlier_closed_exempt
pub const GRANDFATHERED: &str = "scripts/gates/closed-before-375.txt";

static CARRY: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"`?Carried:\s*(SC-\d+)\s*->\s*(\d+)\s+([\w.-]+)`?")
        .unwrap_or_else(|_| unreachable!("the carry pattern compiles"))
});

// One carry: (declaring feature, SC, carrying feature number, key).
pub type Carry = (String, String, String, String);

// Every `Carried:` line of the specs under `specs`, the features in the order of their names.
//
// # Errors
// A `spec.md` that cannot be read, a directory or a dangling link among them.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.carried_key_held
pub fn carries(specs: &Path) -> Result<Vec<Carry>, String> {
    // `spec.md` is looked for without following a link, so that a dangling one is an error and not a feature with no spec
    let mut dirs: Vec<PathBuf> = l7r_records::features::feature_dirs(specs);
    dirs.sort_by_key(|d| l7r_gate_core::spec_dir::name(d));
    let mut out = Vec::new();
    for d in dirs {
        let spec = d.join("spec.md");
        if std::fs::symlink_metadata(&spec).is_err() {
            continue;
        }
        let bytes =
            std::fs::read(&spec).map_err(|e| format!("OSError: {e}: {}", spec.display()))?;
        let text = String::from_utf8_lossy(&bytes);
        for c in CARRY.captures_iter(&text).map_while(Result::ok) {
            out.push((name(&d), c[1].to_owned(), c[2].to_owned(), c[3].to_owned()));
        }
    }
    Ok(out)
}

// The whole number `s` writes, kept as text so that one of any length is read. A sign, zeros in front and single underscores between
// digits are taken; anything else is an error.
fn py_int_text(s: &str) -> Result<String, String> {
    let body = strip(s);
    let (neg, digits) = match body.as_bytes().first() {
        Some(b'-') => (true, &body[1..]),
        Some(b'+') => (false, &body[1..]),
        _ => (false, body),
    };
    let ok = !digits.is_empty()
        && !digits.starts_with('_')
        && !digits.ends_with('_')
        && !digits.contains("__")
        && digits.chars().all(|c| c.is_ascii_digit() || c == '_');
    if !ok {
        return Err(format!(
            "ValueError: invalid literal for int() with base 10: {s:?}"
        ));
    }
    let n = digits.replace('_', "");
    let n = n.trim_start_matches('0');
    Ok(match (n.is_empty(), neg) {
        (true, _) => "0".to_owned(),
        (false, true) => format!("-{n}"),
        (false, false) => n.to_owned(),
    })
}

// `text` as JSON that may also hold the bare words `NaN`, `Infinity` and `-Infinity`, which serde refuses and Python's `json.dump`
// writes for a float that is no number. Outside a string each reads here as `null`, enough to say which keys the file holds.
fn py_json(text: &str) -> Option<Value> {
    if let Ok(v) = serde_json::from_str(text) {
        return Some(v);
    }
    let (mut out, mut in_string, mut escaped) = (String::with_capacity(text.len()), false, false);
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if in_string {
            in_string = escaped || c != '"';
            escaped = !escaped && c == '\\';
        } else if c == '"' {
            in_string = true;
        } else if let Some(word) = ["-Infinity", "Infinity", "NaN"]
            .into_iter()
            .find(|w| rest.starts_with(w))
        {
            out.push_str("null");
            rest = &rest[word.len()..];
            continue;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    serde_json::from_str(&out).ok()
}

// The names [`GRANDFATHERED`] lists in the tree `tree`; none where it is no file.
fn grandfathered(tree: &Path) -> Result<Vec<String>, String> {
    let path = tree.join(GRANDFATHERED);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("OSError: {e}: {}", path.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("UnicodeDecodeError: {e}: {}", path.display()))?;
    Ok(split(&text).into_iter().map(str::to_owned).collect())
}

// The keys `d`'s `measurements.json` holds; none where the file is unreadable or broken. A list's strings count as keys, and so does
// each character of a bare string. A number, `true`, `false`, `null`, or a list that holds a list or an object is an error.
fn measured(d: &Path) -> Result<Vec<String>, String> {
    let Ok(bytes) = std::fs::read(d.join("measurements.json")) else {
        return Ok(Vec::new());
    };
    let Some(value) = std::str::from_utf8(&bytes).ok().and_then(py_json) else {
        return Ok(Vec::new());
    };
    let unhashable = |v: &Value| {
        format!(
            "TypeError: unhashable type in {}/measurements.json: {v}",
            name(d)
        )
    };
    match value {
        Value::Object(m) => Ok(m.keys().cloned().collect()),
        Value::String(s) => Ok(s.chars().map(String::from).collect()),
        Value::Array(items) => {
            let mut out = Vec::new();
            for v in &items {
                match v {
                    Value::Array(_) | Value::Object(_) => return Err(unhashable(v)),
                    Value::String(s) => out.push(s.clone()),
                    _ => {}
                }
            }
            Ok(out)
        }
        other => Err(format!(
            "TypeError: {} object is not iterable ({}/measurements.json)",
            match other {
                Value::Null => "'NoneType'",
                Value::Bool(_) => "'bool'",
                _ => "a number",
            },
            name(d)
        )),
    }
}

// `(trigger, tooling_fix)` of every open arbiter tooling fix in feature `d`. A fix pending on a task that is ticked in `d`'s own tree is
// done there ([`landing::ticked_by_task`]), since the hand-in that ticked the task carries the fix.
#[must_use]
pub fn open_fixes(d: &Path) -> Vec<(String, String)> {
    let done = landing::ticked_by_task(d);
    open_fixes_in(&l7r_records::features::rulings::text(d))
        .into_iter()
        .filter(|(t, _)| !done.contains(t))
        .collect()
}

// [`open_fixes`] of a feature's rulings read elsewhere, as `make builder-brief` reads it at `staging`.
pub use l7r_check_rounds::checks::arbiter::open_fixes_in;

// Why feature `d` may not move on while an arbiter tooling fix is open, or "".
#[must_use]
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held
pub fn fix_hold(d: &Path) -> String {
    hold_of(&open_fixes(d))
}

// The hold these open fixes make, or "" for none. It names three ways to record a fix that is made, because `land-tooling` refuses files
// in `rust/` (such a fix lands with its task, by `LANDING=`) and a builder commits nothing by hand in its pool tree (`make builder-done
// ... ARBITER_FIX=`); and a fourth way, to decline a fix that would overhaul a process.
fn hold_of(fixes: &[(String, String)]) -> String {
    hold_made(fixes, &|_| None, &|_| None)
}

// [`hold_of`], with what `made` says of a fix that is made and pending on another task written under it. Where every fix is so, the hold
// asks for none to be made: that other task's hand-in carries it. What `lacks` says of a fix not made is written under it the same way.
fn hold_made(
    fixes: &[(String, String)],
    made: &dyn Fn(&str) -> Option<String>,
    lacks: &dyn Fn(&str) -> Option<String>,
) -> String {
    if fixes.is_empty() {
        return String::new();
    }
    let listed = fixes
        .iter()
        .map(|(t, fix)| {
            made(t).or_else(|| lacks(t)).map_or_else(
                || format!("    {t}: {fix}"),
                |m| format!("    {t}: {fix}\n      {m}"),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    if fixes.iter().all(|(t, _)| made(t).is_some()) {
        return format!("the round arbiter's tooling fix is open - made, and pending on a task this landing does not tick (451 T182):\n{listed}");
    }
    format!(
        "the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379):\n{listed}\n  made:     make arbiter-fix-done ID=\"<trigger>\" NOTE=\"<what was built>\" TEST=<its test under tests/> LAND=\"<the fix's files>\" F=<feature> TICK=<the task> (lands them, settles the fix, ticks the task)\n  made in rust/, which land-tooling refuses: commit the fix and its test, then the same with LANDING=<the task> FILES=\"<the fix's files>\" in place of LAND= and TICK= - its pending row reads done where that task's hand-in ticks it\n  made by a builder in its pool tree, which makes no commit by hand: make builder-done T=<the task> F=<feature> MSG=\"<the commit's subject>\" ARBITER_FIX=\"<trigger>\" NOTE=\"<what was built>\" TEST=<its test> - the hand-in commits its done row with the work\n  overhaul: make arbiter-fix-declined ID=\"<trigger>\" REASON=\"<why it overhauls a process>\" (a question for the GM, owed escalation-check)"
    )
}

// The implementation check (`claims::impl_check::missing_each`): what each directory is missing, in order, or why it could not be told.
pub type ImplCheck = fn(&[&Path]) -> Result<Vec<Vec<String>>, String>;

// What the closing check runs with: the tree whose list of exempt features it reads, and the implementation check.
pub struct Tools<'a> {
    pub tree: &'a Path,
    pub impl_check: ImplCheck,
}

// What the closing check found: each directory's reasons.
pub struct Closing {
    pub each: Vec<Vec<String>>,
}

// What the implementation check says of `dirs`; not asked when there are none. An error gets a last line that names the check, under the
// check's own words.
// PROCESS: RESEARCH_CLAIMS_CHECKED.closes_checked
fn impl_missing(tools: &Tools, dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    (tools.impl_check)(dirs).map_err(|why| format!("{why}\nimpl_check.missing raised"))
}

// The reasons before the implementation check: no report, a carried key missing from `measurements.json`.
fn first_reasons(
    d: &Path,
    carried: &mut Option<Vec<Carry>>,
    specs: &Path,
) -> Result<Vec<String>, String> {
    let n = name(d);
    let mut out = Vec::new();
    // PROCESS: FEATURE_CLOSES_WITH_REPORT.report_stands
    if !d.join("report.md").is_file() {
        let f = py_int_text(n.split('-').next().unwrap_or_default())?;
        out.push(format!(
            "{n} has no report.md - `make feature-report F={f} WRITE=1` writes it (FR-009)"
        ));
    }
    let have = measured(d)?;
    let num = n
        .split('-')
        .next()
        .unwrap_or_default()
        .trim_start_matches('0');
    if carried.is_none() {
        *carried = Some(carries(specs)?);
    }
    for (decl, sc, k, key) in carried.iter().flatten() {
        // PROCESS: FEATURE_CLOSES_WITH_REPORT.carried_key_held
        if k.trim_start_matches('0') == num && !have.contains(key) {
            out.push(format!(
                "{decl}'s {sc} is carried here and `{key}` is not in {n}/measurements.json (FR-014)"
            ));
        }
    }
    Ok(out)
}

// What the closing check says of one feature to a route that closes it.
pub struct Closes {
    // What refuses the close.
    pub reasons: Vec<String>,
    // The checks that no task holds yet, which [`Closes::hold`] files.
    pub left: Vec<follow_ups::Item>,
}

impl Closes {
    // The standalone task that holds what feature `d` closes without, filed in its tree: the line that says so, none where nothing is left.
    // Called once nothing else refuses the close.
    //
    // # Errors
    // The task cannot be written.
    // PROCESS: FEATURE_CLOSES_WITH_REPORT.follow_up_held
    pub fn hold(&self, d: &Path) -> Result<Option<String>, String> {
        if self.left.is_empty() {
            return Ok(None);
        }
        let root = l7r_records::features::lookup::place_of(d).0;
        follow_ups::checks_filed(&root, &name(d), &self.left).map(Some)
    }
}

// [`reasons`] of the feature `d` for a route that closes it: what a task can hold is parted from what refuses.
//
// # Errors
// As [`reasons`].
pub fn closes(tools: &Tools, specs: &Path, d: &Path) -> Result<Closes, String> {
    let found = reasons(tools, specs, &[d.to_path_buf()])?.each.concat();
    let (mut refusing, mut left) = (Vec::new(), Vec::new());
    for reason in found {
        match follow_ups::of_reason(&reason) {
            Some(item) => left.push(item),
            None => refusing.push(reason),
        }
    }
    Ok(Closes {
        reasons: refusing,
        left,
    })
}

// What the implementation check says `missing` of the feature `d`, less what an open standalone task of its tree holds; each left over
// says how a task comes to hold it.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.follow_up_held
fn unheld(d: &Path, missing: Vec<String>) -> Result<Vec<String>, String> {
    if missing.is_empty() {
        return Ok(missing);
    }
    let held = follow_ups::held(&l7r_records::features::lookup::place_of(d).0)?;
    let left = missing.into_iter().filter_map(|reason| {
        let Some(item) = follow_ups::of_reason(&reason) else {
            return Some(reason);
        };
        (!held.contains_key(&item.key)).then(|| follow_ups::or_held(&reason, &item))
    });
    Ok(left.collect())
}

// Why each of `dirs` may not close, in order: no report, a carried key missing from its `measurements.json`, its implementation check
// owed, an open arbiter tooling fix. None for a feature on the list of exempt ones.
//
// # Errors
// An unreadable list or spec, a feature's number that is no number, a `measurements.json` whose value cannot be read as keys
// ([`measured`]), or the implementation check failing.
pub fn reasons(tools: &Tools, specs: &Path, dirs: &[PathBuf]) -> Result<Closing, String> {
    let mut carried = None;
    let mut known: Option<Vec<String>> = None;
    let mut firsts: Vec<Option<Vec<String>>> = Vec::with_capacity(dirs.len());
    let mut failed = None;
    for d in dirs {
        let old = match &known {
            Some(k) => k,
            None => known.insert(grandfathered(tools.tree)?),
        };
        // PROCESS: FEATURE_CLOSES_WITH_REPORT.earlier_closed_exempt
        if old.contains(&name(d)) {
            firsts.push(None);
            continue;
        }
        match first_reasons(d, &mut carried, specs) {
            Ok(r) => firsts.push(Some(r)),
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    let asked: Vec<&Path> = dirs
        .iter()
        .zip(&firsts)
        .filter(|(_, f)| f.is_some())
        .map(|(d, _)| d.as_path())
        .collect();
    // where one directory fails, those before it are still put to the implementation check, and an error of that check is the one
    // reported
    let missing = impl_missing(tools, &asked)?;
    if let Some(e) = failed {
        return Err(e);
    }
    let mut missing = missing.into_iter();
    let mut each = Vec::with_capacity(dirs.len());
    for (d, first) in dirs.iter().zip(firsts) {
        let Some(mut out) = first else {
            each.push(Vec::new());
            continue;
        };
        out.extend(unheld(d, missing.next().unwrap_or_default())?);
        let hold = fix_hold(d);
        if !hold.is_empty() {
            out.push(hold);
        }
        each.push(out);
    }
    Ok(Closing { each })
}
