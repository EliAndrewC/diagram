//! THE TESTS OF THE CRATES BUILT ON A CHANGED CRATE THAT REACH ITS CHANGE (477 T326): `make builder-checks`' step after the dependents'
//! compile, `l7r-gate rust test --dependents --crate <dirs>` (`dependents.rs`). 477 T311 changed the plan crate's tick scope; its
//! builder's checks tested `plan` and compiled the ten crates built on it, all green, while two of `land`'s tests asserted the old
//! scope: develop stood red through check-2159 to check-2161 until 477 T320 mended them. Every dependent's whole suite is the dear way
//! (`plan` has ten); this picks the tests that can see the change.
//!
//! What a change reaches, read by the readers scan's lines (`readers.rs`'s [`Source`]: strings, characters and comments blanked, a
//! function ended at its closing brace): the functions of the named crates holding a line the delta changed - `git diff` against
//! the merge base, the work tree included, and the untracked files - their names the start. Each crate is closed over its own
//! functions - one is reached where its body calls a reached function (`x(`, `x::<`) or names a changed item - and passes on to the
//! crates built on it only the names they can call: its reached `pub` functions and the changed `pub` items, met there through a
//! path or a method (`::x`, `.x`) or a `use`. The dependents' tests among the reached are what runs. Label: the algorithmically
//! easier route - names, not a resolved call graph: a like-named function's call is reached too, so it errs toward running more;
//! what it can miss is a test reaching the change only through a function passed by name uncalled, a non-function item of a
//! dependent (a `static` calling it), a re-export under another name, or a test outside `src/` (none in the gate's crates,
//! 2026-12-09) - the landing's gate still runs every crate whole.
//!
//! A changed line in no function: an item's (a `struct`'s field, a `const`'s value) is that item's name, found on the line or the
//! nearest above; an attribute's is the item below it; a `use`, a `mod x;`, a brace, an `impl` line or a crate attribute changes no
//! behavior the compile has not already checked. A line none of these names makes the run every dependent's whole suite, said why.
//! The named crates' own test modules (a module path holding `tests`) start nothing and pass nothing on: no dependent calls them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::readers::{joined, module_of, Source};
use super::{git_z, re};

/// An item's opening, its name captured: a type, a constant, a static, a module, a macro or a function.
static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:struct|enum|union|trait|type|const|static|mod)\s+(?!fn\b)(\w+)|\bmacro_rules!\s*(\w+)|\bfn\s+(\w+)",
    )
});

/// A line outside every function that changes nothing a test can see past the compile: a `use`, a `mod x;`, an `impl` line, a crate
/// attribute or a lone brace.
/// A `use` declaration's opening: the words to its `;` are what it imports.
static USE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s"));

/// A crate root's public module or re-export: a name other crates reach its items through.
static PUB_ROOT: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*pub\s+(?:mod|use)\s"));

static INERT: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^\s*(?:(?:pub(?:\([^)]*\))?\s+)?(?:use\s|mod\s+\w+\s*;)|impl\b|#!\[|[{}()\];,]*\s*$)")
});

/// What a change of the named crates reaches: the changed names, and each dependent's tests reaching them.
pub(in super::super) struct Reached {
    /// The names the delta changed, the closure's start.
    pub(in super::super) changed: Vec<String>,
    /// Each dependent's manifest with the test paths, from its crate's root as libtest names them, that reach a changed name.
    pub(in super::super) each: Vec<(PathBuf, Vec<String>)>,
}

/// The source files of a crate's `src/`, each read with its module path.
fn sources(manifest: &Path) -> Vec<Source> {
    let src = manifest.parent().unwrap_or(Path::new(".")).join("src");
    let mut files = Vec::new();
    super::super::rust_sources(&src, &mut files);
    files.sort();
    files
        .iter()
        .map(|file| Source::read(file, &module_of(file, &src)))
        .collect()
}

/// Is a module path a test module's (`tests`, `x::tests`, `x::tests::y`)?
fn in_tests(module: &str) -> bool {
    module.split("::").any(|m| m == "tests")
}

/// The lines (from 0) the delta since `base` changed, by file from the tree's root, under the directories `dirs`: a hunk's new lines,
/// or the two lines either side of a removal; an untracked file whole (`usize::MAX`).
fn changed_lines(root: &Path, base: &str, dirs: &[String]) -> BTreeMap<String, BTreeSet<usize>> {
    let mut lines: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    let mut args = vec!["diff", "--no-renames", "--no-color", "-U0", base, "--"];
    args.extend(dirs.iter().map(String::as_str));
    let diff = crate::plan::git_line(root, &args);
    let mut file: Option<String> = None;
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("+++ ") {
            file = path.strip_prefix("b/").map(str::to_owned);
        } else if let (Some(f), Some(hunk)) = (&file, line.strip_prefix("@@ ")) {
            let new = hunk.split(' ').nth(1).unwrap_or_default();
            let mut parts = new.trim_start_matches('+').split(',');
            let start: usize = parts.next().unwrap_or_default().parse().unwrap_or(0);
            let count: usize = parts.next().map_or(1, |c| c.parse().unwrap_or(1));
            let taken: Vec<usize> = if count == 0 {
                vec![start.saturating_sub(1), start]
            } else {
                (start - 1..start - 1 + count).collect()
            };
            lines.entry(f.clone()).or_default().extend(taken);
        }
    }
    let mut untracked = vec!["ls-files", "-z", "--others", "--exclude-standard", "--"];
    untracked.extend(dirs.iter().map(String::as_str));
    for path in git_z(root, &untracked) {
        lines.entry(path).or_default().insert(usize::MAX);
    }
    lines
}

/// Is line `j` of `source` a plain `pub` declaration, one another crate can name?
fn public(source: &Source, j: usize) -> bool {
    source.code[j].trim_start().starts_with("pub ")
}

/// A changed name: whether another crate can name it (`pub`), and whether it is a function's, reached only where it is called.
#[derive(Clone, Copy, Default)]
struct Kind {
    public: bool,
    func: bool,
}

/// The name a changed line `i` of `source` changes, and its kind: its function's, the item's it lies in, or for an attribute the item
/// below it; `Ok(None)` for a line no test can see past the compile, or a named crate's test; `Err` for a line no rule names.
fn changed_name(source: &Source, i: usize) -> Result<Option<(String, Kind)>, ()> {
    let code = &source.code[i];
    if code.trim().is_empty() {
        return Ok(None);
    }
    if let Some(func) = source.owner(i) {
        let test = in_tests(&func.module) || source.is_test(func.start);
        let kind = Kind {
            public: public(source, func.start),
            func: true,
        };
        return Ok((!test).then(|| (func.name.clone(), kind)));
    }
    if in_tests(&source.modules[i]) {
        return Ok(None);
    }
    let attribute = code.trim_start().starts_with("#[");
    if INERT.is_match(code).unwrap_or(false) && !attribute {
        return Ok(None);
    }
    let name_at = |j: usize| -> Option<(String, Kind)> {
        let caps = ITEM.captures(&source.code[j]).ok()??;
        let (name, func) = match (caps.get(1).or_else(|| caps.get(2)), caps.get(3)) {
            (Some(item), _) => (item, false),
            (None, f) => (f?, true),
        };
        let public = public(source, j);
        Some((name.as_str().to_owned(), Kind { public, func }))
    };
    if attribute {
        let below = (i + 1..source.code.len()).find(|j| {
            let t = source.code[*j].trim_start();
            !t.is_empty() && !t.starts_with("#[")
        });
        return below.and_then(name_at).map(Some).ok_or(());
    }
    // the item a line lies in: named on the line, or on the nearest line above before a closing brace at the line's start
    for j in (0..=i).rev() {
        if let Some(named) = name_at(j) {
            return Ok(Some(named));
        }
        if j < i && source.code[j].starts_with('}') {
            break;
        }
    }
    Err(())
}

/// What a function's body names: every word; the words called (`x(`, `x::<`); and each word named through a path or a method with
/// what it was named through - the path's segment before it (`plan` of `plan::x`), or `.` for a method (`.x`).
#[derive(Default)]
struct Said {
    words: BTreeSet<String>,
    calls: BTreeSet<String>,
    through: BTreeMap<String, BTreeSet<String>>,
}

/// The word ending just before `end` of `chars`, where one does.
fn word_before(chars: &[char], end: usize) -> Option<String> {
    let ident = |c: &char| c.is_alphanumeric() || *c == '_';
    let start = chars[..end]
        .iter()
        .rposition(|c| !ident(c))
        .map_or(0, |p| p + 1);
    (start < end).then(|| chars[start..end].iter().collect())
}

impl Said {
    fn of(lines: &[String]) -> Self {
        let mut said = Said::default();
        for line in lines {
            let chars: Vec<char> = line.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                if !(chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                    continue;
                }
                let start = i;
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let after: String = chars[i..].iter().collect::<String>();
                let after = after.trim_start();
                if after.starts_with('(') || after.starts_with("::<") {
                    said.calls.insert(word.clone());
                }
                let before = &chars[..start];
                let by = if before.ends_with(&['.']) {
                    Some(".".to_owned())
                } else if before.ends_with(&[':', ':']) {
                    word_before(chars.as_slice(), start - 2)
                } else {
                    None
                };
                if let Some(by) = by {
                    said.through.entry(word.clone()).or_default().insert(by);
                }
                said.words.insert(word);
            }
        }
        said
    }

    /// Does this body reach one of `names` of a kind - a function called, an item named - where `outside`, for another crate's names,
    /// limits it to those met through a path naming that crate (`quals`), a method, or an import from it (`imported`)?
    fn reaches(
        &self,
        names: &BTreeMap<String, Kind>,
        outside: Option<(&BTreeSet<String>, &BTreeSet<String>)>,
    ) -> bool {
        names.iter().any(|(name, kind)| {
            let met = if kind.func {
                self.calls.contains(name)
            } else {
                self.words.contains(name)
            };
            met && outside.is_none_or(|(quals, imported)| {
                imported.contains(name)
                    || self
                        .through
                        .get(name)
                        .is_some_and(|by| by.contains(".") || !by.is_disjoint(quals))
            })
        })
    }
}

/// The names the delta changed in the named crates' sources, each with its kind; `Err` the line no rule names, `<file>:<line>`.
fn changed_in(
    root: &Path,
    named: &[PathBuf],
    base: &str,
) -> Result<BTreeMap<String, Kind>, String> {
    let src_of = |m: &PathBuf| m.parent().unwrap_or(Path::new(".")).join("src");
    let dirs: Vec<String> = named
        .iter()
        .map(|m| format!("{}src", super::rel_dir(m, root)))
        .collect();
    let mut changed: BTreeMap<String, Kind> = BTreeMap::new();
    for (path, lines) in changed_lines(root, base, &dirs) {
        let file = root.join(&path);
        // the delta is taken under the named crates' `src/` alone, and a removed file is no hunk's (`+++ /dev/null`)
        let src = named
            .iter()
            .map(src_of)
            .find(|s| file.starts_with(s))
            .unwrap_or_default();
        let source = Source::read(&file, &module_of(&file, &src));
        let picked: Vec<usize> = if lines.contains(&usize::MAX) {
            (0..source.code.len()).collect()
        } else {
            lines
                .into_iter()
                .filter(|i| *i < source.code.len())
                .collect()
        };
        for i in picked {
            match changed_name(&source, i) {
                Ok(Some((name, kind))) => {
                    let was = changed.entry(name).or_default();
                    was.public |= kind.public;
                    was.func |= kind.func;
                }
                Ok(None) => {}
                Err(()) => return Err(format!("{path}:{}", i + 1)),
            }
        }
    }
    Ok(changed)
}

/// One crate as the closure reads it: its functions - name, what its body says, whether another crate can name it - the words of
/// each of its `use` declarations, the words another crate names it through, its tests' names and paths, and the crates of the run
/// it builds on.
struct Unit {
    fns: Vec<(String, Said, bool)>,
    uses: Vec<BTreeSet<String>>,
    quals: BTreeSet<String>,
    tests: Vec<(String, String)>,
    ups: Vec<usize>,
}

/// The words another crate names a crate's items through: its package's name, its directory's, and what its root's `pub mod` and
/// `pub use` declarations name (the gate's crates keep their module paths, `crate::plan::x`, by re-exports).
fn quals_of(manifest: &Path) -> BTreeSet<String> {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let mut quals: BTreeSet<String> = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("name = \""))
        .map(|n| n.trim_end_matches('"').replace('-', "_"))
        .into_iter()
        .chain(dir.file_name().map(|d| d.to_string_lossy().into_owned()))
        .collect();
    let lib = std::fs::read_to_string(dir.join("src/lib.rs")).unwrap_or_default();
    for line in lib
        .lines()
        .filter(|l| PUB_ROOT.is_match(l).unwrap_or(false))
    {
        quals.extend(Said::of(&[line.to_owned()]).words.into_iter().filter(|w| {
            !matches!(
                w.as_str(),
                "pub" | "mod" | "use" | "crate" | "self" | "super" | "as"
            )
        }));
    }
    quals
}

impl Unit {
    /// A crate's unit; a named crate's test modules left out, as no other crate calls them.
    fn of(manifest: &Path, named: bool, ups: Vec<usize>) -> Self {
        let (mut fns, mut tests, mut uses) = (Vec::new(), Vec::new(), Vec::new());
        for s in sources(manifest) {
            let mut within: Option<BTreeSet<String>> = None;
            for line in &s.code {
                if within.is_none() && USE.is_match(line).unwrap_or(false) {
                    within = Some(BTreeSet::new());
                }
                if let Some(words) = within.as_mut() {
                    words.extend(Said::of(std::slice::from_ref(line)).words);
                    if line.contains(';') {
                        uses.extend(within.take());
                    }
                }
            }
            for f in s.fns.iter().filter(|f| !(named && in_tests(&f.module))) {
                let said = Said::of(&s.code[f.start..=f.end]);
                fns.push((f.name.clone(), said, public(&s, f.start)));
                if s.is_test(f.start) {
                    tests.push((f.name.clone(), joined(&f.module, &f.name)));
                }
            }
        }
        Unit {
            fns,
            uses,
            quals: quals_of(manifest),
            tests,
            ups,
        }
    }

    /// The functions reached in this crate: from its own `seed`, closed over its own functions, and from the names `passed` to it by
    /// the crates it builds on, met only through a path naming one of them (`quals`), a method or an import from one of them.
    fn close(
        &self,
        seed: &BTreeMap<String, Kind>,
        (passed, quals): (&BTreeMap<String, Kind>, &BTreeSet<String>),
    ) -> BTreeSet<String> {
        let imported: BTreeSet<String> = self
            .uses
            .iter()
            .filter(|u| !u.is_disjoint(quals))
            .flatten()
            .cloned()
            .collect();
        let mut own = seed.clone();
        loop {
            let grew: Vec<String> = self
                .fns
                .iter()
                .filter(|(name, said, _)| {
                    !own.contains_key(name)
                        && (said.reaches(&own, None)
                            || said.reaches(passed, Some((quals, &imported))))
                })
                .map(|(name, ..)| name.clone())
                .collect();
            if grew.is_empty() {
                return own
                    .into_iter()
                    .filter(|(_, k)| k.func)
                    .map(|(n, _)| n)
                    .collect();
            }
            own.extend(grew.into_iter().map(|n| {
                (
                    n,
                    Kind {
                        public: false,
                        func: true,
                    },
                )
            }));
        }
    }
}

/// What the delta since `base` of the crates `named` reaches in each of `dependents` (manifests): `Err` the line no rule names,
/// `<file>:<line>`, where every dependent runs whole. Three narrowings, each measured on the live case's change (`plan`'s
/// `tick_held`, 2026-12-09): a function's name is reached where it is called, never where a local or a field bears it - by bare
/// words `plan`'s closure took 317 of its functions, `at`, `late` and `notes` among them; only a crate's reached `pub` functions and
/// changed `pub` items pass to the crates built on it - every reached name crossing, the run took all 684 of `land`'s tests and
/// nearly every test of the nine other crates built on `plan`, 15.0 min of `make builder-checks` against 5.5 min without; and a
/// passed name is met there only through a path naming its crate, a method or an import from it - met through any path, `plan`'s
/// `cli` was every crate's own `super::cli(`, and `land` still ran 677.
pub(in super::super) fn reached(
    root: &Path,
    named: &[PathBuf],
    dependents: &[PathBuf],
    base: &str,
) -> Result<Reached, String> {
    let changed = changed_in(root, named, base)?;
    let all: Vec<PathBuf> = named.iter().chain(dependents).cloned().collect();
    let units: Vec<Unit> = all
        .iter()
        .enumerate()
        .map(|(k, m)| {
            let ups = super::depended(root, m, &all)
                .into_iter()
                .filter_map(|d| all.iter().position(|a| a == d))
                .collect();
            Unit::of(m, k < named.len(), ups)
        })
        .collect();
    let none = BTreeMap::new();
    let mut passed: Vec<BTreeMap<String, Kind>> = vec![BTreeMap::new(); units.len()];
    let mut reach: Vec<BTreeSet<String>> = vec![BTreeSet::new(); units.len()];
    // every crate closed again until none passes on more: a run's crates are few, its chain no deeper than they are many
    loop {
        let mut moved = false;
        for (k, unit) in units.iter().enumerate() {
            let own = k < named.len();
            let upstream: BTreeMap<String, Kind> =
                unit.ups.iter().flat_map(|u| passed[*u].clone()).collect();
            let quals: BTreeSet<String> = unit
                .ups
                .iter()
                .flat_map(|u| units[*u].quals.iter().cloned())
                .collect();
            let got = unit.close(if own { &changed } else { &none }, (&upstream, &quals));
            let func = Kind {
                public: true,
                func: true,
            };
            let on: BTreeMap<String, Kind> = unit
                .fns
                .iter()
                .filter(|(name, _, public)| *public && got.contains(name))
                .map(|(name, ..)| (name.clone(), func))
                .chain(
                    changed
                        .iter()
                        .filter(|(_, kind)| own && kind.public)
                        .map(|(name, kind)| (name.clone(), *kind)),
                )
                .collect();
            if got != reach[k] || on.keys().ne(passed[k].keys()) {
                (reach[k], passed[k], moved) = (got, on, true);
            }
        }
        if !moved {
            break;
        }
    }
    let each = dependents
        .iter()
        .enumerate()
        .map(|(d, m)| {
            let k = named.len() + d;
            let tests: BTreeSet<String> = units[k]
                .tests
                .iter()
                .filter(|(name, _)| reach[k].contains(name))
                .map(|(_, path)| path.clone())
                .collect();
            (m.clone(), tests.into_iter().collect())
        })
        .collect();
    Ok(Reached {
        changed: changed.into_keys().collect(),
        each,
    })
}
