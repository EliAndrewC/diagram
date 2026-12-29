// The files a tool writes as records under keys, merged by key and never as lines: two sides that add records at neighboring keys then
// meet in no conflict, where git's text merge stops though no record is in question. The carry asks [`merged`] of a conflicted path, the
// promotion's merge asks it where no driver is set (`rust/gate/crates/land_filing/src/fast_track/spec_files.rs`), and every other merge
// git makes reaches it by the driver `.gitattributes` names `keyed`: `karo-gate land --merge-keyed %O %A %B %P`, which
// `make git-settings` sets in the git config every tree shares. Which file is of which kind: [`kind`].
//
// A record that only one side added, changed or removed is that side's, and one both changed alike is taken. One both changed differently
// stops, its key named, but a claims index's row, which has a rule of its own (`rust/gate/crates/process_claims/src/process/merge.rs`),
// a setting given one value twice, whose later entry is taken ([`settings`]), and a builders' step whose row the two changed in different
// fields, which takes both ([`row_by_field`]).

use std::collections::{BTreeMap, HashSet};
use std::process::Command;

use karo_gate_core::Reply;
use karo_gate_process_claims::process::{merge, BLOCKS, INDEX};
use karo_gate_process_claims::rows::map_of;
use karo_os::tempdir::TempDir;
use karo_records::features::moved::MAP;
use karo_records::features::rulings;
use karo_text::settings_file::{STEP_BACK, SWITCHES};

use serde_json::{json, Value};

mod settings;

// The form of a file merged by key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    // A claims index, the process claims' or the research claims'.
    Claims,
    // A store beside one, a digest to its text or its blocks: both sides' entries. In a carry the process claims' store is written for
    // the merged index instead ([`super::claims_rows`]). A driver sees one file, so here the store may keep a block no row cites, which
    // the file's next writer drops.
    Store,
    // A JSON object of records in an order and a layout of its own.
    Object,
    // Lines sorted by their first column, the first of them the table's heading where `heading` says so.
    Rows { heading: bool },
    // Lines whose order is their own: a map every move appends to.
    Entries,
    // Cargo's lock file, a `[[package]]` table a package.
    Packages,
    // The list of the steps builders pay for: one list of JSON objects, a row a step.
    Steps,
    // The list of the modules whose tests start the real git: a row a module, its key two columns ([`modules`]).
    Modules,
    // A settings file its command writes, an entry a setting ([`settings`]).
    Settings,
}

// The steps builders pay for.
const STEPS: &str = "rust/gate/crates/checks/builder-steps.json";
// The modules past the cap on tests that start the real git (`rust/gate/crates/rustc/src/rustc/git_starts.rs`).
const GIT_STARTS: &str = "rust/gate/crates/rustc/src/rustc/git_starts_standing.txt";
// The names a setting may have, with what each takes and its default: a line a name, which many tasks add to and take from.
const KNOBS: &str = "rust/guard/shared/lane_facts/src/knobs/built_in.json";

// Each agent's model and effort, a line an agent: two agents next to each other are set apart.
// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key
const AGENT_MODELS: &str = ".settings/agent-models.json";

fn kind(path: &str) -> Option<Kind> {
    let project = karo_project::here();
    match path {
        INDEX => Some(Kind::Claims),
        BLOCKS => Some(Kind::Store),
        _ if project.file("claims-index") == Some(path) => Some(Kind::Claims),
        _ if project.file("claims-pages") == Some(path) => Some(Kind::Store),
        KNOBS | AGENT_MODELS => Some(Kind::Object),
        _ if path == karo_text::data_dir::path("interactive/assets/glossary.json") => {
            Some(Kind::Object)
        }
        karo_text::logs_dir::GUARD_MESSAGES => Some(Kind::Rows { heading: true }),
        "research/assets/glossary-variants.txt" => Some(Kind::Rows { heading: false }),
        STEPS => Some(Kind::Steps),
        GIT_STARTS => Some(Kind::Modules),
        "rust/Cargo.lock" => Some(Kind::Packages),
        MAP => Some(Kind::Entries),
        SWITCHES | STEP_BACK => Some(Kind::Settings),
        _ if path.starts_with("specs/") => match path.rsplit('/').next() {
            // a feature's figures, which its later tasks add to
            Some("measurements.json") => Some(Kind::Object),
            _ => None,
        },
        _ => None,
    }
}

// Whether `path` is a file merged by key.
#[must_use]
pub fn is_keyed(path: &str) -> bool {
    kind(path).is_some()
}

// The setting that makes the driver fail in a pick, whose own rules then decide: git's driver would settle an index in a process that
// cannot write the store for it.
pub const NO_KEYED: &str = "merge.keyed.driver=false";

// The rule's name, as the carry's last line gives it.
pub const BY_KEY: &str = "each record by its key";

// The driver's usage, as `scripts/container/setup-dev-env.sh` sets it.
pub const USAGE: &str = "usage: karo-gate land --merge-keyed <base> <ours> <theirs> <path>   (git's keyed driver: merge.keyed.driver, set by make git-settings)";

// `path` merged from its `[base, ours, theirs]` texts, or why its rule stops; `None` where it is no file merged by key. A task's own file with
// a ruling in it is asked first: its rulings go by row and the text above them as text ([`rulings::merged`]). It is no [`is_keyed`] file, since
// one with no ruling keeps the rule of any page of words.
// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key
#[must_use]
pub fn merged(path: &str, sides: [&str; 3]) -> Option<Result<String, String>> {
    if let Some(text) = rulings::merged(path, sides, &by_text) {
        return Some(text);
    }
    let [base, ours, theirs] = sides;
    Some(match kind(path)? {
        Kind::Claims => merge::index(base, ours, theirs),
        Kind::Store => merge::stores(&[ours.to_owned(), theirs.to_owned()]),
        Kind::Object => object(sides),
        Kind::Rows { heading } => rows(sides, heading),
        Kind::Entries => entries(sides),
        Kind::Packages => packages(sides),
        Kind::Steps => steps(sides),
        Kind::Modules => modules(sides),
        Kind::Settings => settings::merged(path, sides),
    })
}

// The three sides' text as git merges it, or that both changed one place of it.
fn by_text(sides: [&str; 3]) -> Result<String, String> {
    let dir = TempDir::new("karo-merge-text");
    let files = ["base", "ours", "theirs"].map(|name| dir.join(name));
    for (file, text) in files.iter().zip(sides) {
        std::fs::write(file, text).map_err(|e| e.to_string())?;
    }
    let [base, ours, theirs] = &files;
    let mut git = Command::new("git");
    git.args(["merge-file", "-p"]).args([ours, base, theirs]);
    let ran = karo_os::spawn::output(&mut git).map_err(|e| e.to_string())?;
    if !ran.status.success() {
        return Err("both sides changed the task's text in one place".to_owned());
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

// The records of three sides by key, each as [`merged`]'s head says; `say` names a key in a stop.
fn by_key<K: Ord + Clone, V: PartialEq + Clone>(
    [base, ours, theirs]: &[BTreeMap<K, V>; 3],
    say: impl Fn(&K) -> String,
) -> Result<BTreeMap<K, V>, String> {
    let mut out = BTreeMap::new();
    let mut stuck = Vec::new();
    for key in ours
        .keys()
        .chain(theirs.keys().filter(|k| !ours.contains_key(*k)))
    {
        let (was, o, t) = (base.get(key), ours.get(key), theirs.get(key));
        let record = if o == t || t == was {
            o
        } else if o == was {
            t
        } else {
            stuck.push(say(key));
            continue;
        };
        if let Some(record) = record {
            out.insert(key.clone(), record.clone());
        }
    }
    if stuck.is_empty() {
        return Ok(out);
    }
    stuck.sort_unstable();
    Err(both_changed(&stuck))
}

fn both_changed(keys: &[String]) -> String {
    format!(
        "both sides changed a record differently: {}",
        keys.join(", ")
    )
}

// The three sides' records as `read` gives them, and the text above them, which all three must hold alike.
fn read<K, V>(
    sides: [&str; 3],
    read: impl Fn(&str) -> Result<(String, BTreeMap<K, V>), String>,
) -> Result<(String, [BTreeMap<K, V>; 3]), String> {
    let [(head, base), (a, ours), (b, theirs)] =
        [read(sides[0])?, read(sides[1])?, read(sides[2])?];
    if head != a || head != b {
        return Err("a side changed the lines above the records".to_owned());
    }
    Ok((head, [base, ours, theirs]))
}

// `record` put under `key`, or a stop where a side holds the key twice.
fn put<K: Ord, V>(
    records: &mut BTreeMap<K, V>,
    key: K,
    record: V,
    said: &str,
) -> Result<(), String> {
    match records.insert(key, record) {
        None => Ok(()),
        Some(_) => Err(format!("a side holds two records of one key: {said}")),
    }
}

// A JSON object's text as its records' own: what stands before the first, each `(key, text)` in order, and what stands after the last.
type Records<'a> = (Vec<(String, &'a str)>, &'a str);

// Whoever wrote a file laid it out in their own way, so a record is merged as the text it stands in and never written again from its value.
fn records(text: &str) -> Result<Records<'_>, String> {
    map_of(text)?;
    let open = text.find('{').map_or(0, |at| at + 1);
    let (mut out, mut from) = (Vec::new(), open);
    let (mut depth, mut quoted, mut escaped) = (0_usize, false, false);
    for (at, c) in text.char_indices().skip_while(|(at, _)| *at < open) {
        if quoted {
            quoted = escaped || c != '"';
            escaped = !escaped && c == '\\';
            continue;
        }
        let ends = depth == 0 && matches!(c, ',' | '}');
        match c {
            '"' => quoted = true,
            '{' | '[' => depth += 1,
            '}' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if !ends {
            continue;
        }
        let record = text[from..at].trim_end();
        let mut key = serde_json::Deserializer::from_str(record).into_iter::<String>();
        if let Some(Ok(key)) = key.next() {
            out.push((key, record));
            from += record.len();
        }
        if c == '}' {
            break;
        }
        from = at + 1;
    }
    Ok((out, &text[from..]))
}

// The records in ours' order, each new one of theirs laid by [`laid`]. The glossary is assembled from one file a term in the files' order,
// which its own text does not hold: where both sides added terms, `make glossary` can order them otherwise, and the gate says so.
fn object([base, ours, theirs]: [&str; 3]) -> Result<String, String> {
    let [(base, _), (ours, end), (theirs, other)] =
        [records(base)?, records(ours)?, records(theirs)?];
    let mut sides = [BTreeMap::new(), BTreeMap::new(), BTreeMap::new()];
    for (side, held) in sides.iter_mut().zip([&base, &ours, &theirs]) {
        for (key, text) in held {
            put(side, key.clone(), *text, key)?;
        }
    }
    let merged = by_key(&sides, String::clone)?;
    let [was, mine, _] = &sides;
    let names = |side: &'_ [(String, &str)]| -> Vec<String> {
        let stand = side.iter().filter(|(k, _)| merged.contains_key(k));
        stand.map(|(k, _)| k.clone()).collect()
    };
    let (ours, theirs) = (names(&ours), names(&theirs));
    let order = laid(
        ours.iter().map(String::as_str).collect(),
        &theirs.iter().map(String::as_str).collect::<Vec<_>>(),
        |k| !mine.contains_key(k),
        |k| !was.contains_key(k),
    );
    let texts: Vec<&str> = order
        .iter()
        .filter_map(|k| merged.get(*k).copied())
        .collect();
    // an object with no record has nothing to say of the layout
    let end = if mine.is_empty() { other } else { end };
    Ok(format!("{{{}{end}", texts.join(",")))
}

fn rows(sides: [&str; 3], heading: bool) -> Result<String, String> {
    let (head, sides) = read(sides, |text| {
        let mut lines = text.split_inclusive('\n');
        let head = if heading { lines.next() } else { None };
        let mut rows = BTreeMap::new();
        for line in lines {
            let key = line.trim_end().split('\t').next().unwrap_or_default();
            put(&mut rows, key.to_owned(), line.to_owned(), key)?;
        }
        Ok((head.unwrap_or_default().to_owned(), rows))
    })?;
    let out = by_key(&sides, String::clone)?;
    Ok(head + &out.into_values().collect::<String>())
}

// The rows by crate and module, a row of a whole crate (`*`) before those of single modules, as the list stands. A comment is about the row
// below it, so it goes with that row; one with no row below it stops.
fn modules(sides: [&str; 3]) -> Result<String, String> {
    let (_, sides) = read(sides, |text| {
        let (mut rows, mut said) = (BTreeMap::new(), String::new());
        for line in text.lines() {
            said += line;
            said.push('\n');
            if line.starts_with('#') {
                continue;
            }
            let mut columns = line.split(' ').map(str::to_owned);
            let [krate, module] = [columns.next(), columns.next()].map(Option::unwrap_or_default);
            let name = format!("{krate} {module}");
            let key = (module != "*", krate, module);
            put(&mut rows, key, std::mem::take(&mut said), &name)?;
        }
        if said.is_empty() {
            Ok((said, rows))
        } else {
            Err("a side ends in a comment with no row below it".to_owned())
        }
    })?;
    let out = by_key(&sides, |(_, krate, module)| format!("{krate} {module}"))?;
    Ok(out.into_values().collect())
}

// The rows by their step, laid out as the list's own writer does (`written` of the checks crate's `builder_steps/list.rs`).
fn steps(sides: [&str; 3]) -> Result<String, String> {
    let [base, ours, theirs] = sides.map(|text| -> Result<Vec<(String, Value)>, String> {
        let mut whole: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let Value::Array(rows) = whole["steps"].take() else {
            return Err("a side holds no list of steps".to_owned());
        };
        let named = |row: Value| (row["step"].as_str().unwrap_or_default().to_owned(), row);
        Ok(rows.into_iter().map(named).collect())
    });
    let (base, ours, theirs) = (base?, ours?, theirs?);
    let mut sides = [BTreeMap::new(), BTreeMap::new(), BTreeMap::new()];
    for (side, rows) in sides.iter_mut().zip([&base, &ours, &theirs]) {
        for (step, row) in rows {
            put(side, step.clone(), row.clone(), step)?;
        }
    }
    row_by_field(&mut sides);
    let merged = by_key(&sides, String::clone)?;
    let [was, mine, _] = &sides;
    let names = |side: &'_ [(String, Value)]| -> Vec<String> {
        let stand = side.iter().filter(|(k, _)| merged.contains_key(k));
        stand.map(|(k, _)| k.clone()).collect()
    };
    let (ours, theirs) = (names(&ours), names(&theirs));
    let order = laid(
        ours.iter().map(String::as_str).collect(),
        &theirs.iter().map(String::as_str).collect::<Vec<_>>(),
        |k| !mine.contains_key(k),
        |k| !was.contains_key(k),
    );
    let rows: Vec<&Value> = order.iter().filter_map(|k| merged.get(*k)).collect();
    let text = serde_json::to_string_pretty(&json!({ "steps": rows }));
    Ok(text.map_err(|e| e.to_string())? + "\n")
}

// Each row both sides changed, in different fields of it, made one row on both, in ours' order. A reader's verdict on a row holds the
// digest of the answers it judged, so one that the merged answers no longer bear out reads as none given.
fn row_by_field([base, ours, theirs]: &mut [BTreeMap<String, Value>; 3]) {
    for (step, mine) in ours {
        let (Some(was), Some(yours)) = (base.get(step), theirs.get_mut(step)) else {
            continue;
        };
        let fields = |row: &Value| -> BTreeMap<String, Value> {
            let all = row.as_object().into_iter().flatten();
            all.map(|(k, v)| (k.clone(), v.clone())).collect()
        };
        let Ok(one) = by_key(&[was, mine, yours].map(|row| fields(row)), String::clone) else {
            continue;
        };
        let order = [&*mine, &*yours].map(|row| row.as_object().into_iter().flatten());
        let row: serde_json::Map<String, Value> = order
            .into_iter()
            .flatten()
            .filter_map(|(k, _)| Some((k.clone(), one.get(k)?.clone())))
            .collect();
        *mine = Value::Object(row);
        yours.clone_from(mine);
    }
}

// A package's place in the lock: its name, its version's numbers, and the rest of what tells it from another of the name.
type Package = (String, Vec<u64>, String);

const PACKAGE: &str = "\n[[package]]\n";

fn package(table: &str) -> Package {
    let value = |key: &str| {
        table
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix(" = "))
            .unwrap_or_default()
            .trim_matches('"')
            .to_owned()
    };
    let version = value("version");
    let numbers = version.split(['.', '-', '+']).map_while(|n| n.parse().ok());
    (
        value("name"),
        numbers.collect(),
        version.clone() + " " + &value("source"),
    )
}

fn packages(sides: [&str; 3]) -> Result<String, String> {
    let said = |p: &Package| format!("{} {}", p.0, p.2).trim_end().to_owned();
    let (head, sides) = read(sides, |text| {
        let mut tables = text.split(PACKAGE);
        let head = tables.next().unwrap_or_default().to_owned();
        let mut out = BTreeMap::new();
        for table in tables {
            let key = package(table);
            let name = said(&key);
            put(&mut out, key, table.to_owned(), &name)?;
        }
        Ok((head, out))
    })?;
    let out = by_key(&sides, said)?;
    let tables = std::iter::once(head).chain(out.into_values());
    Ok(tables.collect::<Vec<_>>().join(PACKAGE))
}

// The lines both sides leave standing in one side's order, then each line the other side added, laid by [`laid`]: ours' order, or theirs
// where theirs alone put the lines it kept in another. An entry's key is its first column. It stops where both sides put the lines they
// kept in two orders, and where both added different lines of one key, as when both changed one entry.
fn entries([base, ours, theirs]: [&str; 3]) -> Result<String, String> {
    let [base, ours, theirs] = [base, ours, theirs].map(|t| t.lines().collect::<Vec<&str>>());
    let held = |side: &[&str]| {
        side.iter()
            .map(|l| (*l).to_owned())
            .collect::<HashSet<String>>()
    };
    let [was, mine, yours] = [&base, &ours, &theirs].map(|side| held(side));
    let stand = |side: &[&str]| -> Vec<String> {
        let all = |l: &&&str| [&was, &mine, &yours].iter().all(|held| held.contains(**l));
        side.iter().filter(all).map(|l| (*l).to_owned()).collect()
    };
    let (first, mine_now, theirs_now) = (stand(&base), stand(&ours), stand(&theirs));
    if first != mine_now && first != theirs_now && mine_now != theirs_now {
        return Err("the two sides put the entries in two orders".to_owned());
    }
    // the columns are parted by tabs, the first holding a space
    let key = |line: &str| line.split('\t').next().unwrap_or_default().to_owned();
    let added = |line: &str| !was.contains(line);
    let own: HashSet<String> = ours.iter().filter(|l| added(l)).map(|l| key(l)).collect();
    let mut stuck: Vec<String> = theirs
        .iter()
        .filter(|l| added(l) && !mine.contains(**l))
        .map(|l| key(l))
        .filter(|k| own.contains(k))
        .collect();
    if !stuck.is_empty() {
        stuck.sort_unstable();
        stuck.dedup();
        return Err(both_changed(&stuck));
    }
    let sides = [(&ours, &mine), (&theirs, &yours)];
    let [frame, other] = if first == mine_now && first != theirs_now {
        [sides[1], sides[0]]
    } else {
        sides
    };
    let out: Vec<&str> = frame
        .0
        .iter()
        .copied()
        .filter(|l| added(l) || other.1.contains(*l))
        .collect();
    let out = laid(out, other.0, |l| added(l) && !frame.1.contains(l), added);
    Ok(out.iter().flat_map(|l| [*l, "\n"]).collect())
}

// `out`, one side's records in its order, with each of the other's, `theirs`, that is `new` put after the nearest one before it there that
// stands, past what the first side `added` at that place; first, where none before it stands.
pub(super) fn laid<'a>(
    mut out: Vec<&'a str>,
    theirs: &[&'a str],
    new: impl Fn(&str) -> bool,
    added: impl Fn(&str) -> bool,
) -> Vec<&'a str> {
    let own: HashSet<&str> = out.iter().copied().filter(|r| added(r)).collect();
    for (i, record) in theirs.iter().enumerate() {
        if !new(record) {
            continue;
        }
        let mut before = theirs[..i].iter().rev();
        let mut at = before
            .find_map(|b| out.iter().position(|r| r == b))
            .map_or(0, |p| p + 1);
        while out.get(at).is_some_and(|r| own.contains(r)) {
            at += 1;
        }
        out.insert(at, record);
    }
    out
}

// `karo-gate land --merge-keyed %O %A %B %P`: the merge written to `%A`, exit 0; exit 1, `%A` untouched, where the file's rule stops: git
// then leaves the path unmerged with our side's text in the file. The driver runs no text merge after that exit, because two sides that
// disagree on one record can differ in different lines of it, which a text merge joins, with no conflict, into a record neither side
// wrote. Exit 2 for a call it cannot answer, after which git's text merge runs.
#[must_use]
pub fn driver(args: &[String]) -> Reply {
    let reply = |stderr: String, code| Reply {
        stdout: String::new(),
        stderr,
        code,
    };
    let [base, ours, theirs, path] = args else {
        return reply(format!("{USAGE}\n"), 2);
    };
    if !is_keyed(path) {
        return reply(
            format!("land --merge-keyed: {path} is no file merged by key\n"),
            2,
        );
    }
    let read = |file: &String| std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"));
    let done = || {
        let sides = [read(base)?, read(ours)?, read(theirs)?];
        let text = merged(path, [&sides[0], &sides[1], &sides[2]]).transpose()?;
        std::fs::write(ours, text.unwrap_or_default()).map_err(|e| format!("{ours}: {e}"))
    };
    match done() {
        Ok(()) => reply(String::new(), 0),
        Err(why) => reply(
            format!("land --merge-keyed: {path} is left unmerged, our side's text in it - {why}. The sides: git show :1:{path} (base), :2: (ours), :3: (theirs)\n"),
            1,
        ),
    }
}

#[cfg(test)]
mod tests;
