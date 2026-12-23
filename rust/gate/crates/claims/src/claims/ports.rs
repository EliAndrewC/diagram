// Carries claims across the port of their code from Python to Rust.
//
// A claim is keyed by its unit's file, so when a `.py` unit is deleted and its Rust port stands elsewhere, the claim's row has no unit.
// [`super::index::moved`] carries a row by an equal code fingerprint, which a unit and its port in another language never share. Without
// this module the rows of a ported unit would be dropped the next time the index was recorded, and the record of what was checked with
// them.
//
// The port map is `docs/settings/claims-ports.json`. It is one file and not one for each task, because the claims tools and the push's gate
// read it at a fixed path. Its `ports` name, for a `.py` unit (`path::qualname`), the unit that it became (`to`) and the
// task that ported it (`by`).
//
// `claims rekey`, which `make land` runs before its gate, applies the map ([`carry`]). It moves each row whose mapped unit is gone to the
// same label of the `to` unit, provided that unit carries the claim's text word for word; else the row stays, and the message says what to
// mend. A row that moves keeps its verdict, note and pages as the record of what was checked, and its old key as `ported`. The claim is
// then owed a full check, never a triage or a counter clear, since what was checked was code in another language. The deferred list
// follows its units.
//
// Some claims have no port to go to:
// - A claim of NONE research whose `to` is in a tooling crate, which holds no claims, is dropped. One that cites research is not.
// - A retired unit (`retired`) was deleted because research overruled its rule. The entry names the page that overrules it, why, and the
//   claims round's finding against it (`finding`, the key of a claim of the same label). [`unported`] accepts it only where the merge
//   base's row of that finding reads DRIFTED or MISLABELED; the unit's own rows may read any verdict. [`carry`] drops its rows unasked.
// - A rebuilt file (`rebuilt`) was deleted after its job was built anew from a derivation: see [`rebuilt`].
// - A relabeled claim ([`settle`]): the port wrote the correction that a claims round had asked for, so its text differs on purpose. Where
//   the entry says `"relabeled": true`, the old row reads MISLABELED and a target carries a claim of the same label that has been
//   checked, the old row is dropped.
// - A claim left behind ([`orphans`]): one of NONE research, about something that only the Python had, such as a regex's group, in a file
//   that a port deleted. It is dropped where every other claim of its file is carried or dropped.
//
// A split unit, whose claims went to several Rust items, gives `to` a list, and each claim goes to the target that carries its text.
//
// Whatever the map cannot carry is a question for the round arbiter (`make arbiter-ask`), and is never rewritten by hand to fit.
//
// [`unported`], asked by the push's claims gate, refuses a claim of the merge base whose `.py` unit is gone and that nothing above
// accounts for. But the gate reads no `.py` unit at the merge base, so it never finds such a claim. The one refusal that can arise from it
// is that of a rebuilt file still in the tree, and `claims rekey` alone carries or drops the rows.

pub mod rebuilt;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde_json::{json, Value};

use super::grammar::parse_claim;
use super::index::{field, is, Cur, Index};
use super::units::walked;
use crate::record::repo::{fail, read_text, Fail};

// The port map's path.
pub const PORTS: &str = "docs/settings/claims-ports.json";
// Why a carried row is owed: its code is in another language now, so its check is a full one.
pub const PORTED: &str = "ported";

// One entry of the map: the unit that a `.py` unit became (`to`, the first where the map gives a list, the rest in `also`), the task that
// ported it, and whether its port corrected a claim that a claims round had found MISLABELED (`relabeled`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Port {
    pub to: String,
    pub by: String,
    pub also: Vec<String>,
    pub relabeled: bool,
}

impl Port {
    // Every unit the entry names, `to` first.
    #[must_use]
    pub fn targets(&self) -> Vec<&str> {
        std::iter::once(self.to.as_str())
            .chain(self.also.iter().map(String::as_str))
            .collect()
    }
}

// `.py` uid -> its port.
pub type Ports = BTreeMap<String, Port>;

// One `retired` entry: a `.py` unit deleted, not ported, because research overruled its rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retired {
    pub by: String,
    // The research page that overrules the unit's rule, `research/questions/<file>.html`.
    pub page: String,
    pub why: String,
    // The key (`<path>::<qualname>#<label>`) of the claims round's finding that the research is against the rule.
    pub finding: String,
}

// `.py` uid -> its retirement.
pub type Retirements = BTreeMap<String, Retired>;

// The whole map: its ports, its retired units and its rebuilt files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    pub ports: Ports,
    pub retired: Retirements,
    pub rebuilt: rebuilt::Rebuilds,
}

impl From<Ports> for Map {
    fn from(ports: Ports) -> Self {
        Self {
            ports,
            retired: Retirements::new(),
            rebuilt: rebuilt::Rebuilds::new(),
        }
    }
}

// The verdicts of a retirement's `finding` at the merge base that let its claims go: either says that the claims round found the
// research against the rule. The retired unit's own rows are not asked.
pub const RETIRABLE: &[&str] = &["DRIFTED", "MISLABELED"];

// The map at `root`, empty where there is no file; a malformed entry is an error that names the right form.
//
// # Errors
//
// Where the file is not JSON, or an entry is not `"<path>.py::<qualname>": {"to": "<path>::<qualname>", "by": "<feature> <task>"}`;
// where a `retired` entry is not `"<path>.py::<qualname>": {"by": ..., "page": "research/questions/<file>.html", "why": ..., "finding":
// "<path>::<qualname>#<label>"}`, names a page the tree does not hold, or retires a unit that `ports` also maps; or where a `rebuilt`
// entry is not of its form or not tied to its task ([`rebuilt`]).
pub fn load(root: &Path) -> Result<Map, Fail> {
    let path = root.join(PORTS);
    if !path.is_file() {
        return Ok(Map::default());
    }
    let doc: Value = serde_json::from_str(&read_text(&path)?)
        .map_err(|e| format!("json.decoder.JSONDecodeError: {PORTS}: {e}"))?;
    let mut out = Ports::new();
    let empty = serde_json::Map::new();
    for (from, v) in doc
        .get("ports")
        .and_then(Value::as_object)
        .unwrap_or(&empty)
    {
        let by = field(v, "by");
        // `to` is one unit, or a list of them for a split unit
        let to: Vec<&str> = match v.get("to") {
            Some(Value::Array(list)) => list
                .iter()
                .map(|t| t.as_str().unwrap_or_default())
                .collect(),
            _ => vec![field(v, "to")],
        };
        let relabeled = match v.get("relabeled") {
            None => Some(false),
            Some(flag) => flag.as_bool(),
        };
        let formed = from.contains(".py::")
            && !to.is_empty()
            && to.iter().all(|t| t.contains("::"))
            && !by.trim().is_empty();
        let (Some(relabeled), true) = (relabeled, formed) else {
            return Err(format!("{PORTS}: the entry `{from}` is not of the form \"<path>.py::<qualname>\": {{\"to\": \"<path>::<qualname>\" (or a list of them), \"by\": \"<feature> <task>\"}} (and \"relabeled\": true where its port corrected a MISLABELED claim)"));
        };
        out.insert(
            from.clone(),
            Port {
                to: to[0].to_owned(),
                by: by.to_owned(),
                also: to[1..].iter().map(|t| (*t).to_owned()).collect(),
                relabeled,
            },
        );
    }
    let retired = load_retired(root, &doc, &out)?;
    let rebuilt = rebuilt::load_rebuilt(root, &doc)?;
    Ok(Map {
        ports: out,
        retired,
        rebuilt,
    })
}

// The map's `retired` entries, each held to its form, its page a file at `root` and its unit mapped by no port.
fn load_retired(root: &Path, doc: &Value, ports: &Ports) -> Result<Retirements, Fail> {
    let mut out = Retirements::new();
    let empty = serde_json::Map::new();
    for (uid, v) in doc
        .get("retired")
        .and_then(Value::as_object)
        .unwrap_or(&empty)
    {
        let (by, page, why) = (field(v, "by"), field(v, "page"), field(v, "why"));
        let finding = field(v, "finding");
        let found = finding.split_once("::").is_some_and(|(path, rest)| {
            !path.is_empty()
                && rest
                    .split_once('#')
                    .is_some_and(|(q, l)| !q.is_empty() && !l.is_empty())
        });
        let paged = page.starts_with("research/questions/")
            && Path::new(page).extension().is_some_and(|e| e == "html")
            && !page.contains("..");
        if !uid.contains(".py::")
            || by.trim().is_empty()
            || why.trim().is_empty()
            || !paged
            || !found
        {
            return Err(format!("{PORTS}: the retired entry `{uid}` is not of the form \"<path>.py::<qualname>\": {{\"by\": \"<feature> <task>\", \"page\": \"research/questions/<file>.html\", \"why\": \"<one line>\", \"finding\": \"<path>::<qualname>#<label>\"}} (`finding` the key of the claims round's DRIFTED or MISLABELED finding against its rule)"));
        }
        if !root.join(page).is_file() {
            return Err(format!("{PORTS}: the retired entry `{uid}` names the page {page}, which is no file in the tree: name the research page that overrules its rule (`ls research/questions/`)"));
        }
        if ports.contains_key(uid) {
            return Err(format!("{PORTS}: `{uid}` is both retired and under `ports`: a unit is ported or retired, never both - keep the one that is true"));
        }
        out.insert(
            uid.clone(),
            Retired {
                by: by.to_owned(),
                page: page.to_owned(),
                why: why.to_owned(),
                finding: finding.to_owned(),
            },
        );
    }
    Ok(out)
}

// What becomes of one claim's row whose unit is mapped and gone from the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    // Re-keyed to this key.
    Carried(String),
    // Dropped: a claim of NONE research whose code is now tooling.
    Dropped,
    // Dropped, not carried: a MISLABELED claim that its `relabeled` port corrected. This is the key of the corrected claim, checked.
    Relabeled(String),
    // Left as it stands: why, and how to mend it.
    Stuck(String),
}

fn uid_of(key: &str) -> &str {
    key.rsplit_once('#').map_or(key, |p| p.0)
}

// Is `path` in a crate that the claims walk passes over: a tooling crate's, which holds no claims?
fn tooling(path: &str) -> bool {
    path.strip_prefix("rust/")
        .is_some_and(|inner| !walked(inner))
}

// The fate of the row `key`, whose unit is gone from `cur` and ported as `port`. `text` is the claim's normalized line, where it can be
// read.
#[must_use]
pub fn fate(key: &str, port: &Port, cur: &Cur, text: Option<&str>) -> Fate {
    let label = key.rsplit_once('#').map_or("", |p| p.1);
    let new = format!("{}#{label}", port.to);
    let Some(text) = text else {
        return Fate::Stuck(format!("unported: {key} - its claim's text is in neither its index row nor the merge base, so no port can be checked to carry it: a new ask (`make arbiter-ask`), never a hand rewrite (ask:449-phase4-slices Q10)"));
    };
    let to_path = port.to.split_once("::").map_or("", |p| p.0);
    if tooling(to_path) {
        if parse_claim(text).is_ok_and(|c| c.backing == "NONE") {
            return Fate::Dropped;
        }
        return Fate::Stuck(format!("unported: {key} - mapped to {}, a tooling crate the claims walk prunes, and it cites research: a new ask (`make arbiter-ask`), never a hand rewrite (ask:449-T148-claims drops only a claim of NONE research)", port.to));
    }
    // a split unit's claim goes to the one target that carries its text
    let mut carrying = port
        .targets()
        .into_iter()
        .map(|t| format!("{t}#{label}"))
        .filter(|k| cur.get(k).is_some_and(|row| row.claim.normalized() == text));
    if let Some(at) = carrying.next() {
        return Fate::Carried(at);
    }
    if !port.also.is_empty() {
        return Fate::Stuck(format!("unported: {key} - its claim's text (`{text}`) is on none of its targets ({}): a new ask (`make arbiter-ask`), never a hand rewrite (ask:449-T212-stranded-claims)", port.targets().join(", ")));
    }
    match cur.get(&new) {
        Some(row) => Fate::Stuck(format!("unported: {key} - {} carries the label `{label}` but reads `{}`, where the Python's claim reads `{text}`: carry the `Research:` line over as it stands, then `make claims-rekey`", port.to, row.claim.normalized())),
        None if cur.uids().contains(&port.to) => Fate::Stuck(format!("unported: {key} - {} carries no claim `{label}`: carry the Python's `Research:` line onto it as it stands (`// Research: {text}`), then `make claims-rekey`", port.to)),
        None => Fate::Stuck(format!("unported: {key} - {PORTS} maps its unit to {}, which is no unit the claims walk reads: name the port's `path::qualname` there, then `make claims-rekey`", port.to)),
    }
}

// [`fate`], and for a claim it leaves stuck on a port marked `relabeled`, whether the claim may go instead. It may only where `verdict`,
// that of its old row (in the tree's index for [`carry`], the merge base's for [`unported`]), is MISLABELED, and one of its targets
// carries a claim of its label whose row in `index` is checked. Otherwise it stays stuck, and the message names which of these failed.
#[must_use]
pub fn settle(
    key: &str,
    port: &Port,
    cur: &Cur,
    index: &Index,
    verdict: &str,
    text: Option<&str>,
) -> Fate {
    let found = fate(key, port, cur, text);
    if !port.relabeled || !matches!(found, Fate::Stuck(_)) {
        return found;
    }
    let label = key.rsplit_once('#').map_or("", |p| p.1);
    let ask = "a new ask (`make arbiter-ask`), never a hand rewrite (ask:449-T212-stranded-claims)";
    let Some(at) = port
        .targets()
        .into_iter()
        .map(|t| format!("{t}#{label}"))
        .find(|k| cur.get(k).is_some())
    else {
        return Fate::Stuck(format!("unported: {key} - its port is marked `relabeled`, but none of its targets ({}) carries a claim `{label}`: {ask}", port.targets().join(", ")));
    };
    if verdict != "MISLABELED" {
        let read = Some(verdict)
            .filter(|v| !v.is_empty())
            .unwrap_or("no verdict");
        return Fate::Stuck(format!("unported: {key} - its port is marked `relabeled`, but the merge base's row of it reads {read}, where only MISLABELED lets it go: {ask}"));
    }
    if index
        .get(&at)
        .is_none_or(|row| field(row, "verdict").is_empty())
    {
        return Fate::Stuck(format!("unported: {key} - its port is marked `relabeled`, but {at} has no checked row: check it in the claims round (`make claims-owed`), then `make claims-rekey`"));
    }
    Fate::Relabeled(at)
}

// One claim of a gone `.py` unit, between the two passes that settle it: its key, what its port made of it (`None` where no port names its
// unit), and its text where that can be read.
pub type Settled = (String, Option<Fate>, Option<String>);

// The claims left behind: the keys of those of NONE research that are stuck, or on no port, in a file that a port deleted (no unit of it
// in `cur`, a ports entry on one of its units) and whose every other claim in `settled` is carried or dropped.
//
// A claim whose label one of its port's targets carries is not left behind: its label went with the port, so it may go only as a relabel
// ([`settle`]). It holds its whole file, as a stuck claim that cites research does.
#[must_use]
pub fn orphans(settled: &[Settled], cur: &Cur, map: &Map) -> HashSet<String> {
    let file_of = |k: &str| k.split_once("::").map_or(k, |p| p.0).to_owned();
    let in_tree: HashSet<String> = cur.uids().iter().map(|u| file_of(u)).collect();
    let ported: HashSet<String> = map.ports.keys().map(|u| file_of(u)).collect();
    let candidate = |(k, _, t): &Settled| {
        let label = k.rsplit_once('#').map_or("", |p| p.1);
        let labeled = map.ports.get(uid_of(k)).is_some_and(|p| {
            p.targets()
                .into_iter()
                .any(|to| cur.get(&format!("{to}#{label}")).is_some())
        });
        let none = t
            .as_deref()
            .is_some_and(|t| parse_claim(t).is_ok_and(|c| c.backing == "NONE"));
        none && !labeled
    };
    let left = |(_, f, _): &Settled| matches!(f, None | Some(Fate::Stuck(_)));
    let held: HashSet<String> = settled
        .iter()
        .filter(|s| left(s) && !candidate(s))
        .map(|(k, _, _)| file_of(k))
        .collect();
    settled
        .iter()
        .filter(|s| {
            let file = file_of(&s.0);
            left(s)
                && candidate(s)
                && ported.contains(&file)
                && !in_tree.contains(&file)
                && !held.contains(&file)
        })
        .map(|(k, _, _)| k.clone())
        .collect()
}

// What `claims rekey` did with the map: the keys carried, the keys dropped, the rows left with how to mend them, the keys of retired units
// dropped with the pages that overrule them, and the keys of rebuilt files' units dropped with the derivations they were rebuilt from.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rekeyed {
    pub carried: Vec<String>,
    pub dropped: Vec<String>,
    pub stuck: Vec<String>,
    pub retired: Vec<String>,
    pub retired_pages: BTreeSet<String>,
    pub rebuilt: Vec<String>,
    pub rebuilt_derivations: BTreeSet<String>,
    // The keys of claims that their port relabeled, dropped ([`settle`]).
    pub relabeled: Vec<String>,
    // The keys of claims left behind, dropped ([`orphans`]).
    pub orphaned: Vec<String>,
}

// Applies `map` to `index`. Each claim row on a mapped unit gone from `cur` is carried onto its port, dropped, or left with how to mend
// it. The rows of gone retired units, those of units in rebuilt files that are no longer in the tree, and the claims left behind
// ([`orphans`]) are dropped. `text_of` gives the text of a claim whose row does not hold it.
pub fn carry(
    cur: &Cur,
    index: &mut Index,
    map: &Map,
    text_of: &mut dyn FnMut(&str) -> Option<String>,
) -> Rekeyed {
    let uids = cur.uids();
    let ported: HashSet<&str> = map.ports.keys().map(|u| file_part(u)).collect();
    let mut out = Rekeyed::default();
    let mut settled: Vec<Settled> = Vec::new();
    let keys: Vec<String> = index.keys().cloned().collect();
    for key in keys {
        let uid = uid_of(&key);
        if uids.contains(uid) || is(&index[&key], "verdict", "UNCLAIMED") {
            continue;
        }
        if let Some(gone) = map.retired.get(uid) {
            index.shift_remove(&key);
            out.retired_pages.insert(gone.page.clone());
            out.retired.push(key);
            continue;
        }
        let port = map.ports.get(uid);
        if port.is_none() {
            if let Some(rb) = rebuilt::of(&map.rebuilt, uid).filter(|rb| !rb.present) {
                index.shift_remove(&key);
                out.rebuilt_derivations.insert(rb.derivation.clone());
                out.rebuilt.push(key);
                continue;
            }
            // a unit on no port matters only as a claim left behind, in a file that a port deleted
            if !uid.contains(".py::") || !ported.contains(file_part(uid)) {
                continue;
            }
        }
        let held = field(&index[&key], "claim").to_owned();
        let text = if held.is_empty() {
            text_of(&key)
        } else {
            Some(held)
        };
        let verdict = field(&index[&key], "verdict").to_owned();
        let found = port.map(|p| settle(&key, p, cur, index, &verdict, text.as_deref()));
        settled.push((key, found, text));
    }
    let orphaned = orphans(&settled, cur, map);
    for (key, found, _) in settled {
        if orphaned.contains(&key) {
            index.shift_remove(&key);
            out.orphaned.push(key);
            continue;
        }
        match found {
            None => {}
            Some(Fate::Carried(new)) => {
                let mut row = index.shift_remove(&key).unwrap_or_default();
                // a row that the port's own check already wrote stands: it judged the new code
                if !index.contains_key(&new) {
                    row["ported"] = json!(key);
                    index.insert(new, row);
                }
                out.carried.push(key);
            }
            Some(Fate::Dropped) => {
                index.shift_remove(&key);
                out.dropped.push(key);
            }
            Some(Fate::Relabeled(_)) => {
                index.shift_remove(&key);
                out.relabeled.push(key);
            }
            Some(Fate::Stuck(why)) => out.stuck.push(why),
        }
    }
    out
}

// The file of a key or of a uid: what precedes its `::`.
fn file_part(key: &str) -> &str {
    key.split_once("::").map_or(key, |p| p.0)
}

// Re-keys the deferred list (the `units` and `keys` of `docs/settings/claims-deferred.json`): a unit to its port, a key to the same label
// on its port, for a split unit always the first target; one ported into a tooling crate, retired, or of a rebuilt file is dropped.
// Returns whether the list changed.
pub fn carry_deferred(deferred: &mut Value, map: &Map, cur: &Cur) -> bool {
    let uids = cur.uids();
    let mut changed = false;
    for part in ["units", "keys"] {
        let Some(list) = deferred.get_mut(part).and_then(Value::as_array_mut) else {
            continue;
        };
        let mut kept = Vec::new();
        for v in list.drain(..) {
            let entry = v.as_str().unwrap_or_default().to_owned();
            let uid = uid_of(&entry);
            let rebuilt = !map.ports.contains_key(uid)
                && rebuilt::of(&map.rebuilt, uid).is_some_and(|rb| !rb.present);
            if (map.retired.contains_key(uid) || rebuilt) && !uids.contains(uid) {
                changed = true;
                continue;
            }
            match map.ports.get(uid).filter(|_| !uids.contains(uid)) {
                None => kept.push(v),
                Some(port) => {
                    changed = true;
                    if !tooling(port.to.split_once("::").map_or("", |p| p.0)) {
                        kept.push(json!(format!("{}{}", port.to, &entry[uid.len()..])));
                    }
                }
            }
        }
        *list = kept;
    }
    changed
}

// Writes the deferred list back in the form it is kept in: JSON indented by one space, its keys in their order.
//
// # Errors
//
// Where the file cannot be written.
pub fn save_deferred(root: &Path, deferred: &Value) -> Result<(), Fail> {
    let text = l7r_base::pyjson::dumps(deferred, Some(1), true) + "\n";
    std::fs::write(root.join(super::index::DEFERRED), text).map_err(fail)
}

// Applies the port map at `root` for `claims rekey`: [`carry`] over `index`, and the deferred list, written back where it changed. A row
// that does not hold its claim's text has none, since the `.py` units it could be read from are no longer read.
//
// # Errors
//
// Where the map or the deferred list cannot be read or written.
pub fn rekey_ports(root: &Path, cur: &Cur, index: &mut Index) -> Result<Rekeyed, Fail> {
    let map = load(root)?;
    if map.ports.is_empty() && map.retired.is_empty() && map.rebuilt.is_empty() {
        return Ok(Rekeyed::default());
    }
    let done = carry(cur, index, &map, &mut |_| None);
    let path = root.join(super::index::DEFERRED);
    if path.is_file() {
        let mut deferred = Value::Object(super::index::load_map(&path)?);
        if carry_deferred(&mut deferred, &map, cur) {
            save_deferred(root, &deferred)?;
        }
    }
    Ok(done)
}

// Says what `claims rekey` did with the map, where it did anything. Returns its exit code: 1 where a row is left stuck, else 0.
pub fn say(done: &Rekeyed, o: &mut super::commands::Out) -> i32 {
    if !done.carried.is_empty() || !done.dropped.is_empty() {
        o.say(&format!("claims-rekey: {} claim row(s) carried to their port ({PORTS}), each owed a full check of its new code ({PORTED}); {} dropped, a claim of NONE research ported into a tooling crate (ask:449-T148-claims)", done.carried.len(), done.dropped.len()));
    }
    if !done.relabeled.is_empty() {
        o.say(&format!("claims-rekey: {} claim row(s) of a `relabeled` port dropped, not carried: each MISLABELED at the merge base, its corrected claim checked on its port (ask:449-T212-stranded-claims)", done.relabeled.len()));
    }
    if !done.orphaned.is_empty() {
        o.say(&format!("claims-rekey: {} claim row(s) of NONE research dropped, left on no unit in a file a port's cut deleted whose every other claim was carried or dropped (ask:449-T212-stranded-claims)", done.orphaned.len()));
    }
    if !done.retired.is_empty() {
        let pages: Vec<&str> = done.retired_pages.iter().map(String::as_str).collect();
        o.say(&format!("claims-rekey: {} claim row(s) of a retired unit dropped ({PORTS}'s `retired`), its rule overruled by {} (ask:449-T184-elongated-retired)", done.retired.len(), pages.join(", ")));
    }
    if !done.rebuilt.is_empty() {
        let derivations: Vec<&str> = done
            .rebuilt_derivations
            .iter()
            .map(String::as_str)
            .collect();
        o.say(&format!("claims-rekey: {} claim row(s) of a rebuilt file dropped ({PORTS}'s `rebuilt`), its job rebuilt from {}, the rebuilt code's own claims each checked fresh (ask:449-T152-rebuilt-claims)", done.rebuilt.len(), derivations.join(", ")));
    }
    for why in &done.stuck {
        o.say(&format!("claims-rekey: {why}"));
    }
    i32::from(!done.stuck.is_empty())
}

// What [`unported`] reads of the merge base, and the claims that the tree owes.
pub struct Before<'a> {
    pub index: &'a Index,
    // The uid of every unit at the merge base, with claims or without.
    pub uids: &'a HashSet<String>,
    // key -> its claim's normalized line, for every claim at the merge base.
    pub texts: &'a HashMap<String, String>,
    // The keys that the tree owes a check: a rebuilt file's old claims wait on those under its `as` paths.
    pub owed: &'a [String],
}

// A refusal for each claim of the merge base on a `.py` unit that this tree no longer has and that no move, port, retirement or rebuild
// accounts for. `index` is the tree's, and `gone` says whether a unit is gone from every scope.
//
// Refused too are a claim whose old row `make claims-rekey` has yet to carry or drop, a retired unit or a rebuilt file still in the tree,
// a retired unit's claim whose `finding` does not bear it out ([`retired_refusal`]), and a rebuilt file's claims while a claim under its
// `as` paths is owed ([`rebuilt::refusals`]).
pub fn unported(
    cur: &Cur,
    index: &Index,
    before: &Before,
    map: &Map,
    gone: &mut dyn FnMut(&str) -> bool,
) -> Vec<String> {
    let uids = cur.uids();
    let moved: HashSet<String> = super::index::moved(cur, before.index)
        .into_values()
        .collect();
    // the refusals in the merge base's order: a line already written, or a claim to settle in a second pass, since whether a claim is
    // left behind depends on every other claim of its file
    let mut lines: Vec<Result<String, Settled>> = Vec::new();
    let mut stranded: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // the retired units still in the tree; `gone` is asked only of those with no claims here, since it answers for every scope's units
    let mut present: BTreeSet<&str> = map
        .retired
        .keys()
        .map(String::as_str)
        .filter(|u| uids.contains(*u))
        .collect();
    for (key, was) in before.index {
        let uid = uid_of(key);
        if let Some(gone_by) = map.retired.get(uid) {
            if present.contains(uid)
                || is(was, "verdict", "UNCLAIMED")
                || !before.uids.contains(uid)
                || moved.contains(key)
            {
                continue;
            }
            if !gone(uid) {
                present.insert(map.retired.get_key_value(uid).map_or(uid, |p| p.0.as_str()));
                continue;
            }
            if let Some(why) = retired_refusal(key, gone_by, before.index, index) {
                lines.push(Ok(why));
            }
            continue;
        }
        if !uid.contains(".py::")
            || is(was, "verdict", "UNCLAIMED")
            || !before.uids.contains(uid)
            || uids.contains(uid)
            || moved.contains(key)
            || !gone(uid)
        {
            continue;
        }
        let held = field(was, "claim");
        let text = if held.is_empty() {
            before.texts.get(key).cloned()
        } else {
            Some(held.to_owned())
        };
        let Some(port) = map.ports.get(uid) else {
            if rebuilt::of(&map.rebuilt, uid).is_some() {
                let file = uid.split_once("::").map_or(uid, |p| p.0);
                stranded
                    .entry(file.to_owned())
                    .or_default()
                    .push(key.clone());
                continue;
            }
            lines.push(Err((key.clone(), None, text)));
            continue;
        };
        let found = settle(
            key,
            port,
            cur,
            index,
            field(was, "verdict"),
            text.as_deref(),
        );
        lines.push(Err((key.clone(), Some(found), text)));
    }
    let settled: Vec<Settled> = lines.iter().filter_map(|l| l.clone().err()).collect();
    let orphaned = orphans(&settled, cur, map);
    let mut out = Vec::new();
    for line in lines {
        let (key, found, _) = match line {
            Ok(why) => {
                out.push(why);
                continue;
            }
            Err(claim) => claim,
        };
        let uid = uid_of(&key);
        let rekey = format!("unported: {key} - its port is mapped but its row not yet carried: `make claims-rekey` (make land runs it)");
        match found {
            // where the old row is still in the index, `rekey` will carry or drop it; where it is gone there is nothing to run, and a claim
            // whose carried row is gone too is owed as new, which the claims round checks in full
            _ if orphaned.contains(&key) && index.contains_key(&key) => out.push(rekey),
            _ if orphaned.contains(&key) => {}
            Some(Fate::Carried(_) | Fate::Dropped | Fate::Relabeled(_)) if index.contains_key(&key) => out.push(rekey),
            Some(Fate::Carried(_) | Fate::Dropped | Fate::Relabeled(_)) => {}
            Some(Fate::Stuck(why)) => out.push(why),
            None => out.push(format!("unported: {key} - its unit {uid} is deleted, and {PORTS} maps it to no unit: if it was ported, add `\"{uid}\": {{\"to\": \"rust/<crate>/src/<file>.rs::<item>\", \"by\": \"<feature> <task>\"}}` under its `ports` and run `make claims-rekey`; if the research overruled its rule, name it under `retired` with the `finding` key whose claims round found it DRIFTED or MISLABELED (`{{\"by\": \"<feature> <task>\", \"page\": \"research/questions/<file>.html\", \"why\": \"<one line>\", \"finding\": \"<path>::<qualname>#<label>\"}}`, ask:449-T184-elongated-retired-2); if a phase task deleted its file after rebuilding its job from a derivation, name the file under `rebuilt` (`\"<path>.py\": {{\"by\": \"<feature> <task>\", \"as\": \"<the Rust module doing its job now>\", \"derivation\": \"<the task's derivation>\"}}`, the file on that task's `old-code:` line, ask:449-T152-rebuilt-claims); a claim the map cannot carry is a new ask (`make arbiter-ask`), never a hand rewrite (ask:449-phase4-slices Q10)")),
        }
    }
    for uid in present {
        out.push(format!("unported: {uid} - retired but still present: {PORTS}'s `retired` names a unit deleted because the research overruled its rule; delete the unit, or take it out of `retired`"));
    }
    out.extend(rebuilt::refusals(
        &map.rebuilt,
        &stranded,
        before.owed,
        &|k| index.contains_key(k),
    ));
    out
}

// The refusal, if any, of the merge-base claim `key`, whose unit `gone_by` retired and the tree no longer has. It is refused where its
// `finding` is not in the merge base's index (`base`), reads no verdict of [`RETIRABLE`] or names another label, and else asked to run
// `make claims-rekey` while its row still stands in the tree's `index`.
fn retired_refusal(key: &str, gone_by: &Retired, base: &Index, index: &Index) -> Option<String> {
    let label = |k: &str| k.rsplit_once('#').map_or("", |p| p.1).to_owned();
    let why = match base.get(&gone_by.finding) {
        None => Some("is no key of the merge base's index".to_owned()),
        Some(row) if !RETIRABLE.contains(&field(row, "verdict")) => Some(format!(
            "reads {} at the merge base",
            Some(field(row, "verdict"))
                .filter(|v| !v.is_empty())
                .unwrap_or("no verdict")
        )),
        Some(_) if label(&gone_by.finding) != label(key) => Some(format!(
            "names the label `{}`, not `{}`",
            label(&gone_by.finding),
            label(key)
        )),
        Some(_) => None,
    };
    if let Some(why) = why {
        return Some(format!("unported: {key} - {PORTS} retires its unit ({}, {}), but its `finding` {} {why}: retire only a claim whose claims round found the research against it: name that finding's key under `finding`; else a new ask (`make arbiter-ask`) (ask:449-T184-elongated-retired-2)", gone_by.by, gone_by.page, gone_by.finding));
    }
    index.contains_key(key).then(|| format!("unported: {key} - its unit is retired ({}) but its row not yet dropped: `make claims-rekey` (make land runs it)", gone_by.page))
}

#[cfg(test)]
mod flow;
#[cfg(test)]
mod tests;
