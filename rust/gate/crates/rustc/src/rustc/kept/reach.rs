// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests
// THE TESTS OF THE CHANGED CRATES THAT REACH THEIR CHANGE: what `test --reaching` picks (`reaching.rs`). Running every test of each changed
// crate would find what a change breaks at a high cost; this picks the tests that can see the change ([`own`]).
//
// What a change reaches, read by the readers scan's lines (`readers.rs`'s [`Source`]: strings, characters and comments blanked, a
// function ended at its closing brace): the functions of the named crates, tests among them, holding a line the delta changed - `git
// diff` against the merge base, the work tree included, and the untracked files - the start. Each crate is closed over its own functions
// - one is reached where a call of its body, or a function it hands on by name (`map(x)`, a table's `a::x`), resolves to a reached function
// (`scope.rs`: by its module, its `use` declarations and its `impl` blocks, never by a bare name) or it names a changed or reached item,
// and an item (a `static`, a `const`, a type, a macro) is reached where its own text does either, a name that a format string captures (`{WIDE}`) being named as any other - and passes on to the
// crates built on it only the names they can call: its reached `pub` functions and the changed or reached `pub` items, met there through a
// method (`.x`, only for a function taking `self`), or for a function a path or its module's `use` naming where it is - a segment of its
// module path or its crate's name - and for an item a path or any `use` naming the crate. The tests among the reached are what runs.
//
// A function or an item whose own text compiles a changed file in (`include_str!("x.rs")`) is reached as well, whatever line of that file
// changed: what it reads is the file's text, its comments too.
//
// Label: the algorithmically easier route - modules, imports and blocks read by lines, not a type-checked call graph: a method call
// reaches every like-named function taking `self`, and a path's word is matched, not resolved, so it errs toward running more; a test is
// reached by any static call path, whether or not its run takes that branch. What it can miss is a test reaching the change only through
// a function handed on by a bare name that the body handing it on also gives a variable, a trait's function the language calls
// (`Display::fmt`, `Drop::drop`), a re-export under another name or into a module outside its own path (an `x` of `tick::refusal` called as `other::x(`; as `tick::x(` or `<crate>::x(` it is met),
// a call `scope.rs` names as missed, a file compiled in by a path built at compile time (`concat!`) or outside every function and item, or
// a test outside `src/`. The landing's gate still runs every crate whole.
//
// A changed line in no function: an item's (a `struct`'s field, a `const`'s value) is that item's name, found on the line or the
// nearest above; an attribute's is the item below it, the type holding the field or variant below it, or the one item in the
// macro's block below it (`thread_local! { static X .. }`); a `use` (every line of it, and an attribute above it), a `mod x;`, a
// brace, an `impl` line or a crate attribute changes no behavior the compile has not already checked. A line inside a string is code
// though the blanking leaves nothing of it, or a comma: it is its function's or its item's, where a comment's line is none's. A line none of these
// names - an attribute above an `impl` is one - makes the run every crate's whole suite, said why.
//
// A changed test is reached itself, and a changed helper or item of a test module (a module path holding `tests`) reaches the tests that
// use it; neither passes to another crate, as none calls them.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::diff::{rows, Row};
use karo_gate_rustc_base::uncommented;

use super::code::compiled_in;
use super::re;
use super::readers::{fn_end, joined, modules_in, opens, Func, Source};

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

// A `use` declaration's opening: the words to its `;` are what it imports.
static USE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s"));

// A type's opening, whose fields or variants its braces or parentheses hold.
static HOLDER: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|union)\s"));

// A macro's call opening a block, whose items it declares (`thread_local! {`).
static BLOCK: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:\w+::)*\w+!\s*\{"));

// A crate root's public module or re-export: a name other crates reach its items through.
static PUB_ROOT: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*pub\s+(?:mod|use)\s"));

// A line outside every function that changes nothing a test can see past the compile: a `use`, a `mod x;`, an `impl` line, a crate
// attribute or a lone brace.
static INERT: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^\s*(?:(?:pub(?:\([^)]*\))?\s+)?(?:use\s|mod\s+\w+\s*;)|impl\b|#!\[|[{}()\];,]*\s*$)")
});

// An item another item or a function names - a constant, a static, a type or a macro - up to the end of its name, captured; never a
// trait or a module, whose block holds functions followed by their own names.
static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|static|type|struct|enum|union)\s+|macro_rules!\s*)(\w+)",
    )
});

// The words a line that [`NAMED`] meets opens with.
const NAMED_WORDS: [&str; 7] = [
    "const",
    "static",
    "type",
    "struct",
    "enum",
    "union",
    "macro_rules",
];

// The source files of a crate's `src/`, each read with its module path.
fn sources(manifest: &Path) -> Vec<Source> {
    let src = manifest.parent().unwrap_or(Path::new(".")).join("src");
    modules_in(&src)
        .iter()
        .map(|(file, module)| Source::read(file, module))
        .collect()
}

// The files `manifest`'s sources are, those they load of another crate with them, as paths from `root`.
pub(in super::super) fn module_files(root: &Path, manifest: &Path) -> BTreeSet<String> {
    let src = manifest.parent().unwrap_or(Path::new(".")).join("src");
    modules_in(&src)
        .iter()
        .filter_map(|(file, _)| file.strip_prefix(root).ok())
        .map(|file| file.display().to_string())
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
    let since = karo_base::untracked::since(root, base);
    let mut args = vec!["diff", "--no-renames", "--no-color", "-U0"];
    args.extend(since.iter().map(String::as_str));
    args.push("--");
    args.extend(dirs.iter().map(String::as_str));
    let diff = crate::plan::git_line(root, &args);
    let mut file: Option<String> = None;
    for row in rows(&diff) {
        if let Row::New(path) = row {
            file = path.map(str::to_owned);
        } else if let (Some(f), Row::Hunk { new, .. }) = (&file, row) {
            let (start, count) = new;
            let taken: Vec<usize> = if count == 0 {
                vec![start.saturating_sub(1), start]
            } else {
                (start - 1..start - 1 + count).collect()
            };
            lines.entry(f.clone()).or_default().extend(taken);
        }
    }
    let under: Vec<&str> = dirs.iter().map(String::as_str).collect();
    for path in karo_base::untracked::under(root, &under) {
        lines.entry(path).or_default().insert(usize::MAX);
    }
    lines
}

// Is line `j` of `source` a plain `pub` declaration, one another crate can name?
fn public(source: &Source, j: usize) -> bool {
    source.code[j].trim_start().starts_with("pub ")
}

// A changed name: whether another crate can name it (`pub`), whether it is a function's, reached only where it is called, and
// whether it is one no method call names - a reached function taking no `self`; a changed name is never marked so, which errs toward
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

// The name a changed line `i` of `source` changes, `said` that line with its comments alone blanked: its function's, the item's it lies
// in, or for an attribute the item below it, else the type holding the field below it or the one item of the macro's block below it;
// `Ok(None)` for a line no test can see past the compile; `Err` for a line no rule names.
fn changed_name(source: &Source, i: usize, said: &str) -> Result<Option<Name>, ()> {
    let code = &source.code[i];
    if said.trim().is_empty() {
        return Ok(None);
    }
    if let Some(func) = source.owner(i) {
        let kind = Kind {
            public: public(source, func.start),
            func: true,
            selfless: false,
        };
        return Ok(Some((func.name.clone(), kind, func.module.clone())));
    }
    let attribute = code.trim_start().starts_with("#[");
    // a string's own line, of which the blanking leaves no word (`"a",` of a table)
    let text = said != code && !code.contains(ident);
    if INERT.is_match(code).unwrap_or(false) && !attribute && !text {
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
            // an item ended on its own line holds no line below it, so a macro's call under a `mod x;` is not named `x`
            let ended = j < i && source.code[j].trim_end().ends_with(';');
            return if ended { Err(()) } else { Ok(Some(named)) };
        }
        if j < i && source.code[j].starts_with('}') {
            break;
        }
    }
    Err(())
}

// What a function's body names: every word, those its format strings capture among them; the words called (`x(`, `x::<`); each word named
// through a path or a method with what it was named through - the path's segment before it (`plan` of `plan::x`), or `.` for a method
// (`.x`); and each call as written - bare (`x(`), a method's (`.x(`) or through its path's segments (`a::b::x(`, a segment no word, as `>`
// of `T<u8>::x(`, as `<`). A function handed on by its path (`a::x`, in a table or as an argument) is a call too, since whoever is handed it
// calls it where no name of it stands; by its bare name (`map(x)`) it is one of `handed`, but for a name the body itself binds. And the files
// it compiles in as text, by their whole paths.
#[derive(Default)]
struct Said {
    words: BTreeSet<String>,
    calls: BTreeSet<String>,
    through: BTreeMap<String, BTreeSet<String>>,
    called: BTreeSet<Call>,
    handed: BTreeSet<String>,
    texts: Vec<String>,
}

// One call as written: its path's segments before the name (none for a bare call), or a method's.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Call {
    Bare(String),
    Method(String),
    Path(Vec<String>, String),
}

// Is `c` a character of a word?
fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// The segments of the path that `text` ends in, its last `::` included: each word before a `::`, outermost first; a segment that is no
// word (`T<u8>::x`) is `<`.
fn segments(mut text: &str) -> Vec<String> {
    let mut segs = Vec::new();
    while let Some(rest) = text.strip_suffix("::") {
        let Some(word) = word_before(rest) else {
            segs.push("<".to_owned());
            break;
        };
        text = &rest[..rest.len() - word.len()];
        segs.push(word.to_owned());
    }
    segs.reverse();
    segs
}

// The word `text` ends in, where it ends in one.
fn word_before(text: &str) -> Option<&str> {
    let word = &text[text.trim_end_matches(ident).len()..];
    (!word.is_empty()).then_some(word)
}

// Does the word between `before` and `after` name a variable there - a `let`'s, a loop's, a parameter's or a closure's? A name taken out
// of a pattern (`let (x, y)`) is not seen to, which errs toward running more; a function handed on in a body that binds its name too is lost.
fn binds(before: &str, after: &str) -> bool {
    let before = before.trim_end().trim_end_matches('&').trim_end();
    let typed = after.starts_with(':') && !after.starts_with("::");
    matches!(word_before(before), Some("let" | "mut" | "for"))
        || before.ends_with('|')
        || (typed || after.starts_with('|')) && (before.is_empty() || before.ends_with(['(', ',']))
}

// `word` put in `set`, copied only where it is new there: a body says most of its words many times.
fn put(set: &mut BTreeSet<String>, word: &str) {
    if !set.contains(word) {
        set.insert(word.to_owned());
    }
}

// The lines of `source` with their comments alone blanked, its strings as written.
fn written(source: &Source) -> Vec<String> {
    let text = uncommented(&source.lines.join("\n"));
    text.lines().map(str::to_owned).collect()
}

// The names a line's format strings capture: a `{NAME}`'s, and a width's or a precision's (`{:>WIDE$}`); a doubled brace opens none. The
// code's own braces are read too, as what they hold is a word of the line already.
fn captures(line: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = line;
    while let Some((_, past)) = rest.split_once('{') {
        if let Some(doubled) = past.strip_prefix('{') {
            rest = doubled;
            continue;
        }
        let body = past.split(['{', '}']).next().unwrap_or_default();
        let (name, spec) = body.split_once(':').unwrap_or((body, ""));
        names.extend(word_before(name).filter(|word| *word == name));
        let sized = spec.split_inclusive('$');
        names.extend(sized.filter_map(|part| word_before(part.strip_suffix('$')?)));
        rest = past;
    }
    names
}

impl Said {
    // This with what the strings of the lines `start` to `end` of the source at `file` say (`written`), which its blanked code lacks: the
    // names its format strings capture, and the files it compiles in.
    fn with(mut self, file: &Path, written: &[String], (start, end): (usize, usize)) -> Self {
        let lines = &written[start.min(written.len())..written.len().min(end + 1)];
        for line in lines {
            for name in captures(line) {
                put(&mut self.words, name);
            }
        }
        // a path may stand on the line below its macro's; most texts hold no such macro
        if lines.iter().any(|line| line.contains("include")) {
            self.texts = compiled_in(&file.display().to_string(), &lines.join("\n")).0;
        }
        self
    }

    fn of(lines: &[String]) -> Self {
        let mut said = Said::default();
        let mut bound: BTreeSet<&str> = BTreeSet::new();
        for line in lines {
            let mut at = 0;
            while let Some(start) = line[at..].find(ident).map(|n| at + n) {
                let end = line[start..]
                    .find(|c| !ident(c))
                    .map_or(line.len(), |n| start + n);
                let (before, word, after) =
                    (&line[..start], &line[start..end], line[end..].trim_start());
                said.word(before, word, after);
                if binds(before, after) {
                    bound.insert(word);
                }
                at = end;
            }
        }
        said.handed.retain(|word| !bound.contains(word.as_str()));
        said
    }

    // One word of a line, between the text `before` it and the text `after` it.
    fn word(&mut self, before: &str, word: &str, after: &str) {
        put(&mut self.words, word);
        let method = before.ends_with('.');
        let path = before.strip_suffix("::");
        let called = after.starts_with('(') || after.starts_with("::<");
        // a function's name: no type, variant or constant, no segment of a path and no macro
        let handed = !called
            && !method
            && !word.starts_with(|c: char| c.is_uppercase() || c.is_numeric())
            && !after.starts_with("::")
            && !after.starts_with('!');
        if called || handed && path.is_some() {
            put(&mut self.calls, word);
            let name = word.to_owned();
            self.called.insert(if method {
                Call::Method(name)
            } else if path.is_some() {
                Call::Path(segments(before), name)
            } else {
                Call::Bare(name)
            });
        } else if handed && !after.starts_with(':') {
            put(&mut self.handed, word);
        }
        if let Some(by) = method.then_some(".").or_else(|| word_before(path?)) {
            put(self.through.entry(word.to_owned()).or_default(), by);
        }
    }

    // Does this body meet the name `name` that a crate it builds on passes to it - a function called, an item named: through a path
    // naming that crate (`quals`), a method, or an import from it - for an item any word of a `use` naming that crate (`imported`), for
    // a function a call its own module's `use` resolves into that crate (`called`).
    fn meets(&self, (name, kind): (&String, &Kind), outside: Outside) -> bool {
        let Outside {
            quals,
            imported,
            called,
            named_by,
        } = outside;
        let met = if kind.func {
            self.calls.contains(name)
        } else {
            self.words.contains(name)
        };
        // a passed function by the words naming where it is, an item by any word its crate is named by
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
    }
}

// How a function meets another crate's names: the words that crate is named by, every word of a `use` naming it, the names its
// own calls resolve to there with the words of their paths, and each passed function's own words - its module path's segments and
// its crate's names.
#[derive(Clone, Copy)]
struct Outside<'a> {
    quals: &'a BTreeSet<String>,
    imported: &'a BTreeSet<String>,
    called: &'a BTreeMap<String, BTreeSet<String>>,
    named_by: &'a BTreeMap<String, BTreeSet<String>>,
}

// What the delta changed: each name with its kind; each named crate's own changed functions, in the crates' order; and the files, by their
// whole paths. The functions are kept by crate, as two crates can each hold a function of one module path and name, and a change of the
// one is none of the other's.
type Changed = (BTreeMap<String, Kind>, Vec<BTreeSet<Id>>, Vec<String>);

// What the delta changed in the named crates' sources, their test modules' too; `Err` the line no rule names, `<file>:<line>`.
fn changed_in(root: &Path, named: &[PathBuf], base: &str) -> Result<Changed, String> {
    let dirs: Vec<String> = named
        .iter()
        .map(|m| format!("{}src", super::rel_dir(m, root)))
        .collect();
    let mut changed: BTreeMap<String, Kind> = BTreeMap::new();
    let mut fns: Vec<BTreeSet<Id>> = vec![BTreeSet::new(); named.len()];
    // a file two of the crates compile is each one's, under its own module path
    let mut modules: BTreeMap<PathBuf, Vec<(usize, String)>> = BTreeMap::new();
    for (k, m) in named.iter().enumerate() {
        let src = m.parent().unwrap_or(Path::new(".")).join("src");
        for (file, name) in modules_in(&src) {
            modules.entry(file).or_default().push((k, name));
        }
    }
    let mut files = Vec::new();
    for (path, lines) in changed_lines(root, base, &dirs) {
        let file = root.join(&path);
        files.push(file.display().to_string());
        // a file that is no Rust source makes its own crate's run whole (`reaching.rs`)
        for (k, module) in modules.get(&file).into_iter().flatten() {
            let source = Source::read(&file, module);
            for (name, kind, module) in names_changed(&source, &lines, &path)? {
                if kind.func {
                    fns[*k].insert((module, name.clone()));
                }
                let was = changed.entry(name).or_default();
                was.public |= kind.public;
                was.func |= kind.func;
            }
        }
    }
    Ok((changed, fns, files))
}

// The names the changed `lines` of `source` change, the file at `path`; `Err` the line no rule names.
fn names_changed(
    source: &Source,
    lines: &BTreeSet<usize>,
    path: &str,
) -> Result<Vec<Name>, String> {
    let picked: Vec<usize> = if lines.contains(&usize::MAX) {
        (0..source.code.len()).collect()
    } else {
        let held = |i: &&usize| **i < source.code.len();
        lines.iter().filter(held).copied().collect()
    };
    let written = written(source);
    let mut names = Vec::new();
    for i in picked {
        let said = written.get(i).map_or("", String::as_str);
        let name = changed_name(source, i, said).map_err(|()| format!("{path}:{}", i + 1))?;
        names.extend(name.map(|(name, mut kind, module)| {
            kind.public &= !in_tests(&module);
            (name, kind, module)
        }));
    }
    Ok(names)
}

// One function, or one item outside every function (`item`), as the closure reads it: its identity, what its body says, the
// functions of its crate its calls reach (`scope.rs`), the names in the crates it builds on its calls reach through its module's `use`
// declarations, whether another crate can name it, and whether it takes `self` (a method call names it).
struct Fn {
    id: Id,
    said: Said,
    callees: BTreeSet<Id>,
    outside: BTreeMap<String, BTreeSet<String>>,
    public: bool,
    receiver: bool,
    item: bool,
}

impl Fn {
    // The function or item `id` whose text says `said`, its calls resolved in `scope`; `member` its block, where it is a function of one.
    fn of(id: Id, said: Said, member: &Member, scope: &Scope, upstream: &BTreeSet<String>) -> Self {
        let own = member.as_ref().map(|(names, _)| names.as_slice());
        let handed = said.handed.iter().filter(|word| scope.brings(word));
        let handed: Vec<Call> = handed.map(|word| Call::Bare(word.clone())).collect();
        let calls = || said.called.iter().chain(&handed);
        let callees = calls()
            .flat_map(|call| scope.callees(&id.0, own, call))
            .collect();
        let mut outside: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for call in calls() {
            for (name, words) in scope.called_outside(&id.0, call, upstream) {
                outside.entry(name).or_default().extend(words);
            }
        }
        Fn {
            id,
            said,
            callees,
            outside,
            public: false,
            receiver: member.as_ref().is_some_and(|(_, receiver)| *receiver),
            item: false,
        }
    }
}

// The items of `source` outside every function: each one's identity, whether another crate can name it, and what its text past its
// own name says, what its strings say (`written`) with it; never one named `_`, which nothing names.
fn items_in(source: &Source, written: &[String]) -> Vec<(Id, bool, Said)> {
    let mut items = Vec::new();
    let named = |l: &&String| opens(l, &NAMED_WORDS);
    let lines = source.code.iter().enumerate();
    for (i, line) in lines.filter(|(_, l)| named(l)) {
        let Some(caps) = NAMED.captures(line).ok().flatten() else {
            continue;
        };
        if &caps[1] == "_" || source.owner(i).is_some() {
            continue;
        }
        let end = fn_end(&source.code, i, caps[0].len());
        let mut text = source.code[i..=end].to_vec();
        text[0].drain(..caps[0].len());
        let id = (source.modules[i].clone(), caps[1].to_owned());
        items.push((
            id,
            public(source, i),
            Said::of(&text).with(&source.file, written, (i, end)),
        ));
    }
    items
}

// One crate as the closure reads it: its functions and items, the words of each of its `use` declarations, the words another
// crate names it through, its tests' identities and paths, and the crates of the run it builds on.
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
    // A crate's unit. Each function's calls are resolved against the crate's modules and `use` declarations (`scope.rs`), every file read first - into the crates it builds on by the
    // words they are named by, `upstream`.
    fn of(
        manifest: &Path,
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
                if within.is_none() && opens(line, &["use"]) && USE.is_match(line).unwrap_or(false)
                {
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
            let written = written(s);
            for (f, member) in s.fns.iter().zip(members) {
                let said = Said::of(&s.code[f.start..=f.end]);
                let said = said.with(&s.file, &written, (f.start, f.end));
                let id = (f.module.clone(), f.name.clone());
                if s.is_test(f.start) {
                    tests.push((id.clone(), joined(&f.module, &f.name)));
                }
                fns.push(Fn {
                    public: public(s, f.start),
                    ..Fn::of(id, said, member, &scope, upstream)
                });
            }
            fns.extend(
                items_in(s, &written)
                    .into_iter()
                    .map(|(id, public, said)| Fn {
                        public,
                        item: true,
                        ..Fn::of(id, said, &None, &scope, upstream)
                    }),
            );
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

    // The functions and items reached in this crate: from its own changed functions `seed` and items `items` and from those that compile in
    // one of the changed `files`, closed over its own
    // functions and items by the calls each resolves to (`scope.rs`) and by the reached items each names, and from the names `passed` to
    // it by the crates it builds on, met only through a path naming one of them (`quals`), a method or an import from one of them. Each
    // round asks only the functions that `index` finds for what the round before added.
    fn close(
        &self,
        index: &Index,
        (seed, items, files): (&BTreeSet<Id>, &BTreeMap<String, Kind>, &[String]),
        (passed, named_by, quals): Passed<'_>,
    ) -> BTreeSet<Id> {
        let imported: BTreeSet<String> = self
            .uses
            .iter()
            .filter(|u| !u.is_disjoint(quals))
            .flatten()
            .cloned()
            .collect();
        let meets = |i: usize, passed: (&String, &Kind)| {
            let called = &self.fns[i].outside;
            let outside = Outside {
                quals,
                imported: &imported,
                called,
                named_by,
            };
            self.fns[i].said.meets(passed, outside)
        };
        let mut met: BTreeSet<usize> = passed
            .iter()
            .flat_map(|p| {
                let may = of(&index.saying, p.0).chain(of(&index.importing, p.0));
                may.filter(move |i| meets(*i, p))
            })
            .collect();
        met.extend(files.iter().flat_map(|file| of(&index.compiling, file)));
        let mut own = seed.clone();
        let mut new: Vec<&Id> = seed.iter().collect();
        let mut named: Vec<&String> = items.keys().collect();
        loop {
            met.extend(new.iter().flat_map(|id| of(&index.callers, *id)));
            met.extend(named.iter().flat_map(|n| of(&index.saying, *n)));
            let met = std::mem::take(&mut met).into_iter().map(|i| &self.fns[i]);
            let grew: Vec<&Fn> = met.filter(|f| !own.contains(&f.id)).collect();
            if grew.is_empty() {
                return own;
            }
            named = grew.iter().filter(|f| f.item).map(|f| &f.id.1).collect();
            new = grew.iter().map(|f| &f.id).collect();
            own.extend(new.iter().map(|id| (*id).clone()));
        }
    }

    // What the crate passes to those built on it: its reached `pub` functions and items (`got` the reached) and the `changed` names
    // another crate can name, and the words each function is named by. A name passes as selfless only where every reached function bearing
    // it takes no `self`, named by the words of where each such function is.
    fn passes_on(
        &self,
        got: &BTreeSet<Id>,
        changed: &BTreeMap<String, Kind>,
    ) -> (BTreeMap<String, Kind>, BTreeMap<String, BTreeSet<String>>) {
        let mut on: BTreeMap<String, Kind> = BTreeMap::new();
        let mut by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let passes = |f: &&Fn| f.public && got.contains(&f.id) && !in_tests(&f.id.0);
        for f in self.fns.iter().filter(passes).filter(|f| !f.item) {
            let words = by.entry(f.id.1.clone()).or_default();
            let path = f.id.0.split("::").filter(|s| !s.is_empty());
            words.extend(path.map(str::to_owned));
            words.extend(self.names.iter().cloned());
            let was = on.entry(f.id.1.clone()).or_insert(Kind {
                public: true,
                func: true,
                selfless: true,
            });
            was.selfless &= !f.receiver;
        }
        let items_on = self.fns.iter().filter(passes).filter(|f| f.item);
        on.extend(items_on.map(|f| (f.id.1.clone(), Kind::default())));
        let changed = changed.iter().filter(|(_, kind)| kind.public);
        on.extend(changed.map(|(name, kind)| (name.clone(), *kind)));
        (on, by)
    }
}

// Where in a crate's functions and items (`Unit::fns`) to look for what reaches a thing: those calling a function of the crate, those
// holding a word, those whose calls a `use` gives another crate's name, and those compiling a file in.
#[derive(Default)]
struct Index<'a> {
    callers: HashMap<&'a Id, Vec<usize>>,
    saying: HashMap<&'a String, Vec<usize>>,
    importing: HashMap<&'a String, Vec<usize>>,
    compiling: HashMap<&'a String, Vec<usize>>,
}

// The places an index holds under `key`.
fn of<'i, K: std::hash::Hash + Eq>(
    index: &'i HashMap<&K, Vec<usize>>,
    key: &K,
) -> impl Iterator<Item = usize> + 'i {
    index.get(key).into_iter().flatten().copied()
}

impl<'a> Index<'a> {
    fn new(unit: &'a Unit) -> Self {
        let mut index = Index::default();
        for (i, f) in unit.fns.iter().enumerate() {
            for id in &f.callees {
                index.callers.entry(id).or_default().push(i);
            }
            for word in &f.said.words {
                index.saying.entry(word).or_default().push(i);
            }
            for name in f.outside.keys() {
                index.importing.entry(name).or_default().push(i);
            }
            for file in &f.said.texts {
                index.compiling.entry(file).or_default().push(i);
            }
        }
        index
    }
}

// The names several crates pass on, together: one that any of them passes as a method's may be met by a method call.
fn joint<'a>(passed: impl Iterator<Item = &'a BTreeMap<String, Kind>>) -> BTreeMap<String, Kind> {
    let mut all: BTreeMap<String, Kind> = BTreeMap::new();
    for (name, kind) in passed.flatten() {
        let selfless = all.get(name).is_none_or(|was| was.selfless) && kind.selfless;
        all.insert(name.clone(), Kind { selfless, ..*kind });
    }
    all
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

// How many crates are read at once, and no more than the machine has processors for.
// PROCESS: GUESS - a third of the machine's processors, as other builders' checks run beside this one
const AT_ONCE: usize = 8;

// `each` of the numbers below `count`, several at once, in order.
fn side_by_side<T: Send>(count: usize, each: impl std::ops::Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let next = AtomicUsize::new(0);
    let took = || {
        std::iter::repeat_with(|| next.fetch_add(1, Ordering::Relaxed))
            .take_while(|k| *k < count)
            .map(|k| (k, each(k)))
            .collect::<Vec<_>>()
    };
    let mut done: Vec<(usize, T)> = std::thread::scope(|s| {
        let running: Vec<_> = (0..threads.min(AT_ONCE).min(count))
            .map(|_| s.spawn(took))
            .collect();
        let ended = running.into_iter().map(|t| t.join());
        ended
            .flat_map(|t| t.expect("a crate's reading ends"))
            .collect()
    });
    done.sort_by_key(|(k, _)| *k);
    done.into_iter().map(|(_, t)| t).collect()
}

// The changed names, and each crate's every test with whether it is reached.
type Closed = (Vec<String>, Vec<(PathBuf, Vec<(String, bool)>)>);

// The names the delta since `base` changed in the crates `named` (manifests), their tests' too, and each one's every test with whether it
// reaches a changed name; `Err` the line no rule names, `<file>:<line>`, where every crate runs whole. Five narrowings, without which a
// small change reaches a large part of the tests above it through names that only look alike:
//
// - A function's name is reached where it is called or handed on, never where a local or a field bears it (`at`, `notes`).
// - Only a crate's reached `pub` functions and changed `pub` items pass to the crates built on it.
// - A passed name is met there only through a path naming its crate, a method or an import from it; met through any path, one crate's
//   `cli` would be every crate's own `super::cli(`.
// - A call inside a crate is the function its module, imports and blocks name (`scope.rs`).
// - A passed function is met by a path or an import naming where it is, a bare call only through its own module's `use`; met by any
//   word of any `use` naming the crate, it would be each module's own function of that name.
pub(in super::super) fn own(root: &Path, named: &[PathBuf], base: &str) -> Result<Closed, String> {
    let (changed, changed_fns, files) = changed_in(root, named, base)?;
    let items: BTreeMap<String, Kind> = changed
        .iter()
        .filter(|(_, k)| !k.func)
        .map(|(n, k)| (n.clone(), *k))
        .collect();
    let quals: Vec<BTreeSet<String>> = named.iter().map(|m| quals_of(m)).collect();
    let units = side_by_side(named.len(), |k| {
        let m = &named[k];
        let ups: Vec<usize> = super::depended(root, m, named)
            .into_iter()
            .filter_map(|d| named.iter().position(|a| a == d))
            .collect();
        let upstream = ups.iter().flat_map(|u| quals[*u].iter().cloned()).collect();
        Unit::of(m, ups, quals[k].clone(), &upstream)
    });
    let indexes: Vec<Index> = units.iter().map(Index::new).collect();
    let mut passed: Vec<BTreeMap<String, Kind>> = vec![BTreeMap::new(); units.len()];
    let mut passed_by: Vec<BTreeMap<String, BTreeSet<String>>> = vec![BTreeMap::new(); units.len()];
    let mut reach: Vec<BTreeSet<Id>> = vec![BTreeSet::new(); units.len()];
    // each crate closed after those it builds on, all of which its `ups` hold, so it comes after any with fewer; and closed again only
    // where one of them passes on more after it, as two crates can that name each other
    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by_key(|k| units[*k].ups.len());
    let mut owed = vec![true; units.len()];
    while let Some(k) = order.iter().copied().find(|k| owed[*k]) {
        owed[k] = false;
        let unit = &units[k];
        let upstream = joint(unit.ups.iter().map(|u| &passed[*u]));
        let named_by = named_by_of(&unit.ups, &passed_by);
        let quals: BTreeSet<String> = unit
            .ups
            .iter()
            .flat_map(|u| units[*u].quals.iter().cloned())
            .collect();
        let from = (&upstream, &named_by, &quals);
        let got = unit.close(&indexes[k], (&changed_fns[k], &items, &files), from);
        let (on, by) = unit.passes_on(&got, &changed);
        if got != reach[k] || on.keys().ne(passed[k].keys()) {
            (reach[k], passed[k], passed_by[k]) = (got, on, by);
            for (other, owed) in units.iter().zip(&mut owed) {
                *owed |= other.ups.contains(&k);
            }
        }
    }
    let each = named
        .iter()
        .cloned()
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
