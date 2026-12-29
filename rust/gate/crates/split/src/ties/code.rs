// A Rust file read for the names that code is built on: the modules it declares, what it brings in by `use`, the items it defines, and each
// path it writes, with where it stands. No types are read and no macro is run. A file is read as its modules, itself and those written out
// inside it; which file a path leads to is [`super::modules`]'s to say.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::Regex;

// A comment, a string or a character is one token, so that nothing is read inside it; then a word, `::`, and
// the marks that this reading asks for: there are over ten million others.
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(
        r###"(?s)//[^\n]*|/\*.*?\*/|\bb?r"[^"]*"|\bb?r#".*?"#|\bb?r##".*?"##|"(?:\\.|[^"\\])*"|'(?:\\[^\n]+?|[^'\\\n])'|\w+|::|[{}(\[;,*=<>]"###,
    )
    .expect("a fixed pattern")
});

// One part of a path as written: its place is that in its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub line: usize,
    pub from: usize,
    pub to: usize,
    pub name: String,
}

// A module: a whole file, or one written out inside it, `inside` being the names from the file's own down to it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Module {
    pub inside: Vec<String>,
    // the modules it declares, each with the file that a `#[path]` gives it
    pub declared: BTreeMap<String, Option<String>>,
    pub items: BTreeSet<String>,
    // what a `use` names here, and the paths it takes everything from
    pub brought: BTreeMap<String, Vec<String>>,
    pub all_of: Vec<Vec<String>>,
    pub paths: Vec<Vec<Part>>,
}

// A [`Part`] whose name still stands in the text: few become one.
#[derive(Clone, Copy)]
struct Token<'t> {
    line: usize,
    from: usize,
    to: usize,
    name: &'t str,
}

impl Token<'_> {
    fn part(self) -> Part {
        Part {
            line: self.line,
            from: self.from,
            to: self.to,
            name: self.name.to_owned(),
        }
    }
}

// The modules of the file that reads `text`, its own first.
#[must_use]
pub fn read(text: &str) -> Vec<Module> {
    let mut code = Code {
        tokens: tokens(text),
        at: 0,
        modules: vec![Module::default()],
        open: vec![Some(0)],
        file: None,
    };
    while let Some(token) = code.next() {
        code.take(token);
    }
    code.modules
}

// The tokens of `text` but its comments.
fn tokens(text: &str) -> Vec<Token<'_>> {
    let (mut line, mut start, mut read) = (1, 0, 0);
    let mut out = Vec::new();
    for found in TOKEN.find_iter(text).map_while(Result::ok) {
        for (at, _) in text[read..found.start()].match_indices('\n') {
            (line, start) = (line + 1, read + at + 1);
        }
        read = found.start();
        let name = found.as_str();
        if !name.starts_with("//") && !name.starts_with("/*") {
            out.push(Token {
                line,
                from: found.start() - start,
                to: found.end() - start,
                name,
            });
        }
    }
    out
}

struct Code<'t> {
    tokens: Vec<Token<'t>>,
    at: usize,
    modules: Vec<Module>,
    // each `{` still open: the module it opened, none where it opened anything else
    open: Vec<Option<usize>>,
    // the file of a `#[path]` just read
    file: Option<String>,
}

fn is_word(name: &str) -> bool {
    name.starts_with(|c: char| c.is_alphabetic() || c == '_')
}

impl<'t> Code<'t> {
    fn next(&mut self) -> Option<Token<'t>> {
        let token = self.tokens.get(self.at).copied();
        self.at += 1;
        token
    }

    fn peek(&self) -> &'t str {
        self.tokens.get(self.at).map_or("", |t| t.name)
    }

    // Whether the next token is `name`, which is then read.
    fn eat(&mut self, name: &str) -> bool {
        let is = self.peek() == name;
        self.at += usize::from(is);
        is
    }

    // Whether the token just read begins an attribute.
    fn attribute(&self) -> bool {
        self.at > 1 && self.tokens[self.at - 2].name == "["
    }

    fn module(&mut self) -> &mut Module {
        let at = self.open.iter().rev().find_map(|o| *o).unwrap_or(0);
        &mut self.modules[at]
    }

    fn take(&mut self, token: Token<'t>) {
        match token.name {
            "{" => self.open.push(None),
            "}" => drop(self.open.pop()),
            "use" => self.used(Vec::new()),
            "mod" => self.declared(),
            "path" if self.attribute() && self.eat("=") => {
                let file = self.next().map(|t| t.name.trim_matches('"').to_owned());
                self.file = file;
            }
            "fn" | "struct" | "enum" | "union" | "const" | "static" | "type" | "trait" => {
                self.item();
            }
            name if is_word(name) => self.path(token),
            _ => {}
        }
    }

    // The item that a word such as `fn` begins, where it stands in a module and not in a function or a type.
    fn item(&mut self) {
        while ["mut", "fn", "unsafe", "extern"].contains(&self.peek()) {
            self.at += 1;
        }
        if is_word(self.peek()) && matches!(self.open.last(), Some(Some(_))) {
            let name = self.peek().to_owned();
            self.module().items.insert(name);
            self.at += 1;
        }
    }

    // `mod name;`, whose name is a path to its file, or `mod name {`.
    fn declared(&mut self) {
        let file = self.file.take();
        let Some(name) = self.next().filter(|t| is_word(t.name)) else {
            return;
        };
        if self.eat(";") {
            let module = self.module();
            module.declared.insert(name.name.to_owned(), file);
            module.paths.push(vec![name.part()]);
        } else if self.eat("{") {
            let mut inside = self.module().inside.clone();
            inside.push(name.name.to_owned());
            self.open.push(Some(self.modules.len()));
            self.modules.push(Module {
                inside,
                ..Module::default()
            });
        }
    }

    // The path that `first` begins; a lone word is none.
    fn path(&mut self, first: Token<'t>) {
        let mut path = vec![first.part()];
        while self.peek() == "::"
            && self
                .tokens
                .get(self.at + 1)
                .is_some_and(|t| is_word(t.name))
        {
            self.at += 1;
            path.extend(self.next().map(Token::part));
        }
        if path.len() > 1 {
            self.module().paths.push(path);
        }
    }

    // What a `use` brings in below `path`: one name, all there is, or a list of either.
    fn used(&mut self, mut path: Vec<Part>) {
        while let Some(token) = self.next() {
            match token.name {
                "::" => {}
                "{" => {
                    while !self.eat("}") && self.at < self.tokens.len() {
                        self.used(path.clone());
                        self.eat(",");
                    }
                    return;
                }
                "*" => {
                    self.module().all_of.push(names(&path));
                    self.module().paths.push(path);
                    return;
                }
                name if is_word(name) => {
                    // `glyph::{self}` is `glyph`
                    if name != "self" || path.is_empty() {
                        path.push(token.part());
                    }
                    if self.peek() != "::" {
                        return self.brought(path);
                    }
                }
                _ => return,
            }
        }
    }

    fn brought(&mut self, path: Vec<Part>) {
        let renamed = self.eat("as").then(|| self.next()).flatten();
        let last = path.last().map(|p| p.name.clone());
        let name = renamed.map(|t| t.name.to_owned()).or(last);
        let to = names(&path);
        let module = self.module();
        module.brought.extend(name.map(|name| (name, to)));
        module.paths.push(path);
    }
}

pub fn names(path: &[Part]) -> Vec<String> {
    path.iter().map(|p| p.name.clone()).collect()
}

#[cfg(test)]
mod tests;
