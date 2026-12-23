// THE HELD TREES' PATHS (470 T27, found 2026-12-02): the overlap rule (T297) held back a READY entry only from the ENTRIES in
// flight, so a held tree whose task no queue line names held nothing back, and an unlisted task was checked against nothing. Features
// 467 to 474 had no queues, so on 2026-12-01/02 six 467 shell-walk tasks (T12, T13, T14, T18, T19, T20) and T37/T38 edited
// `rust/guard/shared/records/src/tree*` in parallel, and 5 of the night's 8 regressions came from that crate (467 T40, T45, T50, T52, T53:
// file size, rustfmt, lint, a regex limit, an argument-count compile break). Here every piece of work but a lane repair is checked
// against EVERY held builder's tree, by the module's overlap rule ([`super::super::overlap`]), and passed over where it overlaps one.
//
// WHOSE PATHS: a queue entry's are its `crates=` and `files=`, its author's; a task no queue line names has the paths its box line
// names ([`named`]) - a path under a Rust crate's `src/` or `tests/` widened to the crate's directory, since the night's regressions
// were crate-wide (a format, a lint, a compile break), any other repository path as written up to a glob. A held tree's paths are its
// in-flight entry's, else its tasks' lines', else the crates its brief named (470 T35: `make builder-brief CRATE=`, kept on its
// registry entry, `builder_pool::crates_of` - T27's "or, naming none, its crate's paths from its brief", the tier review's f137).
// Work whose paths are none (a measurement entry, a line naming no path, a tree briefed with no `CRATE=`) overlaps nothing, as
// T297's measurement does; a task not yet briefed has no brief, so its line is all there is.
//
// A LINE'S RUST NAMES (r132, the tier review's f137 and f138): five of the eight 467 lines that broke the shared crate named no
// repository path - `l7r_tree_walk::tree's`, `tree/quoted.rs`, `bind.rs` - so they overlapped nothing. [`Crates`] reads the clone's Rust
// crates once, and [`named_in`] widens a module path (`l7r_tree_walk::tree`: a crate by its directory's or package's name, else its
// segments as a file, `policy::held` is `policy/held.rs`) and a relative `.rs` path (`tree/quoted.rs`, `bind.rs`: every crate
// holding a file so ending) to the crates they name, at most [`MOST`] of them. A trailing `'s` or `:<line>` is no part of a path.
// A line's bracketed labels (`[kind: docs/tooling]`) name no path ([`unlabeled`], 497 T41).
// The shared crate is five since 494 T40: an older line's `shared::<m>` or `l7r_shared::<m>` names the piece that holds `<m>.rs`.
//
// A lane repair is never held back: it is the lane's own entry, answered by the task's own builder.
//
// NOR IS A BLOCKING OR DETECTION TASK NO QUEUE LINE NAMES (501 T62): its paths are read out of its line's prose, a guess, and a clash
// guessed wrong costs it hours where one guessed right costs a hand-in's merge. WHY: on 2026-12-21 501 T49, [blocking] and first of
// the priority, a one-line fix in rust/gate/crates/measure_lane, stood unoffered from 491 T24's take at 22:22Z: its line cites the
// test that refused the scan (`regex_scans.rs`) and T24's a slow one (`documents::item_labels`), both of rust/gate/crates/checks.
// A queue entry's paths are its author's, so it is held back whatever its class.
// GUARD_EDIT_OK: feature 470 T27 - work checked against every held tree by the paths its line names
// GUARD_EDIT_OK: feature 501 T62 - an unlisted blocking or detection task never held back by paths guessed from prose
// GUARD_EDIT_OK: feature 497 T41 - a line's bracketed labels read as no path, so two tasks of one kind do not overlap by it

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::super::{overlap, Entry, State};
use super::{boxes, dir_of, Board, Source, Tree, Work};
use l7r_base::builder_pool::crates_of;
use l7r_records::features::task_view;

// The repository's top directories a path in a line starts with.
const TOPS: [&str; 11] = [
    "rust/",
    "scripts/",
    "tests/",
    "dev/",
    "docs/",
    "specs/",
    "l7r/",
    "pool/",
    "research/",
    ".claude/",
    ".tooling/",
];

// The most crates a Rust name may widen to (a GUESS, r132, a knob): `tree.rs` names three crates' files, `lib.rs` 35 and
// `tests.rs` hundreds - a name that common says nothing of where the work is, so it names none.
pub const MOST: usize = 3;

// What frees a task its own line's path holds back where it edits nothing there (494 T67): 494 T62 stood unoffered at place 1 of
// the run list on 2026-12-19, its line naming the path as evidence. A queue entry's paths are its `crates=` and `files=`.
pub const EVIDENCE: &str = ", a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)";

// Where the shared crates stand, each a directory of it (494 T40).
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

// A word with its edge punctuation, a possessive `'s` and a `:<line>` suffix taken off (f138: `docs/process/container.md's` and
// `tests/gate/test_map_vocabulary.py:44` name their files).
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

// `line` without its bracketed labels, `[<word>: <value>]` (497 T41): a kind (`docs/tooling`), a procedure's name or the record an
// estimate cites is no file the task edits. A label opens at no letter or digit before it, its word lowercase letters and hyphens;
// any other bracket (`[docs/a.md]`) stands, and so does one never closed.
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

// THE PATHS A BOX LINE NAMES with `crates` read (the module's doc): its repository paths, and the crates its Rust names name.
#[must_use]
pub fn named_in(line: &str, crates: &Crates) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // a task that is a file of its own says what it touches, so its prose names nothing (498 T07): 495 T29 was passed over on
    // 2026-12-19 for two file names its line gave as examples
    let touches = task_view::touches_of(line).map(|said| said.replace(',', " "));
    let said = touches
        .as_deref()
        .map_or_else(|| unlabeled(line), Into::into);
    for word in said.split_whitespace() {
        let word = bare(word);
        let word = word.split('*').next().unwrap_or_default();
        let word = word.trim_end_matches('/');
        let found = if TOPS
            .iter()
            .any(|t| word.len() > t.len() && word.starts_with(t))
        {
            vec![if word.starts_with("rust/") {
                widened(word)
            } else {
                word.to_owned()
            }]
        } else if word.contains("::") {
            crates.of_module(word)
        } else if Path::new(word).extension().is_some_and(|e| e == "rs") && !word.starts_with('/') {
            crates.holding(word)
        } else {
            Vec::new()
        };
        for path in found {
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

// A held tree's paths with no entry in flight: its tasks' lines', else the crates its brief named ([`crates_of`], 470 T35).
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

// THE WORK NO HELD TREE OVERLAPS: `work` less each piece but a lane repair that overlaps a held builder's tree of `held` (the
// module's doc), `boards` the queues read and `clone` the clone whose features' lines are read, through the ranking's `reads`.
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
        // GUARD_EDIT_OK: feature 470 T68 - the tree it overlaps named, so a pool with no pick says why
        let Some((t, at)) = trees
            .iter()
            .filter(other)
            .find_map(|(t, e)| overlap(&mine, e).map(|at| (t, at)))
        else {
            return true;
        };
        // GUARD_EDIT_OK: feature 494 T67 - a path named as evidence holds the task back too, so the way to free it is said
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
