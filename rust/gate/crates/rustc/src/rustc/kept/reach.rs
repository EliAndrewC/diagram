// THE TESTS OF THE CRATES BUILT ON A CHANGED CRATE THAT REACH ITS CHANGE (477 T326): `make builder-checks`' step after the dependents'
// compile, `l7r-gate rust test --dependents --crate <dirs>` (`dependents.rs`). 477 T311 changed the plan crate's tick scope; its
// builder's checks tested `plan` and compiled the ten crates built on it, all green, while two of `land`'s tests asserted the old
// scope: develop stood red through check-2159 to check-2161 until 477 T320 mended them. Every dependent's whole suite is the dear way
// (`plan` has ten); this picks the tests that can see the change.
//
// What a change reaches, read by the readers scan's lines (`readers.rs`'s [`Source`]: strings, characters and comments blanked, a
// function ended at its closing brace): the functions of the named crates holding a line the delta changed - `git diff` against
// the merge base, the work tree included, and the untracked files - the start. Each crate is closed over its own functions - one
// is reached where a call of its body resolves to a reached function (`scope.rs`, 477 T327: by its module, its `use` declarations
// and its `impl` blocks, never by a bare name) or it names a changed item - and passes on to the crates built on it only the names
// they can call: its reached `pub` functions and the changed `pub` items, met there through a method (`.x`, only for a function
// taking `self`), or for a function a path or its module's `use` naming where it is - a segment of its module path or its crate's
// name (477 T337) - and for an item a path or any `use` naming the crate. The dependents' tests among the reached are what runs.
// Label: the algorithmically easier route - modules, imports and blocks read by lines, not a type-checked call graph: a method call
// reaches every like-named function taking `self`, and a path's word is matched, not resolved, so it errs toward running more; a
// test is reached by any static call path, whether or not its run takes that branch; what it can miss
// is a test reaching the change only through a function passed by name uncalled, a non-function item of a dependent (a `static`
// calling it), a re-export under another name or into a module outside its own path (an `x` of `tick::refusal` called as
// `other::x(`; as `tick::x(` or `<crate>::x(` it is met), a call `scope.rs` names as missed, or a test outside `src/` (none in the gate's
// crates, 2026-12-09) - the landing's gate still runs every crate whole.
//
// A changed line in no function: an item's (a `struct`'s field, a `const`'s value) is that item's name, found on the line or the
// nearest above; an attribute's is the item below it, the type holding the field or variant below it, or the one item in the
// macro's block below it (`thread_local! { static X .. }`); a `use` (every line of it, and an attribute
// above it), a `mod x;`, a brace, an `impl` line or a crate attribute changes no behavior the compile has not already checked (489
// T79: 143 of 275 replayed changes held a line no rule named, 1 with these). A line none of these names - an attribute above an `impl` is one - makes the run every dependent's whole suite,
// said why.
// The named crates' own test modules (a module path holding `tests`) start nothing and pass nothing on: no dependent calls them.
//
// THE NAMED CRATES' OWN TESTS (489 T80, [`own`], `reaching.rs`): the same closure over the named crates alone, their test modules read
// too - a changed test is reached itself, a changed helper or item of a test module reaches the tests that use it - and still
// passed to no other crate.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::readers::{fn_end, joined, module_of, modules_in, Func, Source};
use super::{git_z, re};

mod scope;

use scope::{Id, Scope};

// A function's block, where it is one's: the block's names and whether the function takes `self`.
type Member = Option<(Vec<String>, bool)>;

// What a crate is passed by the crates it builds on: the names, the words each is named by, the words a crate is named by.
type Passed<'a> = (
    &'a BTreeMap<String, Kind>,
    &'a BTreeMap<String, BTreeSet<String>>,
    &'a BTreeSet<String>,
);

// An item's opening, its name captured: a type, a constant, a static, a module, a macro or a function; never a field's type
// (`&'static str`, `*const u8`).
static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?<!['*])\b(?:struct|enum|union|trait|type|const|static|mod)\s+(?!fn\b)(\w+)|\bmacro_rules!\s*(\w+)|\bfn\s+(\w+)",
    )
});

// A line outside every function that changes nothing a test can see past the compile: a `use`, a `mod x;`, an `impl` line, a crate
// attribute or a lone brace.
// A `use` declaration's opening: the words to its `;` are what it imports.
static USE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s"));

// A type's opening, whose fields or variants its braces or parentheses hold.
static HOLDER: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|union)\s"));

// A macro's call opening a block, whose items it declares (`thread_local! {`).
static BLOCK: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:\w+::)*\w+!\s*\{"));

// A crate root's public module or re-export: a name other crates reach its items through.
static PUB_ROOT: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*pub\s+(?:mod|use)\s"));

static INERT: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^\s*(?:(?:pub(?:\([^)]*\))?\s+)?(?:use\s|mod\s+\w+\s*;)|impl\b|#!\[|[{}()\];,]*\s*$)")
});

// What a change of the named crates reaches: the changed names, and each dependent's tests reaching them.
pub(in super::super) struct Reached {
    // The names the delta changed, the closure's start.
    pub(in super::super) changed: Vec<String>,
    // Each dependent's manifest with the test paths, from its crate's root as libtest names them, that reach a changed name.
    pub(in super::super) each: Vec<(PathBuf, Vec<String>)>,
}

// The source files of a crate's `src/`, each read with its module path.
fn sources(manifest: &Path) -> Vec<Source> {
    let src = manifest.parent().unwrap_or(Path::new(".")).join("src");
    modules_in(&src)
        .iter()
        .map(|(file, module)| Source::read(file, module))
        .collect()
}

// Is a module path a test module's (`tests`, `x::tests`, `x::tests::y`)?
fn in_tests(module: &str) -> bool {
    module.split("::").any(|m| m == "tests")
}

// The lines (from 0) the delta since `base` changed, by file from the tree's root, under the directories `dirs`: a hunk's new lines,
// or the two lines either side of a removal; an untracked file whole (`usize::MAX`).
pub(in super::super) fn changed_lines(
    root: &Path,
    base: &str,
    dirs: &[String],
) -> BTreeMap<String, BTreeSet<usize>> {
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

// Is line `j` of `source` a plain `pub` declaration, one another crate can name?
fn public(source: &Source, j: usize) -> bool {
    source.code[j].trim_start().starts_with("pub ")
}

// A changed name: whether another crate can name it (`pub`), whether it is a function's, reached only where it is called, and
// whether it is one no method call names - a reached function taking no `self` (477 T327); a changed name is never, as it errs toward
// running more.
#[derive(Clone, Copy, Default)]
struct Kind {
    public: bool,
    func: bool,
    selfless: bool,
}

// A changed line's name, its kind and its module.
type Name = (String, Kind, String);

// The item opening on line `j` of `source` from byte `from` on, where one does.
fn name_at(source: &Source, j: usize, from: usize) -> Option<Name> {
    let code = &source.code[j][from..];
    let caps = ITEM.captures(code).ok()??;
    let (name, func) = match (caps.get(1).or_else(|| caps.get(2)), caps.get(3)) {
        (Some(item), _) => (item, false),
        (None, f) => (f?, true),
    };
    let kind = Kind {
        public: code.trim_start().starts_with("pub "),
        func,
        selfless: false,
    };
    Some((name.as_str().to_owned(), kind, source.modules[j].clone()))
}

// Does line `i` lie in a `use` declaration, its first line to its `;`?
fn in_use(code: &[String], i: usize) -> bool {
    (0..=i)
        .rev()
        .take_while(|j| *j == i || !code[*j].contains(';'))
        .any(|j| USE.is_match(&code[j]).unwrap_or(false))
}

// The line and byte of the first text past the attributes opening at line `at`, the blank lines between skipped.
fn past_attributes(code: &[String], at: usize) -> Option<(usize, usize)> {
    let mut depth = 0usize;
    for (j, line) in code.iter().enumerate().skip(at) {
        for (from, c) in line.char_indices() {
            match c {
                '[' => depth += 1,
                '(' | '{' if depth > 0 => depth += 1,
                ']' | ')' | '}' if depth > 0 => depth -= 1,
                c if depth == 0 && c != '#' && !c.is_whitespace() => return Some((j, from)),
                _ => {}
            }
        }
    }
    None
}

// The first line of the attribute line `i` lies in, where it lies in one.
fn attribute_of(code: &[String], i: usize) -> Option<usize> {
    let start = (0..=i)
        .rev()
        .find(|j| code[*j].trim_start().starts_with("#["))?;
    let within = start == i || past_attributes(code, start).is_none_or(|(j, _)| j > i);
    within.then_some(start)
}

// The type whose fields or variants hold line `i`: of the blocks open there, the innermost opened on a type's own line.
fn holder(source: &Source, i: usize) -> Option<Name> {
    let mut closed = 0usize;
    for j in (0..i).rev() {
        for c in source.code[j].chars().rev() {
            match c {
                '}' | ')' | ']' => closed += 1,
                '{' | '(' | '[' if closed > 0 => closed -= 1,
                '{' | '(' | '[' if HOLDER.is_match(&source.code[j]).unwrap_or(false) => {
                    return name_at(source, j, 0);
                }
                _ => {}
            }
        }
    }
    None
}

// The one item the macro's block opening on line `j` from byte `from` on declares; none where it declares several, or is no block.
fn block_s_item(source: &Source, j: usize, from: usize) -> Option<Name> {
    if !BLOCK.is_match(&source.code[j][from..]).unwrap_or(false) {
        return None;
    }
    let end = fn_end(&source.code, j, from);
    let mut items = (j + 1..=end).filter_map(|k| name_at(source, k, 0));
    items.next().filter(|_| items.next().is_none())
}

// The name a changed line `i` of `source` changes: its function's, the item's it lies in, or for an attribute the item below it, else
// the type holding the field below it or the one item of the macro's block below it; `Ok(None)` for a line no test can see past the compile, or a named crate's test
// where its `own` tests are not asked for; `Err` for a line no rule names.
fn changed_name(source: &Source, i: usize, own: bool) -> Result<Option<Name>, ()> {
    let code = &source.code[i];
    if code.trim().is_empty() {
        return Ok(None);
    }
    if let Some(func) = source.owner(i) {
        let test = !own && (in_tests(&func.module) || source.is_test(func.start));
        let kind = Kind {
            public: public(source, func.start),
            func: true,
            selfless: false,
        };
        return Ok((!test).then(|| (func.name.clone(), kind, func.module.clone())));
    }
    if !own && in_tests(&source.modules[i]) {
        return Ok(None);
    }
    let attribute = code.trim_start().starts_with("#[");
    if INERT.is_match(code).unwrap_or(false) && !attribute {
        return Ok(None);
    }
    if in_use(&source.code, i) {
        return Ok(None);
    }
    if let Some(start) = attribute_of(&source.code, i) {
        let (j, from) = past_attributes(&source.code, start).ok_or(())?;
        if USE.is_match(&source.code[j][from..]).unwrap_or(false) {
            return Ok(None);
        }
        let named = name_at(source, j, from)
            .or_else(|| holder(source, start))
            .or_else(|| block_s_item(source, j, from));
        return named.map(Some).ok_or(());
    }
    // the item a line lies in: named on the line, or on the nearest line above before a closing brace at the line's start
    for j in (0..=i).rev() {
        if let Some(named) = name_at(source, j, 0) {
            // an item ended on its own line holds no line below it (489 T80): a macro's call under a `mod x;` was named `x`
            let ended = j < i && source.code[j].trim_end().ends_with(';');
            return if ended { Err(()) } else { Ok(Some(named)) };
        }
        if j < i && source.code[j].starts_with('}') {
            break;
        }
    }
    Err(())
}

// What a function's body names: every word; the words called (`x(`, `x::<`); each word named through a path or a method with what
// it was named through - the path's segment before it (`plan` of `plan::x`), or `.` for a method (`.x`); and each call as written -
// bare (`x(`), a method's (`.x(`) or through its path's segments (`a::b::x(`, a segment no word, as `>` of `T<u8>::x(`, as `<`).
#[derive(Default)]
struct Said {
    words: BTreeSet<String>,
    calls: BTreeSet<String>,
    through: BTreeMap<String, BTreeSet<String>>,
    called: Vec<Call>,
}

// One call as written: its path's segments before the name (none for a bare call), or a method's.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Call {
    Bare(String),
    Method(String),
    Path(Vec<String>, String),
}

// The segments of the path ending at `end` of `chars` (just past the name's `::`): each word before a `::`, outermost first; a
// segment that is no word (`T<u8>::x`) is `<`.
fn segments(chars: &[char], end: usize) -> Vec<String> {
    let mut segs = Vec::new();
    let mut at = end;
    while at >= 2 && chars[at - 2..at] == [':', ':'] {
        let Some(word) = word_before(chars, at - 2) else {
            segs.push("<".to_owned());
            break;
        };
        at -= 2 + word.chars().count();
        segs.push(word);
    }
    segs.reverse();
    segs
}

// The word ending just before `end` of `chars`, where one does.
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
                let before = &chars[..start];
                if after.starts_with('(') || after.starts_with("::<") {
                    said.calls.insert(word.clone());
                    said.called.push(if before.ends_with(&['.']) {
                        Call::Method(word.clone())
                    } else if before.ends_with(&[':', ':']) {
                        Call::Path(segments(&chars, start), word.clone())
                    } else {
                        Call::Bare(word.clone())
                    });
                }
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

    // Does this body reach one of `names` of a kind - a function called, an item named - where `outside`, for another crate's names,
    // limits it to those met through a path naming that crate (`quals`), a method, or an import from it: for an item any word of a
    // `use` naming that crate (`imported`), for a function a call its own module's `use` resolves into that crate (`called`, 477 T337).
    fn reaches(&self, names: &BTreeMap<String, Kind>, outside: Option<Outside>) -> bool {
        names.iter().any(|(name, kind)| {
            let met = if kind.func {
                self.calls.contains(name)
            } else {
                self.words.contains(name)
            };
            let Some(Outside {
                quals,
                imported,
                called,
                named_by,
            }) = outside
            else {
                return met;
            };
            // a passed function by the words naming where it is (477 T337), an item by any word its crate is named by
            let words = named_by.get(name).unwrap_or(quals);
            let by_path = met
                && self
                    .through
                    .get(name)
                    .is_some_and(|by| by.contains(".") && !kind.selfless || !by.is_disjoint(words));
            by_path
                || if kind.func {
                    called.get(name).is_some_and(|w| !w.is_disjoint(words))
                } else {
                    met && imported.contains(name)
                }
        })
    }
}

// How a function meets another crate's names: the words that crate is named by, every word of a `use` naming it, the names its
// own calls resolve to there with the words of their paths, and each passed function's own words - its module path's segments and
// its crate's names (477 T337).
#[derive(Clone, Copy)]
struct Outside<'a> {
    quals: &'a BTreeSet<String>,
    imported: &'a BTreeSet<String>,
    called: &'a BTreeMap<String, BTreeSet<String>>,
    named_by: &'a BTreeMap<String, BTreeSet<String>>,
}

// The names the delta changed in the named crates' sources, each with its kind, their test modules' too where their `own` tests are
// asked for (a name there is no other crate's to call); `Err` the line no rule names, `<file>:<line>`.
fn changed_in(
    root: &Path,
    named: &[PathBuf],
    base: &str,
    own: bool,
) -> Result<(BTreeMap<String, Kind>, BTreeSet<Id>), String> {
    let src_of = |m: &PathBuf| m.parent().unwrap_or(Path::new(".")).join("src");
    let dirs: Vec<String> = named
        .iter()
        .map(|m| format!("{}src", super::rel_dir(m, root)))
        .collect();
    let (mut changed, mut fns): (BTreeMap<String, Kind>, BTreeSet<Id>) = Default::default();
    let modules: BTreeMap<PathBuf, String> =
        named.iter().flat_map(|m| modules_in(&src_of(m))).collect();
    for (path, lines) in changed_lines(root, base, &dirs) {
        let file = root.join(&path);
        // a file that is no Rust source makes its own crate's run whole (`reaching.rs`)
        if own && !modules.contains_key(&file) {
            continue;
        }
        // the delta is taken under the named crates' `src/` alone, and a removed file is no hunk's (`+++ /dev/null`)
        let src = named
            .iter()
            .map(src_of)
            .find(|s| file.starts_with(s))
            .unwrap_or_default();
        let module = modules.get(&file).cloned();
        let source = Source::read(&file, &module.unwrap_or_else(|| module_of(&file, &src)));
        let picked: Vec<usize> = if lines.contains(&usize::MAX) {
            (0..source.code.len()).collect()
        } else {
            lines
                .into_iter()
                .filter(|i| *i < source.code.len())
                .collect()
        };
        for i in picked {
            match changed_name(&source, i, own) {
                Ok(Some((name, mut kind, module))) => {
                    kind.public &= !in_tests(&module);
                    if kind.func {
                        fns.insert((module, name.clone()));
                    }
                    let was = changed.entry(name).or_default();
                    was.public |= kind.public;
                    was.func |= kind.func;
                }
                Ok(None) => {}
                Err(()) => return Err(format!("{path}:{}", i + 1)),
            }
        }
    }
    Ok((changed, fns))
}

// One function as the closure reads it: its identity, what its body says, the functions of its crate its calls reach
// (`scope.rs`), the names in the crates it builds on its calls reach through its module's `use` declarations (477 T337), whether
// another crate can name it, and whether it takes `self` (a method call names it).
struct Fn {
    id: Id,
    said: Said,
    callees: BTreeSet<Id>,
    outside: BTreeMap<String, BTreeSet<String>>,
    public: bool,
    receiver: bool,
}

// One crate as the closure reads it: its functions, the words of each of its `use` declarations, the words another crate names it
// through, its tests' identities and paths, and the crates of the run it builds on.
struct Unit {
    fns: Vec<Fn>,
    uses: Vec<BTreeSet<String>>,
    names: BTreeSet<String>,
    quals: BTreeSet<String>,
    tests: Vec<(Id, String)>,
    ups: Vec<usize>,
}

// The words another crate names a crate's items through: its package's name, its directory's, and what its root's `pub mod` and
// `pub use` declarations name (the gate's crates keep their module paths, `crate::plan::x`, by re-exports).
fn quals_of(manifest: &Path) -> BTreeSet<String> {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let mut quals = names_of(manifest);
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

// The words a crate itself is named by: its package's name and its directory's.
fn names_of(manifest: &Path) -> BTreeSet<String> {
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    text.lines()
        .find_map(|l| l.trim().strip_prefix("name = \""))
        .map(|n| n.trim_end_matches('"').replace('-', "_"))
        .into_iter()
        .chain(dir.file_name().map(|d| d.to_string_lossy().into_owned()))
        .collect()
}

impl Unit {
    // A crate's unit; a named crate's test modules left out, as no other crate calls them. Each function's calls are resolved
    // against the crate's modules and `use` declarations (`scope.rs`), every file read first - into the crates it builds on by the
    // words they are named by, `upstream`.
    fn of(
        manifest: &Path,
        named: bool,
        ups: Vec<usize>,
        quals: BTreeSet<String>,
        upstream: &BTreeSet<String>,
    ) -> Self {
        let (mut tests, mut uses, mut scope) = (Vec::new(), Vec::new(), Scope::default());
        let sources = sources(manifest);
        for s in &sources {
            scope.module(&s.module);
            let mut within: Option<(BTreeSet<String>, String, usize)> = None;
            for (i, line) in s.code.iter().enumerate() {
                if within.is_none() && USE.is_match(line).unwrap_or(false) {
                    within = Some((BTreeSet::new(), String::new(), i));
                }
                if let Some((words, text, _)) = within.as_mut() {
                    words.extend(Said::of(std::slice::from_ref(line)).words);
                    text.push_str(line);
                    text.push(' ');
                    if line.contains(';') {
                        let (words, text, at) = within.take().unwrap_or_default();
                        scope.import(&s.modules[at], &text);
                        uses.push(words);
                    }
                }
            }
        }
        // each file's functions with the block each is a function of, where one is
        let mut members: Vec<Vec<Member>> = Vec::new();
        for s in &sources {
            let blocks = scope::blocks(s);
            for block in &blocks {
                scope.block(&block.names);
            }
            members.push(s.fns.iter().map(|f| scope::member(s, &blocks, f)).collect());
        }
        for (s, members) in sources.iter().zip(&members) {
            for (f, member) in s.fns.iter().zip(members) {
                scope.def(&f.module, &f.name, member.clone());
            }
        }
        let mut fns = Vec::new();
        for (s, members) in sources.iter().zip(&members) {
            for (f, member) in s.fns.iter().zip(members) {
                if named && in_tests(&f.module) {
                    continue;
                }
                let said = Said::of(&s.code[f.start..=f.end]);
                let own = member.as_ref().map(|(names, _)| names.as_slice());
                let callees = said
                    .called
                    .iter()
                    .flat_map(|call| scope.callees(&f.module, own, call))
                    .collect();
                let mut outside: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
                for call in &said.called {
                    for (name, words) in scope.called_outside(&f.module, call, upstream) {
                        outside.entry(name).or_default().extend(words);
                    }
                }
                let id = (f.module.clone(), f.name.clone());
                if s.is_test(f.start) {
                    tests.push((id.clone(), joined(&f.module, &f.name)));
                }
                fns.push(Fn {
                    id,
                    said,
                    callees,
                    outside,
                    public: public(s, f.start),
                    receiver: member.as_ref().is_some_and(|(_, receiver)| *receiver),
                });
            }
        }
        Unit {
            fns,
            uses,
            names: names_of(manifest),
            quals,
            tests,
            ups,
        }
    }

    // The functions reached in this crate: from its own changed functions `seed` and items `items`, closed over its own functions
    // by the calls each resolves to (`scope.rs`), and from the names `passed` to it by the crates it builds on, met only through a
    // path naming one of them (`quals`), a method or an import from one of them.
    fn close(
        &self,
        (seed, items): (&BTreeSet<Id>, &BTreeMap<String, Kind>),
        (passed, named_by, quals): Passed<'_>,
    ) -> BTreeSet<Id> {
        let imported: BTreeSet<String> = self
            .uses
            .iter()
            .filter(|u| !u.is_disjoint(quals))
            .flatten()
            .cloned()
            .collect();
        let mut own = seed.clone();
        loop {
            let grew: Vec<Id> = self
                .fns
                .iter()
                .filter(|f| {
                    !own.contains(&f.id)
                        && (!f.callees.is_disjoint(&own)
                            || f.said.reaches(items, None)
                            || f.said.reaches(
                                passed,
                                Some(Outside {
                                    quals,
                                    imported: &imported,
                                    called: &f.outside,
                                    named_by,
                                }),
                            ))
                })
                .map(|f| f.id.clone())
                .collect();
            if grew.is_empty() {
                return own;
            }
            own.extend(grew);
        }
    }
}

// The words naming where each function the crates `ups` pass on is, every crate's joined.
fn named_by_of(
    ups: &[usize],
    passed_by: &[BTreeMap<String, BTreeSet<String>>],
) -> BTreeMap<String, BTreeSet<String>> {
    let mut named_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, words) in ups.iter().flat_map(|u| &passed_by[*u]) {
        named_by
            .entry(name.clone())
            .or_default()
            .extend(words.iter().cloned());
    }
    named_by
}

// What the delta since `base` of the crates `named` reaches in each of `dependents` (manifests): `Err` the line no rule names,
// `<file>:<line>`, where every dependent runs whole. Five narrowings, each measured on the live case's change (`plan`'s
// `tick_held`, 2026-12-09): a function's name is reached where it is called, never where a local or a field bears it - by bare
// words `plan`'s closure took 317 of its functions, `at`, `late` and `notes` among them; only a crate's reached `pub` functions and
// changed `pub` items pass to the crates built on it - every reached name crossing, the run took all 684 of `land`'s tests and
// nearly every test of the nine other crates built on `plan`, 15.0 min of `make builder-checks` against 5.5 min without; and a
// passed name is met there only through a path naming its crate, a method or an import from it - met through any path, `plan`'s
// `cli` was every crate's own `super::cli(`, and `land` still ran 677; and a call inside a crate is the function its module,
// imports and blocks name (`scope.rs`, 477 T327) - by bare names `land` ran 676, `lane` 1,027, `task` 523 and `checks` 412, the
// step 375 s at a load of about 50, against 353, 559, 40 and 1 and 167 s, both of `land`'s reds still caught; and a passed function
// is met by a path or an import naming where it is, a bare call only through its own module's `use` (477 T337) - by any word of any
// `use` naming the crate, each function's own `fn cli(` met `plan`'s `cli`, and by any module word `arbiter`'s `cohort::cli(` did:
// `land` ran 355, `lane` 559, `arbiter` 30 and the step 260 s at a load of about 39, against 162, 500 and 0 and 113 s at about 50,
// both reds still caught.
pub(in super::super) fn reached(
    root: &Path,
    named: &[PathBuf],
    dependents: &[PathBuf],
    base: &str,
) -> Result<Reached, String> {
    let (changed, mut each) = closed(root, named, dependents, base, false)?;
    let each = each
        .split_off(named.len())
        .into_iter()
        .map(|(m, tests)| (m, tests.into_iter().filter(|t| t.1).map(|t| t.0).collect()))
        .collect();
    Ok(Reached { changed, each })
}

// The names the delta since `base` changed in the crates `named`, their tests' too, and each one's every test with whether it reaches
// a changed name (489 T80); `Err` as [`reached`]'s.
pub(in super::super) fn own(root: &Path, named: &[PathBuf], base: &str) -> Result<Closed, String> {
    closed(root, named, &[], base, true)
}

// The changed names, and each crate's tests - none of a named crate's where they are not asked for - with whether each is reached.
type Closed = (Vec<String>, Vec<(PathBuf, Vec<(String, bool)>)>);

// The closure of [`reached`] and [`own`]: the named crates first, then the dependents.
fn closed(
    root: &Path,
    named: &[PathBuf],
    dependents: &[PathBuf],
    base: &str,
    own_tests: bool,
) -> Result<Closed, String> {
    let (changed, changed_fns) = changed_in(root, named, base, own_tests)?;
    let items: BTreeMap<String, Kind> = changed
        .iter()
        .filter(|(_, k)| !k.func)
        .map(|(n, k)| (n.clone(), *k))
        .collect();
    let all: Vec<PathBuf> = named.iter().chain(dependents).cloned().collect();
    let quals: Vec<BTreeSet<String>> = all.iter().map(|m| quals_of(m)).collect();
    let units: Vec<Unit> = all
        .iter()
        .enumerate()
        .map(|(k, m)| {
            let ups: Vec<usize> = super::depended(root, m, &all)
                .into_iter()
                .filter_map(|d| all.iter().position(|a| a == d))
                .collect();
            let upstream = ups.iter().flat_map(|u| quals[*u].iter().cloned()).collect();
            let untested = k < named.len() && !own_tests;
            Unit::of(m, untested, ups, quals[k].clone(), &upstream)
        })
        .collect();
    let (no_fns, no_items) = (BTreeSet::new(), BTreeMap::new());
    let mut passed: Vec<BTreeMap<String, Kind>> = vec![BTreeMap::new(); units.len()];
    let mut passed_by: Vec<BTreeMap<String, BTreeSet<String>>> = vec![BTreeMap::new(); units.len()];
    let mut reach: Vec<BTreeSet<Id>> = vec![BTreeSet::new(); units.len()];
    // every crate closed again until none passes on more: a run's crates are few, its chain no deeper than they are many
    loop {
        let mut moved = false;
        for (k, unit) in units.iter().enumerate() {
            let own = k < named.len();
            let upstream: BTreeMap<String, Kind> =
                unit.ups.iter().flat_map(|u| passed[*u].clone()).collect();
            let named_by = named_by_of(&unit.ups, &passed_by);
            let quals: BTreeSet<String> = unit
                .ups
                .iter()
                .flat_map(|u| units[*u].quals.iter().cloned())
                .collect();
            let seed = if own {
                (&changed_fns, &items)
            } else {
                (&no_fns, &no_items)
            };
            let got = unit.close(seed, (&upstream, &named_by, &quals));
            // a name passes as selfless only where every reached function bearing it takes no `self`, named by the words of where each
            // such function is (477 T337)
            let mut on: BTreeMap<String, Kind> = BTreeMap::new();
            let mut by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            let passes = |f: &&Fn| f.public && got.contains(&f.id) && !in_tests(&f.id.0);
            for f in unit.fns.iter().filter(passes) {
                let words = by.entry(f.id.1.clone()).or_default();
                words.extend(
                    f.id.0
                        .split("::")
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned),
                );
                words.extend(unit.names.iter().cloned());
                let was = on.entry(f.id.1.clone()).or_insert(Kind {
                    public: true,
                    func: true,
                    selfless: true,
                });
                was.selfless &= !f.receiver;
            }
            on.extend(
                changed
                    .iter()
                    .filter(|(_, kind)| own && kind.public)
                    .map(|(name, kind)| (name.clone(), *kind)),
            );
            if got != reach[k] || on.keys().ne(passed[k].keys()) {
                (reach[k], passed[k], passed_by[k], moved) = (got, on, by, true);
            }
        }
        if !moved {
            break;
        }
    }
    let each = all
        .into_iter()
        .zip(units.iter().zip(&reach))
        .map(|(m, (unit, reach))| {
            let mut tests: BTreeMap<String, bool> = BTreeMap::new();
            for (id, path) in &unit.tests {
                *tests.entry(path.clone()).or_default() |= reach.contains(id);
            }
            (m, tests.into_iter().collect())
        })
        .collect();
    Ok((changed.into_keys().collect(), each))
}
