// WHAT A CALL INSIDE A CRATE NAMES: the function a call reaches, read as the compiler resolves it, by modules, `use` declarations and
// `impl` blocks, never by its bare name alone. By bare names one reached `run` or `take` anywhere would make every bare `run(` of the
// crate a caller, and through such like-named helpers a one-line change would reach nearly every test.
//
// A bare call `x(` names the free function `x` its module sees: one defined in that module, or one a `use` there brings in - by its
// name, under an `as`, or by a glob (`use super::*`), followed through the modules it names and their own `use` declarations,
// re-exports among them. A path call (`super::x(`, `crate::a::x(`, `a::x(` of a child module or one imported) names the free `x`
// its module path sees. A function of an `impl` or `trait` block is called through a type or a receiver alone: a method call
// (`.x(`) names every `x` taking `self`, as the receiver's type is not read; a path through a type (`T::x(`) the `x` of the blocks
// naming `T` as their type or trait or sharing a block with it (a trait `T` implements, so its default `x` is reached), `Self::x(`
// those of the caller's own block's names the same way, and where no block of the crate names `T`
// (an alias, a generic, a segment no word as `<T as U>::x(`) every `x` of a block, but for the `new` of [`OTHERS_NEW`]'s types. A path the crate's modules do not hold (another
// crate's, `std::`) names none of its functions: another crate's names cross by `Said::reaches`. Label: the algorithmically easier
// route - modules, imports and blocks read by lines, no type read; what it can miss is a call through a macro's own path
// (`$crate::x`), or a block's function reached through a type alias a block also
// names - a `use` inside a function's body is read as its module's, which holds it, so a call it imports is still seen there.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{Call, Source};

// A function's identity in its crate: its module path and its name.
pub(super) type Id = (String, String);

// An `impl` block's opening, what follows the word captured.
static IMPL: LazyLock<Regex> = LazyLock::new(|| super::re(r"^\s*(?:unsafe\s+)?impl\b(.*)"));

// A `trait` block's opening, its name captured.
static TRAIT: LazyLock<Regex> =
    LazyLock::new(|| super::re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?trait\s+(\w+)"));

// A signature's `self` receiver: `self`, `&self`, `&'a mut self`, `mut self` first among its parameters.
static RECEIVER: LazyLock<Regex> =
    LazyLock::new(|| super::re(r"\(\s*(?:&\s*(?:'\w+\s+)?)?(?:mut\s+)?self\b"));

// The types of std and the regex crates whose `new` runs no code of the crate's but the text handed to it, which is read for itself.
// Where no block of the crate bears the name, `LazyLock::new(` is none of its functions; met as every block's, one changed `new` would
// reach every lazy static and every pattern's helper.
const OTHERS_NEW: [&str; 18] = [
    "Arc", "BTreeMap", "BTreeSet", "Box", "Cell", "Command", "HashMap", "HashSet", "LazyLock",
    "Mutex", "OnceLock", "PathBuf", "Rc", "RefCell", "Regex", "RwLock", "String", "Vec",
];

// An `impl` or `trait` block of a file: its first and last lines, and the names a path calls its functions through - its type's
// and its trait's.
pub(super) struct Block {
    start: usize,
    end: usize,
    pub(super) names: Vec<String>,
}

// A path's last word, as a type names it: `&'a mut a::Foo<T>` is `Foo`.
fn type_word(text: &str) -> Option<String> {
    let path = text
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':' || c == '\''))
        .find(|w| !w.is_empty() && !w.starts_with('\'') && *w != "dyn" && *w != "mut")?;
    path.rsplit("::")
        .next()
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
}

// `text` past its opening generics, where it opens with them (`<T: Fn(u8)> Foo<T>` is ` Foo<T>`).
fn past_generics(text: &str) -> &str {
    let text = text.trim_start();
    if !text.starts_with('<') {
        return text;
    }
    let mut depth = 0;
    for (i, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return &text[i + 1..];
                }
            }
            _ => {}
        }
    }
    ""
}

// The `impl` and `trait` blocks of `source`, each with the names its functions are called through.
pub(super) fn blocks(source: &Source) -> Vec<Block> {
    let code = &source.code;
    let mut found = Vec::new();
    let block = |l: &&String| super::opens(l, &["impl", "trait", "unsafe"]);
    for (i, line) in code.iter().enumerate().filter(|(_, l)| block(l)) {
        let names = if let Ok(Some(caps)) = IMPL.captures(line) {
            // the header to its `{`, over the lines it takes
            let header: String = code[i..]
                .iter()
                .take(8)
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" ");
            let header = &header[caps.get(1).map_or(0, |m| m.start())..];
            let header = past_generics(header);
            let header = header.split(['{']).next().unwrap_or_default();
            let header = header.split(" where ").next().unwrap_or_default();
            match header.rsplit_once(" for ") {
                Some((tr, ty)) => [type_word(ty), type_word(tr)]
                    .into_iter()
                    .flatten()
                    .collect(),
                None => type_word(header).into_iter().collect(),
            }
        } else if let Ok(Some(caps)) = TRAIT.captures(line) {
            vec![caps[1].to_owned()]
        } else {
            continue;
        };
        let end = super::fn_end(code, i, 0);
        found.push(Block {
            start: i,
            end,
            names,
        });
    }
    found
}

// The names a path calls `func` through, where it is a function of an `impl` or `trait` block - the innermost block or function
// around it a block - and whether it takes `self`.
pub(super) fn member(
    source: &Source,
    blocks: &[Block],
    func: &super::Func,
) -> Option<(Vec<String>, bool)> {
    let block = blocks
        .iter()
        .filter(|b| b.start < func.start && func.end <= b.end)
        .max_by_key(|b| b.start)?;
    let inside_fn = source
        .fns
        .iter()
        .any(|g| block.start < g.start && g.start < func.start && func.end <= g.end);
    if inside_fn {
        return None;
    }
    let signature: String = source.code[func.start..=func.end]
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" ");
    let signature = signature.split('{').next().unwrap_or_default();
    Some((
        block.names.clone(),
        RECEIVER.is_match(signature).unwrap_or(false),
    ))
}

// One name a `use` brings into its module: the path's segments, the last the name brought in or `*` for a glob, and the name it is
// seen by there (its own, an `as`'s, or `*`).
struct Import {
    path: Vec<String>,
    seen: String,
}

// One function of a block: its identity, its block's names and whether it takes `self`.
struct Member {
    id: Id,
    names: Vec<String>,
    receiver: bool,
}

// A crate's modules, its free functions by name and the modules defining each, its blocks' functions by name, every name a block
// is called through with each name it shares a block with (a type's traits, so `T::x(` reaches a trait's default `x`), and each
// module's imports.
#[derive(Default)]
pub(super) struct Scope {
    modules: BTreeSet<String>,
    defs: BTreeMap<String, BTreeSet<String>>,
    members: BTreeMap<String, Vec<Member>>,
    typed: BTreeMap<String, BTreeSet<String>>,
    imports: BTreeMap<String, Vec<Import>>,
    seen: BTreeSet<String>,
}

// The paths of one `use` declaration's text (the `use` to its `;`), each with the name it is seen by: `use a::{b, c as d, e::*}`
// is `a::b` as `b`, `a::c` as `d` and `a::e::*` as `*`; `a::{self}` is `a` as `a`; an `as _` brings no name.
fn use_paths(text: &str) -> Vec<(Vec<String>, String)> {
    let body = text.split_once("use ").map_or("", |(_, b)| b);
    let body = body.split(';').next().unwrap_or_default();
    let mut tokens: Vec<String> = Vec::new();
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_alphanumeric() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            tokens.push(chars[start..i].iter().collect());
            continue;
        }
        if matches!(c, '{' | '}' | ',' | '*') {
            tokens.push(c.to_string());
        }
        i += 1;
    }
    let mut out = Vec::new();
    tree(&tokens, 0, &[], &mut out);
    out.retain(|(_, seen)| seen != "_");
    out
}

// One use tree of `tokens` from `i` under `prefix` into `out`; the token after it.
fn tree(
    tokens: &[String],
    mut i: usize,
    prefix: &[String],
    out: &mut Vec<(Vec<String>, String)>,
) -> usize {
    let mut path = prefix.to_vec();
    while let Some(token) = tokens.get(i) {
        match token.as_str() {
            "{" => {
                i += 1;
                while tokens.get(i).is_some_and(|t| t != "}") {
                    i = tree(tokens, i, &path, out);
                    if tokens.get(i).is_some_and(|t| t == ",") {
                        i += 1;
                    }
                }
                return i + 1;
            }
            "*" => {
                path.push("*".to_owned());
                out.push((path, "*".to_owned()));
                return i + 1;
            }
            "," | "}" => return i,
            word => {
                // a path's segment where the next token is one too; `self` names the path it ends
                i += 1;
                let next = tokens.get(i).map(String::as_str);
                if next.is_some_and(|n| n != "as" && n != "," && n != "}") {
                    path.push(word.to_owned());
                    continue;
                }
                if word != "self" {
                    path.push(word.to_owned());
                }
                let mut seen = path.last().cloned().unwrap_or_default();
                if next == Some("as") {
                    seen = tokens.get(i + 1).cloned().unwrap_or_default();
                    i += 2;
                }
                out.push((path, seen));
                return i;
            }
        }
    }
    i
}

// `module`'s parent module, the crate's root its own.
fn parent(module: &str) -> String {
    module
        .rsplit_once("::")
        .map_or(String::new(), |(p, _)| p.to_owned())
}

// `name` under `module`, the root's names bare.
fn under(module: &str, name: &str) -> String {
    super::joined(module, name)
}

impl Scope {
    // A module the crate holds: `module` itself (every file's and inline module's, and the root).
    pub(super) fn module(&mut self, module: &str) {
        let mut at = module.to_owned();
        self.modules.insert(at.clone());
        while !at.is_empty() {
            at = parent(&at);
            self.modules.insert(at.clone());
        }
    }

    // A function `name` defined in `module`: a free one, or a block's (`member`, its block's names and whether it takes `self`).
    pub(super) fn def(&mut self, module: &str, name: &str, member: Option<(Vec<String>, bool)>) {
        self.module(module);
        let Some((names, receiver)) = member else {
            self.defs
                .entry(name.to_owned())
                .or_default()
                .insert(module.to_owned());
            return;
        };
        self.block(&names);
        self.members
            .entry(name.to_owned())
            .or_default()
            .push(Member {
                id: (module.to_owned(), name.to_owned()),
                names,
                receiver,
            });
    }

    // A block's names, each sharing the block with the others - an empty `impl Trait for T {}` too, as `T::x(` then reaches the
    // trait's default `x`.
    pub(super) fn block(&mut self, names: &[String]) {
        for name in names {
            self.typed
                .entry(name.clone())
                .or_default()
                .extend(names.iter().cloned());
        }
    }

    // A `use` declaration's text, in `module`.
    pub(super) fn import(&mut self, module: &str, text: &str) {
        let paths = use_paths(text);
        self.seen.extend(paths.iter().map(|(_, seen)| seen.clone()));
        let imports = self.imports.entry(module.to_owned()).or_default();
        imports.extend(paths.into_iter().map(|(path, seen)| Import { path, seen }));
    }

    // Can `word` be a free function's bare name anywhere in the crate - one defined in it, or a name a `use` of it brings in? Asked before
    // a word is resolved, as nearly every one is a variable's.
    pub(super) fn brings(&self, word: &str) -> bool {
        self.defs.contains_key(word) || self.seen.contains(word)
    }

    // The module `segs` names, read from `at` as the compiler reads a path: `crate`, `self` and `super` from the root, `at` and its
    // parents; a first word one of `at`'s child modules, or a module a `use` of `at` brings in under that name. None where a segment
    // leaves the crate's modules (another crate's path, a type's).
    fn base(
        &self,
        at: &str,
        segs: &[String],
        seen: &mut BTreeSet<(String, String)>,
    ) -> Option<String> {
        let (first, rest) = segs.split_first()?;
        let mut path = match first.as_str() {
            "crate" => String::new(),
            "self" => at.to_owned(),
            "super" => parent(at),
            word if self.modules.contains(&under(at, word)) => under(at, word),
            word => self.imported_module(at, word, seen)?,
        };
        for seg in rest {
            path = if seg == "super" {
                parent(&path)
            } else {
                under(&path, seg)
            };
            if !self.modules.contains(&path) {
                return None;
            }
        }
        Some(path)
    }

    // The module a `use` of `at` brings in under `word`, where one does.
    fn imported_module(
        &self,
        at: &str,
        word: &str,
        seen: &mut BTreeSet<(String, String)>,
    ) -> Option<String> {
        let key = (at.to_owned(), format!("mod {word}"));
        if !seen.insert(key.clone()) {
            return None;
        }
        // a module brought in by its name or an `as`, or one under a glob's module (`use super::*;` then `inner::x(`)
        let found = self.imports.get(at).and_then(|imports| {
            imports.iter().find_map(|import| {
                if import.seen == word {
                    return self.base(at, &import.path, seen);
                }
                let (_, from) = import.path.split_last()?;
                let glob = (import.seen == "*").then(|| self.base(at, from, seen))??;
                Some(under(&glob, word)).filter(|m| self.modules.contains(m))
            })
        });
        seen.remove(&key);
        found
    }

    // The functions `name` seen in `module`: its own, and each a `use` of it brings in, followed to where it is defined; `seen` the
    // lookups in flight, so a cycle of globs (`a` and `b` each `use` the other's `*`) ends.
    fn visible(
        &self,
        module: &str,
        name: &str,
        seen: &mut BTreeSet<(String, String)>,
    ) -> BTreeSet<Id> {
        let mut found = BTreeSet::new();
        let key = (module.to_owned(), name.to_owned());
        if !seen.insert(key.clone()) {
            return found;
        }
        if self.defs.get(name).is_some_and(|m| m.contains(module)) {
            found.insert((module.to_owned(), name.to_owned()));
        }
        for import in self.imports.get(module).into_iter().flatten() {
            let Some((last, from)) = import.path.split_last() else {
                continue;
            };
            let asked = if import.seen == "*" {
                name
            } else if import.seen == name {
                last.as_str()
            } else {
                continue;
            };
            if let Some(at) = self.base(module, from, seen) {
                found.extend(self.visible(&at, asked, seen));
            }
        }
        seen.remove(&key);
        found
    }

    // The names in another crate `name` seen in `module` is, each with the words of the paths it leaves the crate by: each `use`
    // bringing `name` in - by its name, an `as` or a glob, followed through the crate's own modules - from a path that leaves the
    // crate through one of `quals`, the words a crate it builds on is named by; the name that path ends in, or `name` itself for a
    // glob.
    fn outside(
        &self,
        module: &str,
        name: &str,
        quals: &BTreeSet<String>,
        seen: &mut BTreeSet<(String, String)>,
    ) -> BTreeMap<String, BTreeSet<String>> {
        let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let key = (module.to_owned(), name.to_owned());
        if !seen.insert(key.clone()) {
            return found;
        }
        for import in self.imports.get(module).into_iter().flatten() {
            let Some((last, from)) = import.path.split_last() else {
                continue;
            };
            let asked = if import.seen == "*" {
                name
            } else if import.seen == name {
                last.as_str()
            } else {
                continue;
            };
            match self.base(module, from, seen) {
                Some(at) => {
                    for (got, words) in self.outside(&at, asked, quals, seen) {
                        found.entry(got).or_default().extend(words);
                    }
                }
                None if import.path.iter().any(|s| quals.contains(s)) => {
                    let words = import.path.iter().filter(|s| *s != "*").cloned();
                    found.entry(asked.to_owned()).or_default().extend(words);
                }
                None => {}
            }
        }
        seen.remove(&key);
        found
    }

    // The names in another crate a call written in `module` names through a `use` there (`outside`), each with the words of its
    // path: a bare call's own, or the name of a path call whose first segment a `use` brings in from that crate (`use plan as p;`
    // then `p::x(`), its segments among the words.
    pub(super) fn called_outside(
        &self,
        module: &str,
        call: &Call,
        quals: &BTreeSet<String>,
    ) -> BTreeMap<String, BTreeSet<String>> {
        let mut seen = BTreeSet::new();
        match call {
            Call::Bare(name) => self.outside(module, name, quals, &mut seen),
            Call::Path(segs, name) => {
                let Some(first) = segs
                    .first()
                    .filter(|f| !matches!(f.as_str(), "crate" | "self" | "super"))
                else {
                    return BTreeMap::new();
                };
                let mut words: BTreeSet<String> = self
                    .outside(module, first, quals, &mut seen)
                    .into_values()
                    .flatten()
                    .collect();
                if words.is_empty() {
                    return BTreeMap::new();
                }
                words.extend(segs.iter().cloned());
                BTreeMap::from([(name.clone(), words)])
            }
            Call::Method(_) => BTreeMap::new(),
        }
    }

    // The functions of blocks named `name` that `fits` - by its block's names and whether it takes `self`.
    fn members(&self, name: &str, fits: impl Fn(&[String], bool) -> bool) -> BTreeSet<Id> {
        self.members
            .get(name)
            .into_iter()
            .flatten()
            .filter(|m| fits(&m.names, m.receiver))
            .map(|m| m.id.clone())
            .collect()
    }

    // The functions a call written in `module` reaches, `own` the names of the block its caller is a function of.
    pub(super) fn callees(
        &self,
        module: &str,
        own: Option<&[String]>,
        call: &Call,
    ) -> BTreeSet<Id> {
        let mut seen = BTreeSet::new();
        match call {
            Call::Bare(name) => self.visible(module, name, &mut seen),
            Call::Method(name) => self.members(name, |_, receiver| receiver),
            Call::Path(segs, name) => {
                let last = segs.last().map_or("", String::as_str);
                if name == "new" && OTHERS_NEW.contains(&last) && !self.typed.contains_key(last) {
                    return seen;
                }
                // the names a type path reaches through: its own and those sharing a block with it (its traits); none known, every block
                let through = |words: &mut dyn Iterator<Item = &str>| {
                    let mut all = BTreeSet::new();
                    for word in words {
                        all.extend(self.typed.get(word)?.iter().cloned());
                    }
                    Some(all)
                };
                let wanted = if last == "Self" {
                    own.and_then(|own| through(&mut own.iter().map(String::as_str)))
                } else if last == "<" || last.starts_with(char::is_uppercase) {
                    through(&mut std::iter::once(last))
                } else {
                    return self
                        .base(module, segs, &mut seen)
                        .map(|at| self.visible(&at, name, &mut seen))
                        .unwrap_or_default();
                };
                self.members(name, |names, _| {
                    wanted
                        .as_ref()
                        .is_none_or(|w| names.iter().any(|n| w.contains(n)))
                })
            }
        }
    }
}
