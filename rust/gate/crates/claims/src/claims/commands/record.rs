//! `make claims-checked`: an impl-drift reply recorded into the claims index at the fingerprints its bundle read, its listed notes
//! kept in the feature whose claims the round checks - F=, else the one the bundle's MANIFEST names (477 T36, T43). Split out of
//! `commands.rs` at the 1,000-line bar (477 T43).

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::index::{load_map, Cur, Index, Store, QUESTIONS};
use super::super::triage::{keep_texts, read_reply, vet};
use super::{load_units, save_recorded, Out};
use crate::record::args::Parsed;
use crate::record::repo::Fail;

/// The MANIFEST's line naming the feature its round is for (477 T43), after the line naming the check it owes.
pub(super) const FEATURE_TAG: &str = "feature: ";
pub(super) const OWED_LINE: &str = "owed-checks: impl-drift\n";

/// A spec directory's own name (`449-rust-codebase`).
pub(super) fn dir_name(d: &Path) -> String {
    d.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The feature the bundle's MANIFEST names (477 T43), where it names one a directory still holds.
fn manifest_feature(bundle_dir: &Path, root: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(bundle_dir.join("MANIFEST.md")).unwrap_or_default();
    let line = text.lines().find_map(|l| l.strip_prefix(FEATURE_TAG))?;
    crate::plan::resolve_feature(line.split(' ').next().unwrap_or_default(), root)
}

pub(super) fn record_cmd(
    root: &Path,
    cur: &Cur,
    index: &Index,
    store: &Store,
    p: &Parsed,
    o: &mut Out,
) -> Result<i32, Fail> {
    // the feature whose claims the round checks (477 T36): its notes kept there, never in whatever feature the tree points at - F=,
    // else the one the bundle's MANIFEST names (477 T43); a reply with a note to keep refused where neither names one
    let named = p.text("--feature", "");
    let bundle_dir = PathBuf::from(p.text("--bundle", ""));
    let home = if named.is_empty() {
        manifest_feature(&bundle_dir, root)
    } else {
        let Some(d) = crate::plan::resolve_feature(named, root) else {
            o.warn(&format!("claims-checked: refused - F={named} names no feature (one directory specs/{named}-*); nothing recorded"));
            return Ok(2);
        };
        Some(d)
    };
    let units = load_units(&bundle_dir.join("units.json"))?;
    let mut stems: Vec<String> = std::fs::read_dir(root.join(QUESTIONS))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            n.len() > 5
                && n.as_bytes()[..4].iter().all(u8::is_ascii_digit)
                && n.as_bytes()[4] == b'-'
                && n.ends_with(".html")
        })
        .map(|n| n.split('.').next().unwrap_or_default().to_owned())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    stems.sort();
    let reply = read_reply(
        root,
        p.text("--reply", ""),
        "claims-checked",
        "nothing recorded",
        &mut o.err,
    )?;
    if l7r_shared::py_text::strip(&reply).is_empty() {
        return Ok(2);
    }
    if home.is_none() && crate::record::owed::answers::keeps_notes(&reply) {
        o.warn(&format!("claims-checked: refused - no feature named for the reply's listed notes: F= is empty and {} names none (a bundle made with no F= - `make claims-bundle F=` names it - or before 477 T43); run it again with F=<the feature whose claims the round checks>; nothing recorded", bundle_dir.join("MANIFEST.md").display()));
        return Ok(2);
    }
    // a finding that says the pages are silent waits for the record's nearest pages (feature 451 T218)
    let (reply, held) = super::super::silent::hold(
        &super::super::reply::unelide(&reply, &stems),
        &units,
        &root.join(QUESTIONS),
        &bundle_dir,
        &super::super::silent::kept_at(root),
    )?;
    for h in &held {
        let _ = writeln!(o.err, "claims-checked: {h}");
    }
    let (reply, bad) = vet(
        &reply,
        &units,
        root,
        home.as_deref(),
        &mut o.out,
        &mut o.err,
    )?;
    let blocks_file = bundle_dir.join("blocks.json");
    let blocks = if blocks_file.is_file() {
        Value::Object(load_map(&blocks_file)?)
    } else {
        json!({"numbered": {}, "snapshots": {}})
    };
    let numbered = blocks["numbered"].as_object().cloned().unwrap_or_default();
    let (new, msgs) = super::super::reply::record(
        index,
        &units,
        &reply,
        &crate::record::bundle::today(),
        &numbered,
    );
    save_recorded(root, cur, &new, store, &blocks)?;
    keep_texts(&root.join(QUESTIONS), &units)?;
    for m in &msgs {
        o.say(&format!("claims-checked: {m}"));
    }
    let n = units
        .iter()
        .filter(|(k, u)| new.get(*k).and_then(|r| r.get("code")) == u.get("code"))
        .count();
    o.say(&format!("claims-checked: {n} of {} recorded", units.len()));
    super::super::flight::clear(root, &bundle_dir);
    Ok(if bad.is_empty() && held.is_empty() {
        0
    } else {
        3
    })
}
