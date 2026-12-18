// THE TESTS THAT READ THE TREE KEYED APART (477 T122): a crate's declared reads (`reads`) moved its whole test run, every test of it,
// though only a few of its tests read them - `checks` declares `"."` for 75 of its 407 tests, and 1,155 of its test runs from
// 2026-11-27 to 2026-12-07 built nothing yet ran all of it, 9,072 s (`docs/records/measurements/2026-12-07/477-t120-binary-key/
// record.md`). A crate may name those tests beside its reads (`[package.metadata.l7r] readers = ["<test path>", "<module>::"]`): where
// its test binaries already passed WHOLE with every input of theirs but the declared reads as it is now - the `whole-binary` key,
// [`own_key`] - a moved read runs the named readers alone, through libtest's name filters, and their green stands for the crate.
// What the others read stood still since they passed, so their green stands as it was.
//
// What holds the names true: every line of the crate's sources that names the tree (`CARGO_MANIFEST_DIR`, `top()`, `toplevel()`) lies
// in a named test or module, or in a helper whose every caller is a named test ([`unnamed_readers`]), the run refused otherwise. A
// function ends at its closing brace, so a line between functions is its module's (477 T252); a helper's callers are looked for
// wherever it is seen - a private one's module and the modules under it, any other every file of the crate (477 T251). An inline
// module (`mod tests { }`) is in the path of what it holds, as libtest names it: `tree::tests::reads` (477 T256). Label: the
// algorithmically easier route - a source scan by lines, as `undeclared` scans for the readers, its strings, characters and
// comments blanked first; a call is its name followed by `(`, so a like-named function's call is counted too and refuses on the
// safe side.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{metadata_list, re, World, TREE_READER};
use crate::Reply;

// A function's opening line, its visibility and its name captured.
static FN_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(pub(?:\([^)]*\))?\s+)?fn\s+(\w+)"));

// An inline module's opening line (`mod tests {`), its name captured; a `mod x;` is a file of its own, read by [`module_of`].
static MOD_LINE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*\{"));

// A module declaration that names its file: the path and the module's name captured.
static PATH_MOD: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?m)^\s*#\[path\s*=\s*"([^"]+)"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;"#)
});

// The tests a crate names as its readers of the tree (`[package.metadata.l7r] readers`), each a libtest name filter: a test's path
// from its crate's root (`checks::spec_lint::tests::this_feature_s_own_spec_passes_checks_1_and_3`), or a module's ending in `::`.
pub(in super::super) fn declared_readers(manifest: &Path) -> Vec<String> {
    metadata_list(manifest, "readers")
}

// Each line of a crate naming readers that names the tree outside a named reader: `<file>:<line> <its function's path>`.
pub(in super::super) fn unnamed_readers(root: &Path, found: &[PathBuf]) -> Vec<String> {
    let mut unnamed = Vec::new();
    for manifest in found {
        let readers = declared_readers(manifest);
        if readers.is_empty() {
            continue;
        }
        let src = manifest.parent().unwrap_or(Path::new(".")).join("src");
        let (files, sources): (Vec<PathBuf>, Vec<Source>) = modules_in(&src)
            .into_iter()
            .map(|(file, module)| {
                let source = Source::read(&file, &module);
                (file, source)
            })
            .unzip();
        for (file, source) in files.iter().zip(&sources) {
            let shown = file
                .strip_prefix(root)
                .unwrap_or(file)
                .display()
                .to_string();
            for (line, path) in unnamed_in(source, &sources, &readers) {
                unnamed.push(format!("{shown}:{line} {path}"));
            }
        }
    }
    unnamed
}

// A source file's module path from its crate's root, as libtest names its tests: `src/a/b.rs` and `src/a/b/mod.rs` are `a::b`,
// `src/lib.rs` the root itself.
pub(super) fn module_of(file: &Path, src: &Path) -> String {
    let rel = file.strip_prefix(src).unwrap_or(file).with_extension("");
    let parts: Vec<String> = rel
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let keep = match parts.last().map(String::as_str) {
        Some("lib" | "main" | "mod") => parts.len() - 1,
        _ => parts.len(),
    };
    parts[..keep].join("::")
}

// Every source file under a crate's `src/`, in order, with its module path: a file a `#[path]` declaration loads is the module that
// declaration names (`warm.rs`'s `#[path = "warm_tests.rs"] mod tests;` is `warm::tests`, as libtest names it), never its own file
// name's - 12 of `measure_time`'s and `diffrun`'s test files are such (489 T80).
pub(super) fn modules_in(src: &Path) -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    super::super::rust_sources(src, &mut files);
    files.sort();
    let mut loaded: BTreeMap<PathBuf, String> = BTreeMap::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        for caps in PATH_MOD.captures_iter(&text).map_while(Result::ok) {
            let at = file.with_file_name(&caps[1]);
            loaded.insert(at, joined(&module_of(file, src), &caps[2]));
        }
    }
    files
        .into_iter()
        .map(|file| {
            let module = loaded
                .remove(&file)
                .unwrap_or_else(|| module_of(&file, src));
            (file, module)
        })
        .collect()
}

// Is `path` (a test's, a helper's or a module's own `<module>::`) under a reader's name?
pub(in super::super) fn named(readers: &[String], path: &str) -> bool {
    readers.iter().any(|r| path.starts_with(r.as_str()))
}

// `name` under module path `module`, as libtest names it: the name alone under the crate's root.
pub(super) fn joined(module: &str, name: &str) -> String {
    if module.is_empty() {
        name.to_owned()
    } else {
        format!("{module}::{name}")
    }
}

// One function of a file: its name, the module it is in (its file's and every inline module around it, 477 T256), its first and
// last lines (from 0), and whether it is private to that module.
pub(super) struct Func {
    pub(super) name: String,
    pub(super) module: String,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) private: bool,
}

// One source file as the scan reads it: its module path, each line's (the file's and every inline module around the line), its lines
// as written and with strings, characters and comments blanked, and its functions in the order of their first lines.
pub(super) struct Source {
    pub(super) module: String,
    pub(super) modules: Vec<String>,
    pub(super) lines: Vec<String>,
    pub(super) code: Vec<String>,
    pub(super) fns: Vec<Func>,
}

impl Source {
    pub(super) fn read(file: &Path, module: &str) -> Self {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let code: Vec<String> = blanked(&text).lines().map(str::to_owned).collect();
        // each inline module: its name and its first and last lines, outer before inner
        let mods: Vec<(String, usize, usize)> = code
            .iter()
            .enumerate()
            .filter_map(|(i, l)| {
                let caps = MOD_LINE.captures(l).ok()??;
                let name = caps.get(1)?;
                Some((name.as_str().to_owned(), i, fn_end(&code, i, name.end())))
            })
            .collect();
        let modules: Vec<String> = (0..code.len())
            .map(|i| {
                mods.iter()
                    .filter(|(_, start, end)| *start <= i && i <= *end)
                    .fold(module.to_owned(), |path, (name, _, _)| joined(&path, name))
            })
            .collect();
        let fns = code
            .iter()
            .enumerate()
            .filter_map(|(i, l)| {
                let caps = FN_LINE.captures(l).ok()??;
                Some(Func {
                    name: caps[2].to_owned(),
                    module: modules[i].clone(),
                    start: i,
                    end: fn_end(&code, i, caps[0].len()),
                    private: caps.get(1).is_none(),
                })
            })
            .collect();
        Source {
            module: module.to_owned(),
            modules,
            lines: text.lines().map(str::to_owned).collect(),
            code,
            fns,
        }
    }

    // The innermost function whose lines hold line `i`, none for a line between functions.
    pub(super) fn owner(&self, i: usize) -> Option<&Func> {
        self.fns.iter().rev().find(|f| f.start <= i && i <= f.end)
    }

    // Is the function opening at line `at` a test: `#[test]` among the attributes and comments just above it, an attribute of several
    // lines too (489 T80: 7 tests under a long `#[expect(` were none, so no change ever reached them)?
    pub(super) fn is_test(&self, at: usize) -> bool {
        self.code[..at]
            .iter()
            .rev()
            .take_while(|l| !l.trim_end().ends_with(['{', '}', ';']))
            .any(|l| l.trim() == "#[test]")
    }

    // Does this file see a function of module `of`: any where it is public, else where this file is that module or one under it?
    fn sees(&self, of: &str, private: bool) -> bool {
        !private
            || of.is_empty()
            || self.module == of
            || self.module.starts_with(&format!("{of}::"))
    }
}

// `text` with every string, character and comment blanked to spaces, its line breaks kept where they were.
pub(in super::super) fn blanked(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let at = |j: usize| chars.get(j).copied();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let ident_before = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        // where the blanked span ends, exclusive; `i` for none
        let end = match (c, at(i + 1)) {
            ('/', Some('/')) => chars[i..]
                .iter()
                .position(|c| *c == '\n')
                .map_or(chars.len(), |n| i + n),
            ('/', Some('*')) => {
                let (mut j, mut depth) = (i + 2, 1);
                while j < chars.len() && depth > 0 {
                    match (chars[j], at(j + 1)) {
                        ('/', Some('*')) => (depth, j) = (depth + 1, j + 1),
                        ('*', Some('/')) => (depth, j) = (depth - 1, j + 1),
                        _ => {}
                    }
                    j += 1;
                }
                j
            }
            ('"', _) => {
                let mut j = i + 1;
                while j < chars.len() && chars[j] != '"' {
                    j += if chars[j] == '\\' { 2 } else { 1 };
                }
                j + 1
            }
            ('r', _) if !ident_before || chars[i - 1] == 'b' => {
                let hashes = chars[i + 1..].iter().take_while(|c| **c == '#').count();
                let body = i + 2 + hashes;
                if at(i + 1 + hashes) == Some('"') {
                    (body..chars.len())
                        .find(|j| chars[*j] == '"' && (1..=hashes).all(|h| at(j + h) == Some('#')))
                        .map_or(chars.len(), |j| j + 1 + hashes)
                } else {
                    i
                }
            }
            // an escape's closing quote is past its first escaped character, which is itself `'` in `'\''` (477 T260)
            ('\'', Some('\\')) => (i + 3..chars.len())
                .find(|j| chars[*j] == '\'')
                .map_or(chars.len(), |j| j + 1),
            ('\'', _) if at(i + 2) == Some('\'') => i + 3,
            _ => i,
        };
        if end == i {
            out.push(c);
            i += 1;
        } else {
            let end = end.min(chars.len());
            out.extend(
                chars[i..end]
                    .iter()
                    .map(|c| if *c == '\n' { '\n' } else { ' ' }),
            );
            i = end;
        }
    }
    out
}

// The last line of the function opening at line `start`, its signature read from byte `from` of that line on: where its body's
// braces close, or where a `;` ends a function with no body.
pub(super) fn fn_end(code: &[String], start: usize, from: usize) -> usize {
    let (mut nest, mut braces) = (0i64, 0i64);
    for (i, line) in code.iter().enumerate().skip(start) {
        let text = if i == start { &line[from..] } else { line };
        for c in text.chars() {
            match c {
                '(' | '[' => nest += 1,
                ')' | ']' => nest -= 1,
                ';' if braces == 0 && nest == 0 => return i,
                '{' => braces += 1,
                '}' => {
                    braces -= 1;
                    if braces == 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
    }
    code.len() - 1
}

// The lines of one file that name the tree outside a named reader, each with its function's path (its module's, `<module>::`, for a
// line in no function).
fn unnamed_in(source: &Source, sources: &[Source], readers: &[String]) -> Vec<(usize, String)> {
    let mut unnamed = Vec::new();
    for (i, line) in source.lines.iter().enumerate() {
        if !TREE_READER.is_match(line).unwrap_or(false) {
            continue;
        }
        let Some(func) = source.owner(i) else {
            // a line in no function: its module named whole, the crate's root only by the empty name
            let module = &source.modules[i];
            let own = if module.is_empty() {
                String::new()
            } else {
                format!("{module}::")
            };
            if !named(readers, &own) {
                unnamed.push((
                    i + 1,
                    if own.is_empty() {
                        "(the crate's root)".to_owned()
                    } else {
                        own
                    },
                ));
            }
            continue;
        };
        let path = joined(&func.module, &func.name);
        if named(readers, &path) {
            continue;
        }
        if source.is_test(func.start) || !covered(source, func, sources, readers) {
            unnamed.push((i + 1, path));
        }
    }
    unnamed
}

// Is helper `func` of `source` covered by its callers: one at least, and every one a named test, in every file that sees it - a call
// outside any function no test's? Its own file is always looked in, though an inline module of it hides a private one from the rest.
fn covered(source: &Source, func: &Func, sources: &[Source], readers: &[String]) -> bool {
    let call = re(&format!(r"(?<!fn )\b{}\s*\(", func.name));
    let mut callers = 0;
    for other in sources
        .iter()
        .filter(|o| std::ptr::eq(*o, source) || o.sees(&func.module, func.private))
    {
        let own = std::ptr::eq(other, source);
        for (j, line) in other.code.iter().enumerate() {
            if own && (func.start..=func.end).contains(&j) || !call.is_match(line).unwrap_or(true) {
                continue;
            }
            callers += 1;
            let Some(caller) = other.owner(j) else {
                return false;
            };
            if !other.is_test(caller.start)
                || !named(readers, &joined(&caller.module, &caller.name))
            {
                return false;
            }
        }
    }
    callers > 0
}

// The refusal where a crate names its readers but a line naming the tree lies outside them ([`unnamed_readers`]); none where all do.
pub(in super::super) fn readers_refused(root: &Path, found: &[PathBuf]) -> Option<Reply> {
    let unnamed = unnamed_readers(root, found);
    let names: String = unnamed.iter().map(|u| format!("  {u}\n")).collect();
    (!unnamed.is_empty()).then(|| Reply {
        stdout: String::new(),
        stderr: format!("rust-checks: these tests name the tree outside their crate (CARGO_MANIFEST_DIR, top(), toplevel()), but their crate's Cargo.toml names other readers (`readers`), so a run of the readers alone would skip them:\n{names}add each test that reaches it - its path, or its module's ending in `::` - to `readers = [...]` beside `reads`\n"),
        code: 1,
    })
}

// The line a crate's run of its readers alone is said by, before its result; nothing for a whole run, or a builder's filtered one,
// whose words are its own.
pub(in super::super) fn readers_said(
    world: &World,
    cmd: &str,
    shown: &str,
    readers: &[String],
) -> String {
    if readers.is_empty() || !world.only.is_empty() {
        return String::new();
    }
    format!("rust-checks: {cmd} on {shown}: its binary passed whole and only what its tests declare they read moved - its readers alone run: {}\n", readers.join(" "))
}

// The key a crate's binaries passed WHOLE under (`whole-binary`), asked only of a crate naming readers: [`super::run_key`]'s but for
// what the tests declare they read - the binaries, the compiler and every other input but the Rust sources.
pub(super) fn own_key(root: &Path, manifest: &Path, kept: &super::Kept, exes: &[&Path]) -> String {
    super::keyed(root, manifest, kept, ("whole-binary", exes), false)
}

// A crate's `whole-binary` keys: where they live, the last eight its binaries passed whole under, and this run's (none for a crate
// naming no readers, or where no binary was built).
#[derive(Default)]
pub(super) struct Whole {
    at: Option<PathBuf>,
    kept: Vec<String>,
    key: Option<String>,
}

impl Whole {
    // This run's `whole-binary` key `key` asked of `manifest`'s kept ones: the readers to run alone where it passed whole before,
    // none where not.
    pub(super) fn ask(git_dir: &str, manifest: &Path, key: Option<String>) -> (Self, Vec<String>) {
        let at = key
            .as_ref()
            .and_then(|_| super::kept_path(git_dir, "whole-binary", manifest));
        let kept = super::kept_lines(at.as_deref());
        let passed = key
            .as_deref()
            .is_some_and(|k| super::line_of(&kept, k).is_some());
        let readers = if passed {
            declared_readers(manifest)
        } else {
            Vec::new()
        };
        (Whole { at, kept, key }, readers)
    }

    // A green run, whole or its readers': the binaries' key without the reads kept, as what the other tests read still stands.
    pub(super) fn keep(self) {
        super::keep_line(self.at.as_deref(), self.kept, self.key, Some(super::now()));
    }
}
