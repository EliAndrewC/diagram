// A HOLD OF A WHOLE CATEGORY OF TASKS, one line in place of a hold a task: every open task of it is passed over, one filed after the hold
// too, since a tool judges it as it picks and nothing is written for a task. [`super::read`] gives each category that stands as one
// [`Held`] naming the tasks it covers, so the ranking, the runner, the hand-outs, the watchdog and the status line keep it as they keep
// any hold.
//
// The categories that stand ([`standing`]):
//
// - `research`, while the research switch (`make research-deferred`) reads `deferred`: the tasks whose `research:` field names `sources`,
//   whose own work is an internet search for new sources. Work on the record and on the sources it holds is documentation, so it goes on, as
//   a fix of the research tools does;
// - `map`, while the knob `map-work` reads `off`: the other tasks of the domain `/map` but the record's own documentation (`docs/map`), and
//   those with no kind whose types name `Map`;
// - each that `make pool-hold CATEGORY=` recorded in [`FILE`]: a type (`type:Research`), a domain (`/map`) or a feature (`F417`).
//
// The two switches are the only records of their categories. [`FILE`] stands apart from the hold's own file, which a build older than this
// one writes whole, dropping what it does not know. A file that does not parse holds nothing, as the hold's does.
//
// WHAT IS AT WORK when a category is held is stopped by nothing. A builder hands in, and one that stops short is not started again
// (`ends`), unless the hold says `goes-on` ([`Category::goes_on`]), which the readers that judge held trees keep
// ([`super::read_at_work`]).
//
// The open tasks are read at `staging`, where a filing lands first, and kept in [`KEPT`] beside that commit; in the coordinator's tree
// where there is no such branch.
//
// PROCESS: RESEARCH_WAITS_ON_SWITCH.tasks_passed_over
// PROCESS: BUILDER_SCHEDULING_POLICY.category_held

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use karo_lane_facts::knobs;
use karo_os::change_kind;
use karo_records::features::lookup::At;
use karo_records::features::open_work::{self, OpenWork};
use karo_records::features::work_type;
use karo_text::builder_pool;
use karo_text::names::STAGING;

use super::Held;

// The categories recorded, in the git common directory.
pub const FILE: &str = "pool-categories.json";
// The open tasks' marks as last read, under it, beside `staging`'s commit. PROCESS: NONE - a cache's path, no process decision behind it.
const KEPT: &str = "karo-cache/open-work.json";
// The two categories a switch holds.
pub const RESEARCH: &str = "research";
pub const MAP: &str = "map";
// The state of the switch `research` that holds its category.
const DEFERRED: &str = "deferred";
// The type whose name marks a task of no kind as the map's.
const MAP_TYPE: &str = "Map";
// The kind of work on the record's own pages, which is not the map's.
const RECORD_KIND: &str = "docs/map";
// The most characters of a hold's reason that a line of a list says: a GUESS, a knob, some two lines of a terminal.
// PROCESS: GUESS
const SAID: usize = 160;

// A category held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    // As a reader names it: `research`, `map`, `type:Lane`, `/map`, `F417`.
    pub name: String,
    pub reason: String,
    pub utc: String,
    // Whether a builder at work on one of its tasks is started again where it stops short.
    pub goes_on: bool,
}

impl Category {
    // The command that lifts it.
    #[must_use]
    pub fn lifts(&self) -> String {
        match self.name.as_str() {
            RESEARCH => "make research-open REASON=".to_owned(),
            MAP => "make tiers SET=map-work=on REASON=".to_owned(),
            name => format!("make pool-hold CLEAR=1 CATEGORY={}", name.replace(' ', "-")),
        }
    }

    // Whether the open task `w` is one of its.
    #[must_use]
    pub fn takes(&self, w: &OpenWork) -> bool {
        let research = w.research.iter().any(|r| r == open_work::SOURCES);
        let typed = |t: &str| w.types.iter().any(|own| own.eq_ignore_ascii_case(t));
        let of = |domain: &str| w.kind.ends_with(domain);
        match self.name.as_str() {
            RESEARCH => research,
            MAP => {
                let drawn = of("/map") && w.kind != RECORD_KIND;
                !research && (drawn || (w.kind.is_empty() && typed(MAP_TYPE)))
            }
            name if name.starts_with('/') => of(name),
            name => match name.strip_prefix(TYPE) {
                Some(t) => typed(t),
                None => w.name.split(' ').next() == name.strip_prefix('F'),
            },
        }
    }
}

// What a category's hold covers, on the [`Held`] that stands for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Covers {
    pub tasks: BTreeSet<String>,
    pub goes_on: bool,
    // The command that lifts it.
    pub lifts: String,
}

// How the word of a type opens.
const TYPE: &str = "type:";

// `CATEGORY=`'s words, parted by spaces, commas or both, as [`FILE`] names them: `type:Rule text` is given as `type:Rule-text`.
//
// # Errors
// The first word that names no category, with the forms; no word at all.
pub fn parse(words: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for w in words.split([' ', ',']).filter(|w| !w.is_empty()) {
        let name = match (w, w.strip_prefix(TYPE), w.strip_prefix('/')) {
            (RESEARCH, ..) => return Err(format!("{w} is held by its switch: make research-deferred REASON=, make research-open REASON=")),
            (MAP, ..) => return Err(format!("{w} is held by its switch: make tiers SET=map-work=off REASON=, or SET=map-work=on")),
            (_, Some(t), _) => format!("{TYPE}{}", work_type::named(&t.replace('-', " ")).or_else(|_| work_type::named(t))?),
            (_, _, Some(d)) if change_kind::DOMAINS.iter().any(|(own, _)| *own == d) => w.to_owned(),
            _ => {
                let key = w.strip_prefix('F').and_then(super::on::feature);
                format!("F{}", key.ok_or_else(|| format!("{w} is no category: give type:<type> (type:Lane, type:Rule-text), a domain (/map, /tooling) or a feature (F417)"))?)
            }
        };
        if !out.contains(&name) {
            out.push(name);
        }
    }
    if out.is_empty() {
        return Err("no category named: CATEGORY=\"<type:Lane | /map | F417>\"".to_owned());
    }
    Ok(out)
}

// The categories recorded under `common`.
#[must_use]
pub fn recorded(common: &Path) -> Vec<Category> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let of = |c: &Value| {
        let word = |k: &str| c[k].as_str().unwrap_or_default().to_owned();
        Some(Category {
            name: c["name"].as_str()?.to_owned(),
            reason: word("reason"),
            utc: word("utc"),
            goes_on: c["goes_on"] == true,
        })
    };
    let all = v["categories"].as_array().into_iter().flatten();
    all.filter_map(of).collect()
}

// Every category that stands under `common`: the switches' two, then those recorded.
#[must_use]
pub fn standing(common: &Path) -> Vec<Category> {
    let clone = knobs::clone_of(common);
    let mut out = Vec::new();
    let thrown = |name: &str, entry: &Value| {
        let word = |k: &str| entry[k].as_str().unwrap_or_default().to_owned();
        Category {
            name: name.to_owned(),
            reason: word("why"),
            utc: word("utc"),
            goes_on: false,
        }
    };
    // no entry, or a record that does not read, is a switch that stands open
    let research = crate::tiers::entry(&clone, RESEARCH).unwrap_or_default();
    if research["state"] == DEFERRED {
        out.push(thrown(RESEARCH, &research));
    }
    if knobs::value(&clone, crate::tiers::MAP_WORK).is_ok_and(|v| v == "off") {
        let map = crate::tiers::entry(&clone, crate::tiers::MAP_WORK).unwrap_or_default();
        out.push(thrown(MAP, &map));
    }
    out.extend(recorded(common));
    out
}

// The categories `all` recorded whole; the file goes with the last of them.
fn write(common: &Path, all: &[Category]) -> Result<(), String> {
    let p = common.join(FILE);
    let said = |e: std::io::Error| format!("{}: {e}", p.display());
    if all.is_empty() {
        return std::fs::remove_file(&p).map_err(said);
    }
    let one = |c: &Category| json!({"name": c.name, "reason": c.reason, "utc": c.utc, "goes_on": c.goes_on});
    let v = json!({"categories": all.iter().map(one).collect::<Vec<_>>()});
    // through a scratch file and a rename, so that no reader meets a torn one
    let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
    std::fs::write(&scratch, format!("{v}\n"))
        .and_then(|()| std::fs::rename(&scratch, &p))
        .map_err(said)
}

// Holds each of `new`, beside those held; one held again takes the new reason.
//
// # Errors
// The file's path and the write's error.
pub fn set(common: &Path, new: &[Category]) -> Result<(), String> {
    let _lists = super::lock::taken(common)?;
    let mut all = recorded(common);
    all.retain(|c| !new.iter().any(|n| n.name == c.name));
    all.extend(new.iter().cloned());
    write(common, &all)
}

// Lifts the categories `names`: those that stood.
//
// # Errors
// The file's path and the write's error.
pub fn clear(common: &Path, names: &[String]) -> Result<Vec<String>, String> {
    let _lists = super::lock::taken(common)?;
    let (gone, kept): (Vec<_>, Vec<_>) = recorded(common)
        .into_iter()
        .partition(|c| names.contains(&c.name));
    if !gone.is_empty() {
        write(common, &kept)?;
    }
    Ok(gone.into_iter().map(|c| c.name).collect())
}

// The open tasks with their marks: at `staging`, as kept for its commit or read anew, else in the coordinator's tree. None that can be
// read is none held, as with any hold that cannot be read.
#[must_use]
pub fn open_tasks(common: &Path) -> Vec<OpenWork> {
    let clone = knobs::clone_of(common);
    // asked once for all the readers of the holds in one ranking
    let Some(commit) = karo_os::ref_tips::id(&clone, STAGING) else {
        return open_work::open_work(At::Tree(&clone)).unwrap_or_default();
    };
    let file = common.join(KEPT);
    if let Some(all) = kept(&file, &commit) {
        return all;
    }
    let all = open_work::open_work(At::Rev(&clone, &commit)).unwrap_or_default();
    keep(&file, &commit, &all);
    all
}

// The marks `file` keeps, where it was written at `commit`.
fn kept(file: &Path, commit: &str) -> Option<Vec<OpenWork>> {
    type Row = (String, String, Vec<String>, Vec<String>);
    let text = std::fs::read_to_string(file).ok()?;
    let (at, rows): (String, Vec<Row>) = serde_json::from_str(&text).ok()?;
    let of = |(name, kind, types, research)| OpenWork {
        name,
        kind,
        types,
        research,
    };
    (at == commit).then(|| rows.into_iter().map(of).collect())
}

// `all`, read at `commit`, kept in `file`. A write that fails costs the next reader a reading.
fn keep(file: &Path, commit: &str, all: &[OpenWork]) {
    let row = |w: &OpenWork| json!([w.name, w.kind, w.types, w.research]);
    let text = json!([commit, all.iter().map(row).collect::<Vec<_>>()]).to_string();
    let scratch = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = file
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&scratch, text))
        .and_then(|()| std::fs::rename(&scratch, file));
}

// Each category that stands under `common`, as a hold that names the open tasks it covers. The tasks are read only where one stands.
#[must_use]
pub fn held(common: &Path) -> Vec<Held> {
    let all = standing(common);
    if all.is_empty() {
        return Vec::new();
    }
    let open = open_tasks(common);
    let one = |c: Category| {
        let own = open.iter().filter(|w| c.takes(w));
        Held {
            covers: Some(Covers {
                tasks: own.map(|w| w.name.clone()).collect(),
                goes_on: c.goes_on,
                lifts: c.lifts(),
            }),
            name: c.name,
            reason: clipped(&c.reason),
            utc: c.utc,
            until: None,
            on: Vec::new(),
        }
    };
    all.into_iter().map(one).collect()
}

// `reason` as a line says it: its first [`SAID`] characters.
fn clipped(reason: &str) -> String {
    match reason.char_indices().nth(SAID) {
        Some((at, _)) => format!("{}...", reason[..at].trim_end()),
        None => reason.to_owned(),
    }
}

// Each category that stands under `common` and how many open tasks wait for it.
#[must_use]
pub fn waiting(common: &Path) -> Vec<(String, usize)> {
    let count = |h: Held| (h.name, h.covers.map_or(0, |c| c.tasks.len()));
    held(common).into_iter().map(count).collect()
}

// The line of each category in `held` under `common`: since when, why, how many open tasks wait and what lifts it; then what is at work on
// one of its tasks, by the pool's registry, and what becomes of it.
#[must_use]
pub fn lines(common: &Path, held: &[Held]) -> String {
    use std::fmt::Write as _;
    let trees = builder_pool::read(common);
    let mut out = String::new();
    for (h, c) in held.iter().filter_map(|h| Some((h, h.covers.as_ref()?))) {
        let _ = writeln!(
            out,
            "on hold: {} since {}, {} open tasks wait, one filed later too - {} ({} lifts it)",
            h.name,
            h.utc,
            c.tasks.len(),
            h.reason,
            c.lifts
        );
        let of = |t: &&builder_pool::Tree| {
            let key = karo_text::names::key_of(&t.feature);
            let own = |id: &String| c.tasks.contains(&format!("{key} {id}"));
            t.tasks.iter().any(own)
        };
        let named = |t: &builder_pool::Tree| {
            let tree = t.tree.file_name().unwrap_or_default().to_string_lossy();
            format!("{tree} ({} {})", t.feature, t.tasks.join(","))
        };
        let at_work: Vec<String> = trees.iter().filter(of).map(named).collect();
        if !at_work.is_empty() {
            let end = if c.goes_on {
                "goes on, started again where it stops short"
            } else {
                "finishes and hands in, and is not started again where it stops short"
            };
            let _ = writeln!(out, "  at work: {} - {end}", at_work.join(", "));
        }
        if h.name == RESEARCH {
            out.push_str(
                "  a page session that searches ends its page and hands in; its queue starts no other\n",
            );
        }
    }
    out
}

#[cfg(test)]
mod tests;
