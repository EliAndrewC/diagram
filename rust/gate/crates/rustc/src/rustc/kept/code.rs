// A Rust file's code: its text with its plain comments taken out, what a crate's lint, tests and coverage key a `.rs` file by, so a
// comment-only edit moves none of them. A doc comment (`///`, `//!`, `/** */`, `/*! */`) stays: clippy lints it and rustdoc runs its
// code. A line a removed comment leaves empty goes; every other line, blank ones too, stays as it was, so an edit of a line's code or
// of the blank lines a lint reads still moves the key. Clippy's `too_many_lines` counts no comment line, so it misses nothing; where a
// lint that does read plain comments is configured, the lint's key keeps the whole text (`kept::comment_lints`).
//
// THE VIEWS ARE KEYED BY THIS CODE: a kept view (`View`, built here and nowhere else - its fields are private to this file) is a
// function of a file's path and text computed by this file and by the files `SOURCES` names, compiled in, and of the Unicode tables
// std's `char` methods read (`char::UNICODE_VERSION`). The cache's stamp is their hash (`stamp`), so an edit of any of them throws the
// kept views away and no other rebuild of the checks does; stamped by the whole binary, every rebuild would read and hash every Rust
// file again. The test `the_views_reach_nothing_outside_their_hashed_sources` holds every file `SOURCES` names to reaching only std and
// the other files it names: no `super`, `crate` or other crate's path, no module file, no cfg but the test module's, no compiled-in
// file outside the set.

use karo_base::sha256;

// The files the views are computed from, compiled in, by their paths from the tree's root.
const SOURCES: [(&str, &str); 2] = [
    (
        "rust/gate/crates/rustc/src/rustc/kept/code.rs",
        include_str!("code.rs"),
    ),
    (
        "rust/guard/shared/base/src/sha256.rs",
        include_str!("../../../../../../guard/shared/base/src/sha256.rs"),
    ),
];

// The lints that read plain comments, by name: clippy's `SAFETY:` comment lints (of its restriction group, so off unless asked for).
const COMMENT_LINTS: [&str; 2] = ["undocumented_unsafe_blocks", "unnecessary_safety_comment"];

// The views cache's first line: the hash of the code that computes a view (`SOURCES`) and of the Unicode version its `char` methods
// read. A cache whose first line is another is thrown away whole.
pub(super) fn stamp() -> String {
    // the program's own text, hashed once a run
    static STAMP: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| stamp_of(&SOURCES, char::UNICODE_VERSION));
    STAMP.clone()
}

fn stamp_of(sources: &[(&str, &str)], unicode: (u8, u8, u8)) -> String {
    let mut all = format!("unicode {unicode:?}\n").into_bytes();
    for (path, text) in sources {
        all.extend(format!("{path} {}\n", text.len()).into_bytes());
        all.extend(text.as_bytes());
    }
    format!("karo-rust views {}", sha256::hex(&all))
}

// One Rust file's views: its code id, its interface id, the files it compiles in, the module files it loads (`modules`) and
// whether it names a lint that reads comments. Built
// only by `View::of` and read back only by `View::parse`, both here, so what a kept line holds is computed by the hashed code alone.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct View {
    code: String,
    interface: String,
    includes: Vec<String>,
    modules: Vec<String>,
    lints: bool,
}

impl View {
    // The views of the file at `path` (from the root) whose text is `text`.
    pub(super) fn of(path: &str, text: &str) -> Self {
        View {
            code: format!("code:{}", sha256::hex(code_text(text).as_bytes())),
            interface: format!("interface:{}", sha256::hex(interface_text(text).as_bytes())),
            includes: included(path, text),
            modules: modules(path, text),
            lints: COMMENT_LINTS.iter().any(|l| text.contains(l)),
        }
    }

    pub(super) fn code(&self) -> &str {
        &self.code
    }

    pub(super) fn interface(&self) -> &str {
        &self.interface
    }

    pub(super) fn includes(&self) -> &[String] {
        &self.includes
    }

    pub(super) fn modules(&self) -> &[String] {
        &self.modules
    }

    // Does the file name one of [`COMMENT_LINTS`], in whatever words? Only such a file can configure one.
    pub(super) const fn names_a_comment_lint(&self) -> bool {
        self.lints
    }

    // The kept line, `<at>\t<code id>\t<interface id>\t<modules, space-separated>[\t<included>...]`, `at` the file's `<path> <blob
    // id>`.
    pub(super) fn line(&self, at: &str) -> String {
        format!(
            "{at}\t{}\t{}\t{}\t{}\t{}\n",
            self.code,
            self.interface,
            if self.lints { "names" } else { "" },
            self.modules.join(" "),
            self.includes.join("\t")
        )
    }

    // A kept line read back: its `<path> <blob id>` and its views.
    pub(super) fn parse(line: &str) -> Option<(String, Self)> {
        let mut parts = line.split('\t');
        let at = parts.next()?.to_owned();
        let code = parts.next()?.to_owned();
        let interface = parts.next()?.to_owned();
        let lints = !parts.next()?.is_empty();
        let modules = parts
            .next()?
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let includes = parts.filter(|s| !s.is_empty()).map(str::to_owned).collect();
        Some((
            at,
            View {
                code,
                interface,
                includes,
                modules,
                lints,
            },
        ))
    }
}

// The paths a Rust file at `path` (from the root) compiles in - each string a compiling-in macro opens with, on one line - resolved
// from its directory. A path is on one line because a kept view is one line a file: a string that only names the macro could run on
// to a quote lines away, and that "path" would be cut at its first line end when the cache is read back, so the run that computes a
// view and the next, which reads it, would give the same file different keys. Only code is read: a macro named inside a string, char
// literal or comment compiles nothing in, so each is stepped over as `code_text` reads it. Read by hand, not by a pattern, so the
// views reach no regex crate, whose code the stamp could not hash.
fn included(path: &str, text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let dir: Vec<&str> = path.split('/').collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let next = chars.get(i + 1).copied();
        if let Some((name, end)) = include_at(&chars, i) {
            found.push(joined(&dir[..dir.len() - 1], &name));
            i = end;
        } else if chars[i] == '/' && next == Some('/') {
            i = chars[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(chars.len(), |p| i + p);
        } else if chars[i] == '/' && next == Some('*') {
            i = block(
                &chars,
                i,
                &mut String::new(),
                &mut String::new(),
                &mut false,
            );
        } else if chars[i] == '"' || raw_start(&chars, i) {
            i = literal_end(&chars, i);
        } else if chars[i] == '\'' {
            i = char_end(&chars, i);
        } else {
            i += 1;
        }
    }
    found
}

// `rel` resolved from the directory whose parts are `dir`: `..` steps up, `.` stays.
fn joined(dir: &[&str], rel: &str) -> String {
    let mut at: Vec<&str> = dir.to_vec();
    for part in rel.split('/') {
        match part {
            ".." => drop(at.pop()),
            "." => {}
            p => at.push(p),
        }
    }
    at.join("/")
}

// THE MODULE FILES A FILE LOADS: each file-level `mod name;` declaration's file, tagged `t:` where a `#[cfg(test)]` stands on it, `m:`
// where none does, and `T:` or `M:` where a `#[path = ...]` names the file. A plain declaration names both of its candidates
// (`name.rs`, `name/mod.rs`) beside a crate root or `mod.rs` (a `lib.rs`, a `main.rs`, a file of `src/bin/`), or under the file's own
// name beside any other file; a `#[path]` is read from the file's directory. Inside an inline module both are read from that module's
// directory (`Inline`), and a `#[cfg(test)]` on it stands on what it declares. A declaration a `cfg_attr` stands on, or one inside a
// module it stands on, names nothing, so its file is never taken for a test file (`Kept`'s test-only files are reached only by these tags).
// They are read because a crate built on this one never compiles its `cfg(test)` modules, so their files are left out of its keys
// (`kept::test_only`).
fn modules(path: &str, text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let parts: Vec<&str> = path.split('/').collect();
    let (dir, file) = (&parts[..parts.len() - 1], parts[parts.len() - 1]);
    let rooted = matches!(file, "lib.rs" | "main.rs" | "mod.rs") || dir.ends_with(&["src", "bin"]);
    let base = if rooted {
        dir.join("/")
    } else {
        path.strip_suffix(".rs").unwrap_or(path).to_owned()
    };
    let skip = |mut i: usize| {
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        i
    };
    let mut found = Vec::new();
    let mut attrs: Vec<String> = Vec::new();
    // each block open around what is read, none for one that is no module's; the file itself first
    let mut within = vec![Some(Inline {
        dir: dir.join("/"),
        base,
        test: false,
    })];
    let mut i = 0;
    while i < chars.len() {
        let (c, next) = (chars[i], chars.get(i + 1).copied());
        if c == '/' && next == Some('/') {
            i = chars[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(chars.len(), |p| i + p);
        } else if c == '/' && next == Some('*') {
            let mut scratch = (String::new(), String::new(), false);
            i = block(&chars, i, &mut scratch.0, &mut scratch.1, &mut scratch.2);
        } else if c == '"' || raw_start(&chars, i) {
            i = literal_end(&chars, i);
        } else if c == '\'' {
            i = char_end(&chars, i);
        } else if c == '#' {
            let inner = next == Some('!');
            let open = skip(i + 1 + usize::from(inner));
            if chars.get(open) != Some(&'[') {
                i += 1;
                continue;
            }
            let end = balanced(&chars, open).unwrap_or(chars.len());
            if matches!(within.last(), Some(Some(_))) && !inner {
                attrs.push(
                    chars[open + 1..end.saturating_sub(1).max(open + 1)]
                        .iter()
                        .collect(),
                );
            }
            i = end;
        } else if let Some(Some(here)) = within.last().filter(|_| word_at(&chars, i, "mod")) {
            let at = skip(i + 3);
            let len = chars[at.min(chars.len())..]
                .iter()
                .take_while(|&&c| ident(c))
                .count();
            i = at + len;
            let name: String = chars[at.min(chars.len())..i.min(chars.len())]
                .iter()
                .collect();
            let opens = chars.get(skip(i)).filter(|_| len > 0);
            if opens == Some(&';') {
                found.extend(declared(&attrs, here, &name));
            } else if opens == Some(&'{') {
                within.push(here.inner(&attrs, &name));
                attrs.clear();
                i = skip(i) + 1;
            }
        } else {
            match c {
                '{' => within.push(None),
                '}' if within.len() > 1 => drop(within.pop()),
                _ => {}
            }
            if matches!(c, '{' | '}' | ';') {
                attrs.clear();
            }
            i += 1;
        }
    }
    found
}

// Where a file, or an inline module of it, looks for its modules: a `#[path]`'s from `dir`, any other's under `base`; and whether a
// `#[cfg(test)]` stands on it.
struct Inline {
    dir: String,
    base: String,
    test: bool,
}

impl Inline {
    // The inline module `name` opened here under `attrs`: its directory is its name's under this one's, or its `#[path]`'s; none where a
    // `cfg_attr` stands on it.
    fn inner(&self, attrs: &[String], name: &str) -> Option<Self> {
        let (test, path) = told(attrs)?;
        let dir: Vec<&str> = self.dir.split('/').collect();
        let base = path.map_or_else(|| format!("{}/{name}", self.base), |rel| joined(&dir, &rel));
        Some(Self {
            dir: base.clone(),
            base,
            test: self.test || test,
        })
    }
}

// What the attributes `attrs` (each the text inside its `#[...]`) say of the module they stand on: whether it is a test's, and the path
// it is given; none where a `cfg_attr` is among them.
fn told(attrs: &[String]) -> Option<(bool, Option<String>)> {
    let squeezed: Vec<String> = attrs
        .iter()
        .map(|a| a.chars().filter(|c| !c.is_whitespace()).collect())
        .collect();
    if squeezed.iter().any(|a| a.starts_with("cfg_attr(")) {
        return None;
    }
    let test = squeezed.iter().any(|a| a == "cfg(test)");
    let path = squeezed
        .iter()
        .find_map(|a| a.strip_prefix("path=\"").and_then(|r| r.strip_suffix('"')));
    Some((test, path.map(str::to_owned)))
}

// The tagged files one `mod name;` declaration under `attrs` loads, met at `here` (`modules`).
fn declared(attrs: &[String], here: &Inline, name: &str) -> Vec<String> {
    let Some((test, path)) = told(attrs) else {
        return Vec::new();
    };
    let test = test || here.test;
    if let Some(rel) = path {
        let dir: Vec<&str> = here.dir.split('/').collect();
        return vec![format!(
            "{}:{}",
            if test { 'T' } else { 'M' },
            joined(&dir, &rel)
        )];
    }
    let base = &here.base;
    let tag = if test { 't' } else { 'm' };
    vec![
        format!("{tag}:{base}/{name}.rs"),
        format!("{tag}:{base}/{name}/mod.rs"),
    ]
}

// A compiling-in macro's path at `at` - the word `include`, `include_str` or `include_bytes`, then `!`, `(` and a string of one or more
// characters on one line, spaces allowed between - and one past its closing quote.
fn include_at(chars: &[char], at: usize) -> Option<(String, usize)> {
    let starts = |i: usize, w: &str| {
        chars[i.min(chars.len())..]
            .iter()
            .copied()
            .take(w.len())
            .eq(w.chars())
    };
    if at.checked_sub(1).is_some_and(|b| ident(chars[b])) || !starts(at, "include") {
        return None;
    }
    let mut i = at + "include".len();
    if starts(i, "_str") {
        i += "_str".len();
    } else if starts(i, "_bytes") {
        i += "_bytes".len();
    }
    let skip = |mut i: usize| {
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        i
    };
    if chars.get(i) != Some(&'!') {
        return None;
    }
    i = skip(i + 1);
    if chars.get(i) != Some(&'(') {
        return None;
    }
    i = skip(i + 1);
    if chars.get(i) != Some(&'"') {
        return None;
    }
    let body = i + 1;
    let len = chars[body..]
        .iter()
        .position(|&c| c == '"' || c == '\n')
        .filter(|&n| n > 0 && chars[body + n] == '"')?;
    Some((chars[body..body + len].iter().collect(), body + len + 1))
}

// The text with its plain comments removed, string, raw string, byte and char literals read as such (a `//` inside one is no comment).
fn code_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut line = String::new();
    let mut cut = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '\n' {
            end_line(&mut out, &mut line, &mut cut, true);
            i += 1;
        } else if c == '/' && next == Some('/') {
            let doc = matches!(chars.get(i + 2), Some('!'))
                || (chars.get(i + 2) == Some(&'/') && chars.get(i + 3) != Some(&'/'));
            let end = chars[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(chars.len(), |p| i + p);
            if doc {
                line.extend(&chars[i..end]);
            } else {
                cut = true;
            }
            i = end;
        } else if c == '/' && next == Some('*') {
            i = block(&chars, i, &mut out, &mut line, &mut cut);
        } else if c == '"' || raw_start(&chars, i) {
            let end = literal_end(&chars, i);
            line.extend(&chars[i..end]);
            i = end;
        } else if c == '\'' {
            let end = char_end(&chars, i);
            line.extend(&chars[i..end]);
            i = end;
        } else {
            line.push(c);
            i += 1;
        }
    }
    end_line(&mut out, &mut line, &mut cut, false);
    out
}

// What a file gives the compiler, by its hash (`kept/same_code.rs`): its code, its doc comments and its literals as written, its plain
// comments out, and every run of white space or comment between two tokens read as one space, so that a blank line or an indent
// changes nothing and `a/**/b` is not `ab`. A file whose code asks where it stands in the source is taken by its whole text.
pub(super) fn compiled(text: &str) -> String {
    let code = tokens(text);
    let placed = ["line!", "column!", "Location::caller"];
    let asks = placed.iter().any(|w| code.contains(w));
    sha256::hex(if asks { text } else { &code }.as_bytes())
}

// The files a file compiles in: the paths plain strings name ([`included`]), and for each path built at compile time the strings it is
// built of, none where it names no string of its own.
pub(super) fn compiled_in(path: &str, text: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let chars: Vec<char> = tokens(text).chars().collect();
    let mut built = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if let Some((_, end)) = include_at(&chars, i) {
            i = end;
        } else if let Some((parts, end)) = built_at(&chars, i) {
            built.push(parts);
            i = end;
        } else if chars[i] == '"' || raw_start(&chars, i) {
            i = literal_end(&chars, i);
        } else if chars[i] == '\'' {
            i = char_end(&chars, i);
        } else {
            i += 1;
        }
    }
    (included(path, text), built)
}

// The strings a compiling-in macro at `at` builds its path of, a variable's name (`env!`) left out, and one past its closing bracket.
fn built_at(chars: &[char], at: usize) -> Option<(Vec<String>, usize)> {
    let word = ["include", "include_str", "include_bytes"]
        .into_iter()
        .find(|w| word_at(chars, at, w))?;
    let mark = at + word.len();
    let open = mark + 1 + usize::from(chars.get(mark + 1) == Some(&' '));
    if chars.get(mark) != Some(&'!') || !matches!(chars.get(open), Some('(' | '[' | '{')) {
        return None;
    }
    let end = balanced(chars, open)?;
    let (mut parts, mut i) = (Vec::new(), open);
    while i < end {
        if chars[i] != '"' {
            i += 1;
            continue;
        }
        let close = literal_end(chars, i);
        if !chars[..i].ends_with(&['e', 'n', 'v', '!', '(']) {
            parts.push(chars[i + 1..close - 1].iter().collect());
        }
        i = close;
    }
    Some((parts, end))
}

// The text's code as [`compiled`] reads it.
fn tokens(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let (mut gap, mut i) = (false, 0);
    while i < chars.len() {
        let (c, next) = (chars[i], chars.get(i + 1).copied());
        let mut said = String::new();
        if c.is_whitespace() {
            i += 1;
        } else if c == '/' && next == Some('/') {
            let len = chars[i..].iter().take_while(|&&x| x != '\n').count();
            let marks = chars[i..].iter().take_while(|&&x| x == '/').count();
            if marks == 3 || chars.get(i + 2) == Some(&'!') {
                said.extend(&chars[i..i + len]);
                said.push('\n');
            }
            i += len;
        } else if c == '/' && next == Some('*') {
            // a doc block is copied to `said`; a plain one leaves only its line ends in the scratch string
            i = block(&chars, i, &mut String::new(), &mut said, &mut false);
        } else {
            let end = match c {
                _ if c == '"' || raw_start(&chars, i) => literal_end(&chars, i),
                '\'' => char_end(&chars, i),
                _ => i + 1,
            };
            said.extend(&chars[i..end]);
            i = end;
        }
        if said.is_empty() {
            gap = true;
            continue;
        }
        if std::mem::take(&mut gap) && !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&said);
    }
    out
}

// End a line: a line a removed comment left empty goes, one it shortened loses its trailing space, any other stays as it was.
fn end_line(out: &mut String, line: &mut String, cut: &mut bool, newline: bool) {
    let kept = if *cut { line.trim_end() } else { line.as_str() };
    if !(*cut && kept.trim().is_empty()) {
        out.push_str(kept);
        if newline {
            out.push('\n');
        }
    }
    line.clear();
    *cut = false;
}

// A block comment from `at` (nested, as Rust's are): a doc block copied, a plain one removed line by line; where it ends.
fn block(chars: &[char], at: usize, out: &mut String, line: &mut String, cut: &mut bool) -> usize {
    let third = chars.get(at + 2).copied();
    let doc =
        third == Some('!') || (third == Some('*') && !matches!(chars.get(at + 3), Some('*' | '/')));
    let mut depth = 0;
    let mut i = at;
    while i < chars.len() {
        let pair = (chars[i], chars.get(i + 1).copied());
        let step = if pair == ('/', Some('*')) {
            depth += 1;
            2
        } else if pair == ('*', Some('/')) {
            depth -= 1;
            2
        } else {
            1
        };
        if doc {
            line.extend(&chars[i..i + step]);
        } else if chars[i] == '\n' {
            *cut = true;
            end_line(out, line, cut, true);
        }
        i += step;
        if depth == 0 {
            break;
        }
    }
    *cut |= !doc;
    i
}

// Is `at` the `r` of a raw string (`r"`, `r#"`, `br"`, `cr"`), not a name ending in r?
fn raw_start(chars: &[char], at: usize) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let before = at.checked_sub(1).map(|b| chars[b]);
    let prefix_ok = match before {
        Some('b' | 'c') => !at.checked_sub(2).is_some_and(|b| ident(chars[b])),
        Some(p) => !ident(p),
        None => true,
    };
    let hashes = chars[at + 1..].iter().take_while(|&&c| c == '#').count();
    chars[at] == 'r' && prefix_ok && chars.get(at + 1 + hashes) == Some(&'"')
}

// Where a string literal from `at` ends: a plain one at its unescaped quote, a raw one at its quote and as many `#` as it opened with.
fn literal_end(chars: &[char], at: usize) -> usize {
    if chars[at] == '"' {
        let mut i = at + 1;
        while i < chars.len() && chars[i] != '"' {
            i += if chars[i] == '\\' { 2 } else { 1 };
        }
        return (i + 1).min(chars.len());
    }
    let hashes = chars[at + 1..].iter().take_while(|&&c| c == '#').count();
    let close: Vec<char> = std::iter::once('"')
        .chain(std::iter::repeat_n('#', hashes))
        .collect();
    let body = at + 2 + hashes;
    chars[body.min(chars.len())..]
        .windows(close.len())
        .position(|w| w == close.as_slice())
        .map_or(chars.len(), |p| body + p + close.len())
}

// Where a `'` from `at` ends: a char literal (`'x'`, `'\n'`, `'\''`) at its closing quote, a lifetime or label after the quote alone.
fn char_end(chars: &[char], at: usize) -> usize {
    if chars.get(at + 1) == Some(&'\\') {
        let close = chars[at + 3..].iter().position(|&c| c == '\'');
        return close.map_or(chars.len(), |p| at + 3 + p + 1);
    }
    if chars.get(at + 2) == Some(&'\'') {
        return at + 3;
    }
    at + 1
}

// A crate's interface as another crate's lint reads it: its code with the bodies of the functions no other crate can see into replaced
// by `{}`. A body stays where it can reach another crate: a `const fn`'s (evaluated where it is used) and an `async fn`'s or one with
// `impl` in its signature (a returned `impl Trait`'s auto traits follow from it), and a body holding an `impl` block or a
// `macro_rules!`, seen crate-wide. A `macro_rules!` stays whole. Not exact: a lint that reads another crate's body through the compiler
// would go unrun until the interface moves. A text the lexer cannot read to its end keeps all its code.
fn interface_text(text: &str) -> String {
    let code = code_text(text);
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::with_capacity(code.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || raw_start(&chars, i) {
            let end = literal_end(&chars, i);
            out.extend(&chars[i..end]);
            i = end;
        } else if c == '\'' {
            let end = char_end(&chars, i);
            out.extend(&chars[i..end]);
            i = end;
        } else if word_at(&chars, i, "macro_rules") {
            let Some(end) = chars[i..]
                .iter()
                .position(|&x| matches!(x, '{' | '(' | '['))
                .and_then(|o| balanced(&chars, i + o))
            else {
                return code;
            };
            out.extend(&chars[i..end]);
            i = end;
        } else if word_at(&chars, i, "fn") && named_after(&chars, i + 2) {
            let Some((open, close)) = body(&chars, i) else {
                return code;
            };
            let head: String = chars[i..open].iter().collect();
            if open == close {
                // a declaration with no body: its `;` is copied next
                out.push_str(&head);
                i = open;
                continue;
            }
            let inner: String = chars[open..close].iter().collect();
            let item = &out[out.rfind(['{', '}', ';']).map_or(0, |p| p + 1)..];
            let visible = has_word(item, "const")
                || has_word(item, "async")
                || has_word(&head, "impl")
                || has_word(&inner, "impl")
                || has_word(&inner, "macro_rules");
            out.push_str(&head);
            out.push_str(if visible { &inner } else { "{}" });
            i = close;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// Is the word `w` at `at`, whole?
fn word_at(chars: &[char], at: usize, w: &str) -> bool {
    let len = w.chars().count();
    let before = at.checked_sub(1).is_some_and(|b| ident(chars[b]));
    let after = chars.get(at + len).is_some_and(|&c| ident(c));
    !before && !after && chars[at..].iter().take(len).copied().eq(w.chars())
}

fn has_word(text: &str, w: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len()).any(|i| word_at(&chars, i, w))
}

// Is a name next (a function item, `fn name`), not a function pointer type (`fn(u8)`)?
fn named_after(chars: &[char], at: usize) -> bool {
    let next = chars[at..].iter().find(|c| !c.is_whitespace());
    next.is_some_and(|&c| c.is_alphabetic() || c == '_')
}

// A function's body from its `fn` at `at`: where its `{` opens and its matching `}` closes (one past it); none for a declaration
// with no body (`;` first), and none where it never closes.
fn body(chars: &[char], at: usize) -> Option<(usize, usize)> {
    let mut depth = 0i32;
    for (i, &c) in chars.iter().enumerate().skip(at) {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ';' if depth == 0 => return Some((i, i)),
            '{' if depth == 0 => return balanced(chars, i).map(|end| (i, end)),
            _ => {}
        }
    }
    None
}

// One past the delimiter matching the one at `at`, literals and chars read as such; none where it never closes.
fn balanced(chars: &[char], at: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut i = at;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || raw_start(chars, i) {
            i = literal_end(chars, i);
            continue;
        }
        if c == '\'' {
            i = char_end(chars, i);
            continue;
        }
        depth += i32::from(matches!(c, '{' | '(' | '[')) - i32::from(matches!(c, '}' | ')' | ']'));
        i += 1;
        if depth == 0 {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests;
