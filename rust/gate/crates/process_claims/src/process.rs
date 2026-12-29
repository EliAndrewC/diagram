// The process claims: a `PROCESS:` citation is a claim of the unit it sits in, owed a check when it is new or when its unit's code or
// what it cites - its ident's `decision.md` (or `CLAUDE.md` and `why.md`) and `ident.json` - moved since its last verdict. The claims
// verbs run them with `--kind process` (`make claims-owed KIND=process`, and `claims-triage`, `claims-triaged`, `claims-bundle`,
// `claims-checked`, `claims-report` the same). The rows are kept in an index of their own, `docs/process/claims-index.json`, in the
// form of the project's own claims index and written by the same code (`rows::save_index`, `triage::record_triage`), so no process round touches the
// project's index; the decision blocks a triage shows as removed are kept beside it, in `docs/process/claims-blocks.json`.
//
// The machinery of the project's own claims is used wherever it fits. What is left out, and why:
//
// - the triage skip of 3 claims or fewer (`TRIAGE_SKIP_MAX`): process claims are few, so it would send every decision edit to a full
//   check and the triage would never run;
// - the flight marks and the landing's wait: no landing waits on a process claim;
// - `NEEDS-RESEARCH` and `UNCLAIMED`, both refused: a decision rests on a measurement or a ruling, its label says where it has none,
//   and an item with no citation is another check's to name;
// - the notes kept in a feature (`noted.jsonl`), the hold on "the pages are silent", the carry and the known drifts: the findings here
//   only report;
// - a module's inherited claims, the code triage and the rekey and refingerprint migrations: a unit that moved is owed a fresh check.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::record::args::{Parsed, Spec};
use crate::record::repo::Fail;
use crate::reply::{bare, parse_reply, VERDICT};
use crate::rows::{field, load_map, save_index, save_store, Index};
use crate::saved::keep_unread;
use crate::triage::{read_reply, record_triage, refused, FIX_FORM};
use crate::verbs::{answer, default_out, path_text, Out, Verbs};
use crate::Reply;

mod bundles;
pub mod cite;
pub mod each;
mod found;
pub mod merge;
mod owed;

// Where the idents' directories live, and the process claims' records beside them.
pub const DIR: &str = "docs/process";
// The process claims' index, of the form of the project's own claims index.
pub const INDEX: &str = "docs/process/claims-index.json";
// The decision blocks the index's rows were judged at, by digest: what a triage shows as removed.
pub const BLOCKS: &str = "docs/process/claims-blocks.json";
// What every citation opens with.
const MARK: &str = "PROCESS:";
// An ident's decision files in the old layout: what it decided and why, in one file.
pub const OLD_LAYOUT: [&str; 1] = ["decision.md"];
// An ident's decision files in the new layout, in the order they are read: the rule card, then its why.
pub const NEW_LAYOUT: [&str; 2] = ["CLAUDE.md", "why.md"];

// The decision files of the ident whose directory is `dir`: the new layout's where it holds no `decision.md` and either of the new
// layout's files, the old layout's otherwise. A mix of the two is for `check process-idents` to refuse, and is read here as old.
#[must_use]
pub fn decision_files(dir: &Path) -> &'static [&'static str] {
    let new = !dir.join(OLD_LAYOUT[0]).exists() && NEW_LAYOUT.iter().any(|f| dir.join(f).exists());
    if new {
        &NEW_LAYOUT
    } else {
        &OLD_LAYOUT
    }
}

// The verdicts a process claim takes: `NEEDS-RESEARCH` and `UNCLAIMED` are not among them.
pub const VERDICTS: [&str; 4] = ["IN-STEP", "DRIFTED", "MISLABELED", "CANNOT-TELL"];

// Whether the words of a `karo-gate claims` call ask for the process claims (`--kind process`).
#[must_use]
pub fn asked(args: &[String]) -> bool {
    args.iter().any(|a| a == "--kind=process")
        || args
            .windows(2)
            .any(|w| w[0] == "--kind" && w[1] == "process")
}

// The flags each command takes, and those it requires.
fn specs(cmd: &str) -> Option<(Vec<Spec>, &'static [&'static str])> {
    let v = Spec::value;
    let (mut taken, required): (Vec<Spec>, &'static [&'static str]) = match cmd {
        "owed" => (Vec::new(), &[]),
        "triage" => (vec![v("--out"), v("--ident")], &[]),
        "triaged" => (vec![v("--bundle"), v("--reply")], &["--bundle", "--reply"]),
        // the make target hands on `F=` and `REASON=` where they are given: no process claim reads them
        "bundle" => (
            vec![
                Spec::flag("--owed"),
                v("--units"),
                v("--ident"),
                v("--old"),
                v("--out"),
                v("--reason"),
                v("--feature"),
            ],
            &[],
        ),
        "record" => (
            vec![v("--bundle"), v("--reply"), v("--feature")],
            &["--bundle", "--reply"],
        ),
        "report" => (vec![Spec::flag("--all")], &[]),
        _ => return None,
    };
    taken.push(v("--kind"));
    Some((taken, required))
}

// `karo-gate claims [--root DIR] <command> --kind process [...]`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    answer(
        args,
        &Verbs {
            start: &|_| (),
            specs: &specs,
            refused: &|_| None,
            body: &run,
        },
    )
}

struct World {
    claims: Vec<found::Claim>,
    index: Index,
    store: Map<String, Value>,
}

impl World {
    fn read(root: &Path) -> Result<Self, Fail> {
        Ok(Self {
            claims: found::all(root),
            index: load_map(&root.join(INDEX))?,
            store: load_map(&root.join(BLOCKS))?,
        })
    }

    fn owed(&self) -> Vec<(String, String)> {
        owed::owed(&self.claims, &self.index, &self.store)
    }

    fn claim(&self, key: &str) -> Option<&found::Claim> {
        self.claims.iter().find(|c| c.key == key)
    }

    fn cites(&self, key: &str, ident: &str) -> bool {
        self.claim(key)
            .is_some_and(|c| c.names.iter().any(|n| n == ident))
    }

    // The index and the store saved: only the rows of claims that stand, with those of a file this tool could not read
    // ([`keep_unread`]), and only the blocks a row names.
    fn save(&mut self, root: &Path, blocks: Option<&Value>, o: &mut Out) -> Result<(), Fail> {
        let was = self.index.clone();
        self.index
            .retain(|k, _| self.claims.iter().any(|c| &c.key == k));
        let found = self.claims.iter().map(|c| c.path.as_str()).collect();
        keep_unread(root, &found, &was, &mut self.index, MARK, &[], o)?;
        if let Some(b) = blocks.and_then(Value::as_object) {
            self.store.extend(b.clone());
        }
        let named = cited(&self.index);
        self.store.retain(|d, _| named.contains(d.as_str()));
        save_index(&root.join(INDEX), &self.index)?;
        save_store(&root.join(BLOCKS), &self.store)
    }
}

// The digests of the decision blocks that `index`'s rows cite: the ones the blocks file keeps.
fn cited(index: &Index) -> std::collections::HashSet<&str> {
    index
        .values()
        .filter_map(|r| r.get("pages").and_then(Value::as_object))
        .flat_map(|p| p.values())
        .filter_map(|i| i["blocks"].as_array())
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

fn out_dir(root: &Path, p: &Parsed, name: &str) -> PathBuf {
    let given = p.text("--out", "");
    if given.is_empty() {
        default_out(root, name)
    } else {
        PathBuf::from(path_text(given))
    }
}

// The body of `karo-gate claims <cmd> --kind process ...`.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
fn run(cmd: &str, p: &Parsed, root: &Path, o: &mut Out) -> Result<i32, Fail> {
    let mut w = World::read(root)?;
    match cmd {
        "owed" => {
            let due = w.owed();
            if due.is_empty() {
                o.say("claims-owed KIND=process: no process claim is owed");
            }
            for (key, why) in &due {
                o.say(&format!("{why:<16} {key}"));
            }
            let triage = due.iter().filter(|(_, why)| why == owed::TRIAGE).count();
            if due.len() > triage {
                o.say(&format!("claims-owed KIND=process: {} claim(s) owe process-drift - `make claims-bundle KIND=process OWED=1`", due.len() - triage));
            }
            if triage > 0 {
                o.say(&format!("claims-owed KIND=process: {triage} claim(s) owe only a TRIAGE of their decision's changed blocks - `make claims-triage KIND=process` first"));
            }
            Ok(0)
        }
        "triage" => {
            let due = w.owed();
            // `IDENT=`: the claims citing that decision alone. Two close-outs at once, each triaging every decision's claims, gave one
            // claim two answers; the others stay owed, and are counted.
            let ident = p.text("--ident", "");
            if !ident.is_empty() && !known(root, &w, ident, "triage", o) {
                return Ok(1);
            }
            let (keys, others): (Vec<String>, Vec<String>) = due
                .iter()
                .filter(|(_, why)| why == owed::TRIAGE)
                .map(|(k, _)| k.clone())
                .partition(|k| ident.is_empty() || w.cites(k, ident));
            if !others.is_empty() {
                o.say(&format!("claims-triage KIND=process: {} claim(s) citing other decisions owe a triage too, left to a run without IDENT= or with theirs", others.len()));
            }
            let out = out_dir(root, p, "process-triage");
            let _ = std::fs::remove_dir_all(&out);
            let checked: Vec<&str> = w
                .claims
                .iter()
                .map(|c| c.key.as_str())
                .filter(|k| !due.iter().any(|(d, _)| d == k))
                .collect();
            let cited: Vec<&str> = w.claims.iter().map(|c| c.key.as_str()).collect();
            if keys.is_empty() {
                let reply = bundles::none(&out, &checked, &cited)?;
                o.say(&format!("claims-triage KIND=process: no process claim is owed a triage - its NONE reply, the {} claim(s) read and the {} owed nothing, are recorded: TRIAGE={}", cited.len(), checked.len(), reply.display()));
                return Ok(0);
            }
            let claims: Vec<&found::Claim> = keys.iter().filter_map(|k| w.claim(k)).collect();
            let manifest =
                bundles::triage(root, &claims, &checked, &cited, &w.index, &w.store, &out)?;
            o.say(&manifest.to_string_lossy());
            o.say(&format!("claims-triage KIND=process: {} claim(s); dispatch the `claims-triage` agent on the MANIFEST, save its reply, then `make claims-triaged KIND=process BUNDLE=<dir> REPLY=<file>`", keys.len()));
            Ok(0)
        }
        "triaged" => {
            let bundle = PathBuf::from(path_text(p.text("--bundle", "")));
            let data = Value::Object(load_map(&bundle.join("triage.json"))?);
            let units = data["units"].as_object().cloned().unwrap_or_default();
            let reply = read_reply(
                root,
                p.text("--reply", ""),
                "claims-triaged",
                "save the agent's reply and run it again",
                &mut o.err,
            )?;
            if reply.trim().is_empty() {
                return Ok(1);
            }
            if let Some(why) = refused(&reply, &units) {
                o.warn(&why);
                return Ok(1);
            }
            let (index, msgs) = record_triage(
                &w.index,
                &units,
                &reply,
                &crate::record::bundle::today(),
                &[],
                &["pages", "code"],
            );
            w.index = index;
            w.save(root, data.get("blocks"), o)?;
            for m in &msgs {
                o.say(&format!("claims-triaged KIND=process: {m}"));
            }
            o.say(&format!(
                "claims-triaged KIND=process: {} named, {} cleared",
                msgs.len(),
                units.len() - msgs.len()
            ));
            Ok(0)
        }
        "bundle" => bundle(root, &w, p, o),
        "record" => record(root, &mut w, p, o),
        _ => {
            report(&w, o);
            Ok(0)
        }
    }
}

fn bundle(root: &Path, w: &World, p: &Parsed, o: &mut Out) -> Result<i32, Fail> {
    let due = w.owed();
    let named = p.text("--units", "");
    let ident = p.text("--ident", "");
    let asked = [p.on("--owed"), !named.is_empty(), !ident.is_empty()];
    if asked.iter().filter(|a| **a).count() > 1 {
        o.warn("claims-bundle KIND=process: one of OWED=1, UNITS= or IDENT= selects the claims, never two");
        return Ok(1);
    }
    if !ident.is_empty() {
        return by_ident(root, w, &due, ident, p, o);
    }
    let keys: Vec<(String, String)> = if p.on("--owed") {
        due.into_iter()
            .filter(|(_, why)| why != owed::TRIAGE)
            .collect()
    } else {
        named
            .split(',')
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .map(|k| {
                let why = due
                    .iter()
                    .find(|(d, _)| d == k)
                    .map_or("not owed", |(_, why)| why.as_str());
                (k.to_owned(), why.to_owned())
            })
            .collect()
    };
    let unknown: Vec<&str> = keys
        .iter()
        .map(|(k, _)| k.as_str())
        .filter(|k| w.claim(k).is_none())
        .collect();
    if !unknown.is_empty() {
        o.warn(&format!(
            "claims-bundle KIND=process: no such process claim(s): {}",
            unknown.join(", ")
        ));
        return Ok(1);
    }
    if keys.is_empty() {
        o.say("claims-bundle KIND=process: no process claim to bundle (OWED=1 for every owed one, IDENT=<IDENT> for those citing it, or UNITS=\"<key>,<key>\")");
        return Ok(0);
    }
    let pairs: Vec<(&found::Claim, String)> = keys
        .iter()
        .filter_map(|(k, why)| w.claim(k).map(|c| (c, why.clone())))
        .collect();
    write_bundle(root, w, &pairs, p, o)
}

// Whether `ident` is cited, or is a decision's that nothing cites; any other, as a misspelled one, is refused in `make claims-<cmd>`'s name.
fn known(root: &Path, w: &World, ident: &str, cmd: &str, o: &mut Out) -> bool {
    let known =
        w.claims.iter().any(|c| c.names.iter().any(|n| n == ident)) || found::stands(root, ident);
    if !known {
        o.warn(&format!(
            "claims-{cmd} KIND=process: no process claim cites {ident}, and no {DIR}/{ident}/ident.json stands - give the ident as its directory is named"
        ));
    }
    known
}

// `claims-bundle KIND=process IDENT=<IDENT>`: every claim citing `ident` that owes process-drift - new, its unit moved, a full check
// owed - judged in one bundle, so that a conversion's close-out judges the citations it added, which a triage never shows. A claim owed
// only a triage is left to `claims-triage` and counted. A decision nothing cites, as a retired one, owes nothing and is told so in the
// words `.claude/workflows/close-out.js` reads; an ident that is no decision's, as a misspelled one, is refused.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.new_citations_judged
fn by_ident(
    root: &Path,
    w: &World,
    due: &[(String, String)],
    ident: &str,
    p: &Parsed,
    o: &mut Out,
) -> Result<i32, Fail> {
    if !known(root, w, ident, "bundle", o) {
        return Ok(1);
    }
    let (triage, pairs): (Vec<_>, Vec<_>) = due
        .iter()
        .filter(|(k, _)| w.cites(k, ident))
        .partition(|(_, why)| why == owed::TRIAGE);
    if !triage.is_empty() {
        o.say(&format!("claims-bundle KIND=process: {} claim(s) citing {ident} owe only a triage first - `make claims-triage KIND=process IDENT={ident}`", triage.len()));
    }
    if pairs.is_empty() {
        o.say(&format!(
            "claims-bundle KIND=process: no claim citing {ident} owes process-drift"
        ));
        return Ok(0);
    }
    let pairs: Vec<(&found::Claim, String)> = pairs
        .iter()
        .filter_map(|(k, why)| w.claim(k).map(|c| (c, why.clone())))
        .collect();
    write_bundle(root, w, &pairs, p, o)
}

fn write_bundle(
    root: &Path,
    w: &World,
    pairs: &[(&found::Claim, String)],
    p: &Parsed,
    o: &mut Out,
) -> Result<i32, Fail> {
    // `OLD=<IDENT>`: the decision a conversion rewrote, as it stood before, beside its new text
    let old = match p.text("--old", "") {
        "" => None,
        ident => {
            let Some(then) = bundles::before_conversion(root, ident) else {
                o.warn(&format!("claims-bundle KIND=process: no commit here ever held {DIR}/{ident}/decision.md, so {ident} has no text from before a conversion - run it without OLD="));
                return Ok(1);
            };
            Some((ident, then))
        }
    };
    let out = out_dir(root, p, "process-claims");
    let _ = std::fs::remove_dir_all(&out);
    let manifest = bundles::judging(root, pairs, &w.index, &out, old)?;
    o.say(&manifest.to_string_lossy());
    o.say(&format!("claims-bundle KIND=process: {} claim(s); dispatch the `process-drift` agent on the MANIFEST, save its reply, then `make claims-checked KIND=process BUNDLE=<dir> REPLY=<file>`", pairs.len()));
    Ok(0)
}

// A reply line keyed to no claim of the bundle: refused while a claim is owed (it may be that claim's, mis-keyed), set aside once none is.
const OFF_BUNDLE: &str = "not a claim of this bundle";

// Why a reply line cannot be recorded, or "" where it can. `grounded` says that the bundle held the decision as it stood before a
// conversion: a `fix: code` must then name what decided it, unless its note opens with `known (`, for a finding filed already.
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.old_decision_names_the_side
fn line_refused(line: &str, units: &Map<String, Value>, grounded: bool) -> String {
    if line.starts_with("UNCLAIMED ") {
        return "UNCLAIMED is no process verdict: an item with no citation is the settings rule's (plan D14)".to_owned();
    }
    let Some(m) = VERDICT.captures(line).ok().flatten() else {
        return "no verdict it can read".to_owned();
    };
    if !units.contains_key(m[1].trim_matches('`')) {
        OFF_BUNDLE.to_owned()
    } else if !VERDICTS.contains(&&m[2]) {
        format!(
            "{} is no process verdict - one of {} (plan D14)",
            &m[2],
            VERDICTS.join(", ")
        )
    } else if &m[2] == "DRIFTED" && !(m[3].contains("fix: claim") || m[3].contains("fix: code")) {
        format!("a DRIFTED note names no fix ({FIX_FORM})")
    } else if grounded
        && &m[2] == "DRIFTED"
        && m[3].contains("fix: code")
        && !m[3].contains("fix: claim")
        && !m[3].contains("decided: ")
        && !m[3].starts_with("known (")
    {
        "a conversion's `fix: code` names no `decided: <the old decision's or a recorded ruling's words>` - without one the fix is `fix: claim`".to_owned()
    } else {
        String::new()
    }
}

fn record(root: &Path, w: &mut World, p: &Parsed, o: &mut Out) -> Result<i32, Fail> {
    let bundle = PathBuf::from(path_text(p.text("--bundle", "")));
    let data = Value::Object(load_map(&bundle.join("units.json"))?);
    let units = data["units"].as_object().cloned().unwrap_or_default();
    let reply = read_reply(
        root,
        p.text("--reply", ""),
        "claims-checked",
        "save the agent's reply and run it again",
        &mut o.err,
    )?;
    if reply.trim().is_empty() {
        return Ok(1);
    }
    let grounded = bundles::holds_old(&bundle);
    let mut keep = Vec::new();
    let mut bad = Vec::new();
    for raw in reply.split('\n') {
        let line = bare(raw);
        if line.starts_with("VERDICT ") || line.starts_with("UNCLAIMED ") {
            let why = line_refused(line, &units, grounded);
            if !why.is_empty() {
                bad.push(format!(
                    "{why}: {}",
                    line.chars().take(160).collect::<String>()
                ));
                continue;
            }
        }
        keep.push(raw);
    }
    let (verdicts, _) = parse_reply(&keep.join("\n"));
    let today = crate::record::bundle::today();
    let mut recorded: Vec<&String> = verdicts.keys().collect();
    recorded.sort();
    for key in &recorded {
        let (verdict, note) = &verdicts[*key];
        let fp = &units[key.as_str()];
        w.index.insert(
            (*key).clone(),
            json!({"claim": fp["claim"], "code": fp["code"], "pages": fp["pages"], "verdict": verdict, "note": note, "checked": today}),
        );
    }
    w.save(root, data.get("blocks"), o)?;
    o.say(&format!(
        "claims-checked KIND=process: {} verdict(s) recorded in {INDEX}",
        recorded.len()
    ));
    let mut owed = false;
    for k in units.keys().filter(|k| !verdicts.contains_key(*k)) {
        owed = true;
        o.say(&format!(
            "claims-checked KIND=process: no verdict for {k} - still owed"
        ));
    }
    // a line keyed to no claim of the bundle, where every claim has its verdict, corrects nothing: it is set aside and said
    let (aside, bad): (Vec<String>, Vec<String>) = bad
        .into_iter()
        .partition(|b| !owed && b.starts_with(OFF_BUNDLE));
    for b in &aside {
        o.warn(&format!(
            "claims-checked KIND=process: SET ASIDE line - {}",
            b.replacen(
                OFF_BUNDLE,
                &format!("{OFF_BUNDLE}, and every claim of it has its verdict"),
                1
            )
        ));
    }
    for b in &bad {
        o.warn(&format!("claims-checked KIND=process: REFUSED line - {b}"));
    }
    if bad.is_empty() {
        return Ok(0);
    }
    o.warn(&format!("claims-checked KIND=process: correct each refused line in the reply file (a key of the bundle; a verdict of {}; a DRIFTED note's {FIX_FORM}) and run it again - the lines it recorded stay recorded", VERDICTS.join(", ")));
    Ok(1)
}

// The process index's counts by verdict, every finding and every claim owed. It only reports, and refuses nothing.
fn report(w: &World, o: &mut Out) {
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    let mut findings = String::new();
    for c in &w.claims {
        let Some(row) = w.index.get(&c.key) else {
            continue;
        };
        let verdict = field(row, "verdict");
        *counts.entry(verdict).or_default() += 1;
        if verdict != "IN-STEP" && VERDICTS.contains(&verdict) {
            let _ = writeln!(findings, "  {verdict} {} - {}", c.key, field(row, "note"));
        }
    }
    let shown: Vec<String> = counts.iter().map(|(v, n)| format!("{v} {n}")).collect();
    o.say(&format!(
        "claims-report KIND=process: {} process claim(s) in {INDEX}; {}",
        w.claims.len(),
        if shown.is_empty() {
            "none judged".to_owned()
        } else {
            shown.join(", ")
        }
    ));
    if !findings.is_empty() {
        o.say("findings (report-only: none refuses a landing, plan D14):");
        o.out.push_str(&findings);
    }
    let due = w.owed();
    if !due.is_empty() {
        o.say(&format!("owed ({}):", due.len()));
        for (key, why) in &due {
            o.say(&format!("  {why:<16} {key}"));
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
