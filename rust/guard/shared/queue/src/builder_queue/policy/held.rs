// PROCESS: `POOL_TREES_KEPT_BUSY.overlap_by_crate`
// THE HELD TREES' PATHS: every piece of work but a lane repair and an unlisted blocking or detection task (both below) is checked
// against EVERY held builder's tree, by the module's overlap rule ([`super::super::overlap`]), and passed over where it overlaps
// one. Checked against the queue entries in flight alone, a held tree whose task no queue line names would hold nothing back, and
// an unlisted task would be checked against nothing: builders then edit one crate in parallel and break each other's work.
//
// WHOSE PATHS: a queue entry's are its `crates=` and `files=`, its author's; a task no queue line names has the paths its box
// line names ([`named`]) - a path under a Rust crate's `src/` or `tests/` widened to the crate's directory, since what two
// builders break for each other there is crate-wide (a format, a lint, a compile break), any other repository path as written up
// to a glob. A held tree's paths are its in-flight entry's, else its tasks' lines', else the crates its brief named (`make
// builder-brief CRATE=`, kept on its registry entry, `builder_pool::crates_of`). Work whose paths are none (a measurement entry,
// a line naming no path, a tree briefed with no `CRATE=`) overlaps nothing. A task not yet briefed has no brief, so its line is
// all there is.
//
// A LINE'S RUST NAMES: a line often names a crate's code by no repository path - `l7r_tree_walk::tree's`, `tree/quoted.rs`,
// `bind.rs`. [`Crates`] reads the clone's Rust crates once, and [`named_in`] widens a module path (`l7r_tree_walk::tree`: a crate
// by its directory's or package's name, else its segments as a file, `policy::held` is `policy/held.rs`) and a relative `.rs`
// path (`tree/quoted.rs`, `bind.rs`: every crate holding a file so ending) to the crates they name, or to none where they name
// more than [`MOST`]. A trailing `'s` or `:<line>` is no part of a path. A line's bracketed labels (`[kind: docs/tooling]`) name
// no path ([`unlabeled`]). The shared code stands in several crates, and a line's `shared::<m>` or `l7r_shared::<m>` names the
// one that holds `<m>.rs`.
//
// A FOLDER OF CRATES NAMED BARE (`rust/gate`, `rust/guard/shared`) is evidence, where a search ran, and names no path, in a line or in
// a task file's `touches`: read as a path to edit, `git grep over rust/gate` waits behind every tree that works under it. `rust/gate`
// and `rust/guard` are crates as well, so a file of such a crate's own (`rust/gate/src/main.rs`) stands for its `src` alone
// ([`Crates::alone`]), not for the crates beside it.
//
// A lane repair is never held back: it is the lane's own entry, answered by the task's own builder.
//
// NOR IS A BLOCKING OR DETECTION TASK NO QUEUE LINE NAMES: its paths are read out of its line's prose, a guess, and a clash
// guessed wrong costs it hours where one guessed right costs a hand-in's merge. A line can name a file as evidence only, such as
// the test that refused something. A queue entry's paths are its author's, so it is held back whatever its class.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::super::{overlap, Entry, State};
use super::{boxes, dir_of, Board, Source, Tree, Work};
use l7r_records::features::{lookup, task_view};
use l7r_text::builder_pool::crates_of;

// The repository's top directories a path in a line starts with.
const TOPS: [&str; 12] = [
    "rust/",
    "scripts/",
    "tests/",
    "dev/",
    "docs/",
    "specs/",
    "l7r/",
    "map-data/",
    "pool/",
    "research/",
    ".claude/",
    ".tooling/",
];

// The dated measurements, written once and cited from then on: a line that names one names no file to edit. 25 tasks of feature 491
// citing one census were held back by the one of them in a tree (2026-12-24).
const CITED: &str = "docs/records/measurements";

// The most crates a Rust name may widen to (a GUESS, a knob): a file name such as `lib.rs` or `tests.rs` stands in dozens of
// crates and says nothing of where the work is, so it names none.
pub const MOST: usize = 3;

// What frees a task held back by a path of its own line where it edits nothing: a line can name a path as evidence alone. A queue
// entry's paths are its `crates=` and `files=`, so this is not said of one.
pub const EVIDENCE: &str = ", a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)";

// Where the shared crates stand, each a directory of it.
const PIECES: &str = "rust/guard/shared/";

// THE CLONE'S RUST CRATES (the module's doc): each crate's directory with the names a line may call it by, and every `.rs` file.
#[derive(Debug, Default)]
pub struct Crates {
    // Each crate's directory (`rust/gate/crates/task`) and its names (`task`, `l7r_gate_task`).
    names: Vec<(String, Vec<String>)>,
    // Every `.rs` file under `rust/`, by its repository path.
    files: Vec<String>,
}

impl Crates {
    // The crates under `clone`'s `rust/`, read once (a `target/` or hidden directory skipped).
    #[must_use]
    pub fn read(clone: &Path) -> Self {
        let mut out = Self::default();
        let mut todo: Vec<PathBuf> = vec![clone.join("rust")];
        while let Some(dir) = todo.pop() {
            let Ok(read) = std::fs::read_dir(&dir) else {
                continue;
            };
            for path in read.flatten().map(|e| e.path()) {
                let leaf = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let rel = path
                    .strip_prefix(clone)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned();
                if path.is_dir() {
                    if leaf != "target" && !leaf.starts_with('.') {
                        todo.push(path);
                    }
                } else if leaf == "Cargo.toml" {
                    let at = rel
                        .trim_end_matches("Cargo.toml")
                        .trim_end_matches('/')
                        .to_owned();
                    let names = crate_names(&at, &path);
                    out.names.push((at, names));
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.files.push(rel);
                }
            }
        }
        out.names.sort();
        out.files.sort();
        out
    }

    // Whether `dir` is a folder of crates: another crate stands somewhere under it, whether or not it is a crate itself.
    fn holds_crates(&self, dir: &str) -> bool {
        self.names.iter().any(|(at, _)| {
            at.strip_prefix(dir)
                .is_some_and(|rest| rest.starts_with('/'))
        })
    }

    // The path that stands for the crate at `at` and no other: its `src` where it holds other crates (`rust/guard`), which its bare
    // directory would name too.
    fn alone(&self, at: String) -> String {
        if self.holds_crates(&at) {
            format!("{at}/src")
        } else {
            at
        }
    }

    // The crates whose files end with `/<tail>`, or none past [`MOST`].
    fn holding(&self, tail: &str) -> Vec<String> {
        let end = format!("/{tail}");
        let mut out: Vec<String> = Vec::new();
        for f in self.files.iter().filter(|f| f.ends_with(&end)) {
            let c = widened(f);
            if !out.contains(&c) {
                out.push(c);
            }
        }
        if out.len() > MOST {
            out.clear();
        }
        out
    }

    // The shared crates holding the module `first`, or a guard's by the segment `under` it, `guards::<g>`.
    fn pieces(&self, first: &str, under: Option<&&str>) -> Vec<String> {
        let module = match under {
            Some(guard) if first == "guards" => format!("guards/{guard}"),
            _ => first.to_owned(),
        };
        let mut out: Vec<String> = self
            .files
            .iter()
            .filter_map(|f| {
                let (piece, file) = f.strip_prefix(PIECES)?.split_once("/src/")?;
                (file == format!("{module}.rs")).then(|| format!("{PIECES}{piece}"))
            })
            .collect();
        out.dedup();
        out
    }

    // The crates a module path names: a crate by its first segment, else its segments as a file or a module's directory file.
    fn of_module(&self, word: &str) -> Vec<String> {
        let segs: Vec<&str> = word
            .split("::")
            .filter(|s| !s.is_empty() && !matches!(*s, "crate" | "self" | "super" | "Self"))
            .collect();
        let Some((first, rest)) = segs.split_first() else {
            return Vec::new();
        };
        let by_name: Vec<String> = self
            .names
            .iter()
            .filter(|(_, n)| n.iter().any(|n| n == first))
            .map(|(d, _)| d.clone())
            .collect();
        if !by_name.is_empty() && by_name.len() <= MOST {
            return by_name;
        }
        let Some(module) = rest.first() else {
            return Vec::new();
        };
        if matches!(*first, "shared" | "l7r_shared") {
            return self.pieces(module, rest.get(1));
        }
        self.holding(&format!("{}.rs", segs.join("/")))
    }
}

// The names a line may call the crate at `at` by: its directory's last part and its package's name, with and without the
// `l7r_` and `l7r_gate_` prefixes - a shared crate by its package's name alone, its directory's `lane` being a gate crate's too.
fn crate_names(at: &str, toml: &Path) -> Vec<String> {
    let piece = at.starts_with(PIECES);
    let mut out = Vec::new();
    if !piece {
        out.push(at.rsplit('/').next().unwrap_or(at).to_owned());
    }
    let text = std::fs::read_to_string(toml).unwrap_or_default();
    let package = text
        .split("\n[")
        .find(|s| s.starts_with("package]") || s.starts_with("[package]"))
        .unwrap_or_default();
    let name = package.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == "name").then(|| v.trim().trim_matches('"').replace('-', "_"))
    });
    if let Some(name) = name {
        if piece {
            return vec![name];
        }
        for n in [
            name.as_str(),
            name.trim_start_matches("l7r_gate_"),
            name.trim_start_matches("l7r_"),
        ] {
            if !out.iter().any(|o| o == n) {
                out.push(n.to_owned());
            }
        }
    }
    out
}

// A word with its edge punctuation, a possessive `'s` and a `:<line>` suffix taken off, so `docs/process/container.md's` and
// `tests/gate/test_map_vocabulary.py:44` name their files.
fn bare(word: &str) -> &str {
    let edge = |c: char| {
        matches!(
            c,
            '(' | ')' | '`' | '\'' | '"' | ',' | ';' | ':' | '.' | '[' | ']'
        )
    };
    let mut word = word.trim_matches(edge);
    loop {
        let before = word;
        word = word
            .strip_suffix("'s")
            .or_else(|| word.strip_suffix("\u{2019}s"))
            .unwrap_or(word)
            .trim_matches(edge);
        if let Some((head, line)) = word.rsplit_once(':') {
            if !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()) {
                word = head.trim_matches(edge);
            }
        }
        if word == before {
            return word;
        }
    }
}

// `line` without its bracketed labels, `[<word>: <value>]`: a kind (`docs/tooling`), a procedure's name or the record an estimate
// cites is no file the task edits, and two tasks of one kind would else overlap by it. A label opens at no letter or digit before
// it, its word lowercase letters and hyphens; any other bracket (`[docs/a.md]`) stands, and so does one never closed.
fn unlabeled(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('[') {
        out.push_str(before);
        let label = after.split_once(']').filter(|(inside, _)| {
            !out.ends_with(char::is_alphanumeric)
                && inside.split_once(": ").is_some_and(|(word, _)| {
                    !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
                })
        });
        if let Some((_, past)) = label {
            rest = past;
        } else {
            out.push('[');
            rest = after;
        }
    }
    out + rest
}

// THE PATHS A BOX LINE NAMES (the module's doc), in the line's order, each once - its repository paths alone.
#[must_use]
pub fn named(line: &str) -> Vec<String> {
    named_in(line, &Crates::default())
}

// The page of the procedure `line` is tagged with (`[procedure: close-out]`): the task follows it and does not edit it, so its line
// naming it names no file to edit. Seven close-outs, each line citing its page, ran one at a time by it (2026-12-24).
fn followed(line: &str) -> Option<String> {
    let name = l7r_records::procedure::of(line)?.ok()?;
    Some(format!("{}/{name}.md", l7r_records::procedure::DIR))
}

// THE PATHS A BOX LINE NAMES with `crates` read (the module's doc): its repository paths, and the crates its Rust names name.
#[must_use]
pub fn named_in(line: &str, crates: &Crates) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // a task that is a file of its own says what it touches, so its prose, which may give a file name as an example, names
    // nothing
    let touches = task_view::touches_of(line).map(|said| said.replace(',', " "));
    let said = touches
        .as_deref()
        .map_or_else(|| unlabeled(line), Into::into);
    let followed = followed(line);
    for word in said.split_whitespace() {
        let word = bare(word);
        let word = word.split('*').next().unwrap_or_default();
        let word = word.trim_end_matches('/');
        // a setting by its one name, so two tasks that name it by its two still meet
        let word = &*l7r_text::settings_dir::named(word);
        if word.starts_with(CITED) || followed.as_deref() == Some(word) {
            continue;
        }
        let found = if TOPS
            .iter()
            .any(|t| word.len() > t.len() && word.starts_with(t))
        {
            let at = if word.starts_with("rust/") {
                widened(word)
            } else {
                word.to_owned()
            };
            // the bare folder of crates is where a search ran, not what the task edits (the module's doc)
            if at == word && crates.holds_crates(word) {
                continue;
            }
            vec![at]
        } else if lookup::in_numbered(word).is_some() {
            // a feature's file by its number, `F498/plan.md`, the form it has wherever the feature stands (498 FR-009)
            vec![word.to_owned()]
        } else if word.contains("::") {
            crates.of_module(word)
        } else if Path::new(word).extension().is_some_and(|e| e == "rs") && !word.starts_with('/') {
            crates.holding(word)
        } else {
            Vec::new()
        };
        for path in found.into_iter().map(|p| crates.alone(p)) {
            if !out.contains(&path) {
                out.push(path);
            }
        }
    }
    out
}

// A path under a Rust crate's `src/` or `tests/` widened to the crate's directory, any other as written.
fn widened(word: &str) -> String {
    let parts: Vec<&str> = word.split('/').collect();
    match parts.iter().position(|p| *p == "src" || *p == "tests") {
        Some(i) if i > 1 => parts[..i].join("/"),
        _ => word.to_owned(),
    }
}

// The open box lines of each feature asked, by key, read once.
struct Lines<'a> {
    clone: &'a Path,
    reads: &'a super::super::Reads,
    by_key: BTreeMap<String, Vec<(String, String)>>,
    // The clone's crates, read at the first line asked.
    crates: Option<Crates>,
}

impl Lines<'_> {
    // The paths the box lines of `tasks` in the feature keyed `key` name.
    fn of(&mut self, key: &str, tasks: &[String]) -> Vec<String> {
        let (clone, reads) = (self.clone, self.reads);
        let open = self.by_key.entry(key.to_owned()).or_insert_with(|| {
            dir_of(clone, key)
                .as_deref()
                .map(|d| boxes(d, reads).0)
                .unwrap_or_default()
        });
        let crates = self.crates.get_or_insert_with(|| Crates::read(clone));
        let mut out = Vec::new();
        for (id, title) in open.iter().filter(|(id, _)| tasks.contains(id)) {
            for p in named_in(&format!("- [ ] {id} {title}"), crates) {
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
        out
    }
}

// A held tree's paths with no entry in flight: its tasks' lines', else the crates its brief named ([`crates_of`]).
fn of_tree(lines: &mut Lines<'_>, common: &Path, t: &Tree) -> Vec<String> {
    let named = lines.of(&t.feature, &t.tasks);
    if named.is_empty() {
        crates_of(common, &t.tree)
    } else {
        named
    }
}

// `paths` as an entry, so [`overlap`] reads them.
fn as_entry(paths: Vec<String>) -> Entry {
    Entry {
        files: paths,
        ..Entry::default()
    }
}

// THE WORK NO HELD TREE OVERLAPS: `work` less each piece that overlaps a held builder's tree of `held` (the module's doc says
// which pieces are asked), `boards` the queues read and `clone` the clone whose features' lines are read, through the ranking's
// `reads`.
pub fn unclash(
    work: &mut Vec<Work>,
    clone: &Path,
    reads: &super::super::Reads,
    held: &[Tree],
    boards: &[Board],
    passed: &mut Vec<super::Passed>,
) {
    let mut lines = Lines {
        clone,
        reads,
        by_key: BTreeMap::new(),
        crates: None,
    };
    let flying = |t: &Tree| {
        let b = boards.iter().find(|b| b.key == t.feature)?;
        b.entries.iter().zip(&b.states).find_map(|(e, s)| {
            let ours = e.tasks.iter().any(|x| t.tasks.contains(x));
            (ours && matches!(s, State::InFlight(_))).then(|| e.clone())
        })
    };
    let common = super::super::common_of(clone);
    let trees: Vec<(&Tree, Entry)> = held
        .iter()
        .filter(|t| !t.free() && !t.reserved())
        .map(|t| {
            let e = flying(t).unwrap_or_else(|| as_entry(of_tree(&mut lines, &common, t)));
            (t, e)
        })
        .collect();
    if trees.is_empty() {
        return;
    }
    let mut paths_of = |w: &Work| -> Option<Entry> {
        match w.source {
            Source::Repair(_) => None,
            Source::Unlisted(_) if w.blocking || w.detection => None,
            Source::Entry(line) => boards
                .iter()
                .find(|b| b.key == w.key)?
                .entries
                .iter()
                .find(|e| e.line == line)
                .cloned(),
            Source::Unlisted(_) => Some(as_entry(lines.of(&w.key, &w.tasks))),
        }
    };
    work.retain(|w| {
        let Some(mine) = paths_of(w) else {
            return true;
        };
        // a tree held for this very work is no clash: its own entry or task is never offered beside it anyway
        let other = |t: &&(&Tree, Entry)| {
            !(t.0.feature == w.key && t.0.tasks.iter().any(|x| w.tasks.contains(x)))
        };
        // the tree it overlaps is named, so a pool with no pick says why
        let Some((t, at)) = trees
            .iter()
            .filter(other)
            .find_map(|(t, e)| overlap(&mine, e).map(|at| (t, at)))
        else {
            return true;
        };
        // a path named as evidence holds the task back too, so the way to free it is said
        let way = match w.source {
            Source::Unlisted(_) => EVIDENCE,
            _ => "",
        };
        let why = format!(
            "overlaps {} {}'s held tree at {at}{way}",
            t.feature,
            t.tasks.join(",")
        );
        for task in &w.tasks {
            passed.push(super::Passed {
                name: format!("{} {task}", w.key),
                why: why.clone(),
            });
        }
        false
    });
}
