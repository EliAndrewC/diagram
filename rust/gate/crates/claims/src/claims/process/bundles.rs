//! The process claims' two bundles (feature 479 T15; plan D14), written out of the repository as the research bundles are: the
//! TRIAGE bundle, for the `claims-triage` agent as it stands - a section per cited `decision.md` that changed, its removed blocks as
//! the store kept them and its new ones as they stand, then the claims citing it with their last verdicts - and the JUDGING bundle,
//! for `process-drift` - each owed unit's source and its claims, and a copy of each cited ident's `decision.md` and `ident.json` under
//! `idents/`, in place of the research bundle's question files. Each beside a JSON file of the fingerprints it was read at
//! (`triage.json`, `units.json`), which the recording reads, so a verdict is kept at what its bundle showed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::{json, Map, Value};

use super::found::{self, Claim};
use crate::claims::index::{field, Index};
use crate::record::repo::{fail, Fail};

/// The fingerprints of `claims` a recording keeps, and the blocks of every decision they cite, by digest.
fn fingerprints(root: &Path, claims: &[&Claim]) -> Value {
    let mut units = Map::new();
    let mut blocks = Map::new();
    for c in claims {
        units.insert(
            c.key.clone(),
            json!({"code": c.code, "research": c.research, "pages": c.pages, "claim": c.said}),
        );
        for ident in c.idents() {
            for (d, b) in found::blocks(&found::decision(root, ident)) {
                blocks.insert(d, json!(b));
            }
        }
    }
    json!({"units": units, "blocks": blocks})
}

fn write(path: &Path, text: &str) -> Result<(), Fail> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    std::fs::write(path, text).map_err(fail)
}

/// A claim's last verdict and note, as a bundle names it.
fn last(index: &Index, key: &str) -> String {
    index.get(key).map_or_else(
        || "none".to_owned(),
        |r| format!("{} - {}", field(r, "verdict"), field(r, "note")),
    )
}

/// The triage bundle of `claims` (each owed a triage) into `out`: its MANIFEST's path.
pub fn triage(
    root: &Path,
    claims: &[&Claim],
    index: &Index,
    store: &Map<String, Value>,
    out: &Path,
) -> Result<std::path::PathBuf, Fail> {
    let mut by_ident: BTreeMap<&str, Vec<&Claim>> = BTreeMap::new();
    for c in claims {
        for ident in c.idents() {
            let moved = index
                .get(&c.key)
                .and_then(|r| r.get("pages"))
                .and_then(|p| p.get(ident.as_str()))
                != c.pages.get(ident.as_str());
            if moved {
                by_ident.entry(ident.as_str()).or_default().push(c);
            }
        }
    }
    let mut m = String::from("# Process claims triage\n\nEach section below is one process decision's `decision.md` that changed since the claims citing it were last judged: its REMOVED blocks as they stood, its NEW and changed blocks as they stand, then the claims that cite it (a `PROCESS:` comment in the code, the unit it sits in, its last verdict). Decide for each claim whether a block could change its verdict - whether the code still does what the decision says (feature 479 T15, plan D14).\n");
    for (ident, cs) in &by_ident {
        let now: Vec<(String, String)> = found::blocks(&found::decision(root, ident));
        let now_d: BTreeSet<&str> = now.iter().map(|(d, _)| d.as_str()).collect();
        let mut then_d: BTreeSet<String> = BTreeSet::new();
        for c in cs {
            let then = index
                .get(&c.key)
                .and_then(|r| r["pages"][*ident]["blocks"].as_array().cloned());
            then_d.extend(
                then.into_iter()
                    .flatten()
                    .filter_map(|d| d.as_str().map(str::to_owned)),
            );
        }
        let _ = write!(
            m,
            "\n## {ident} (`docs/process/{ident}/decision.md`)\n\n### Removed blocks\n\n"
        );
        for d in then_d.iter().filter(|d| !now_d.contains(d.as_str())) {
            let _ = writeln!(
                m,
                "- {}",
                store.get(d).and_then(Value::as_str).unwrap_or_default()
            );
        }
        m.push_str("\n### New or changed blocks\n\n");
        for (_, b) in now.iter().filter(|(d, _)| !then_d.contains(d)) {
            let _ = writeln!(m, "- {b}");
        }
        m.push_str("\n### The claims citing it\n\n");
        for c in cs {
            let _ = writeln!(
                m,
                "- KEY `{}` - `{}` of {}, line {}: `{}`; last verdict: {}",
                c.key,
                c.unit,
                c.path,
                c.line,
                c.said,
                last(index, &c.key)
            );
        }
    }
    let manifest = out.join(l7r_gate_core::record::bundle::MANIFEST);
    write(&manifest, &m)?;
    write(
        &out.join("triage.json"),
        &fingerprints(root, claims).to_string(),
    )?;
    Ok(manifest)
}

/// The judging bundle of `claims` (each owed with its why) into `out`: its MANIFEST's path.
pub fn judging(
    root: &Path,
    claims: &[(&Claim, String)],
    index: &Index,
    out: &Path,
) -> Result<std::path::PathBuf, Fail> {
    let mut m = String::from("# Process claims bundle\n\nEach section is one unit of the tooling and the process claims it carries: a `PROCESS: <IDENT>` comment says the unit follows that process decision, `PROCESS: GUESS` that it is a setting chosen with no decision behind it yet, `PROCESS: NONE` that no process decision lies behind it. Each cited decision's `decision.md` and `ident.json` are under `idents/<IDENT>/` beside this file. Judge each KEY as the `process-drift` agent's contract says (feature 479 T15, plan D14).\n");
    let mut units: BTreeMap<(&str, &str), Vec<&(&Claim, String)>> = BTreeMap::new();
    for pair in claims {
        units
            .entry((pair.0.path.as_str(), pair.0.unit.as_str()))
            .or_default()
            .push(pair);
    }
    let mut cited: BTreeSet<&str> = BTreeSet::new();
    for ((path, unit), cs) in &units {
        let c0 = cs[0].0;
        let _ = write!(m, "\n## `{unit}` of {path}\n\n");
        for (c, why) in cs {
            let names = c.names.iter().map(|n| {
                if found::WORDS.contains(&n.as_str()) {
                    n.clone()
                } else {
                    format!("{n} (idents/{n}/)")
                }
            });
            let _ = writeln!(
                m,
                "- KEY `{}` - line {}: `{}`; cites {}; owed: {why}; last verdict: {}",
                c.key,
                c.line,
                c.said,
                names.collect::<Vec<_>>().join(", "),
                last(index, &c.key)
            );
            cited.extend(c.idents().map(String::as_str));
        }
        m.push_str("\n```\n");
        for (i, l) in c0.text.lines().enumerate() {
            let _ = writeln!(m, "{:>5}  {l}", c0.first + i);
        }
        m.push_str("```\n");
    }
    for ident in &cited {
        for (name, text) in [
            ("decision.md", found::decision(root, ident)),
            ("ident.json", found::ident_json(root, ident)),
        ] {
            if text.is_empty() {
                let _ = writeln!(m, "\nNo `{name}` stands for {ident}.");
            } else {
                write(&out.join("idents").join(ident).join(name), &text)?;
            }
        }
    }
    let manifest = out.join(l7r_gate_core::record::bundle::MANIFEST);
    write(&manifest, &m)?;
    let only: Vec<&Claim> = claims.iter().map(|(c, _)| *c).collect();
    write(
        &out.join("units.json"),
        &fingerprints(root, &only).to_string(),
    )?;
    Ok(manifest)
}
