// What ties the factory to the map project, line by line: a tie is one name of the other side on one line, counted once however often the
// line says it. The six kinds are those of F532's FR-006. Which side a file is on comes from [`crate::sides`], the map project's words from
// `words.json` beside those lists, and both are read from the tree judged, so that the count and a check of new code never disagree.
//
// A path is taken first ([`paths`]) and its words are not counted again; what is left of the line is looked through for the words
// ([`words`]). A dependency's own line in a `Cargo.toml` is that tie and no other. A line of Rust code is first asked what it is built on
// ([`modules`]), and the words of a path so told are not counted again.

pub mod code;
pub mod modules;
pub mod paths;
pub mod place;
pub mod single;
pub mod words;

use std::collections::BTreeSet;

use crate::sides::{Lists, Matter, Side, DECISIONS, DIR};
use crate::source::Source;
use modules::Modules;
use paths::Paths;
use place::{Line, Place, Places};
use single::Single;
use words::Words;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Dependencies,
    Paths,
    Words,
    Documents,
    Candidates,
    Needs,
    // no tie: the repository's own names, told so that nobody forgets what is left out
    Names,
    // no tie either: where the factory takes it that there is one project ([`single`])
    OneProject,
}

impl Kind {
    pub const ALL: &'static [Self] = &[
        Self::Dependencies,
        Self::Paths,
        Self::Words,
        Self::Documents,
        Self::Candidates,
        Self::Needs,
        Self::Names,
        Self::OneProject,
    ];

    // The word that asks for the kind's own lines.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dependencies => "dependencies",
            Self::Paths => "paths",
            Self::Words => "words",
            Self::Documents => "documents",
            Self::Candidates => "candidates",
            Self::Needs => "needs",
            Self::Names => "names",
            Self::OneProject => "one-project",
        }
    }

    #[must_use]
    pub const fn what(self) -> &'static str {
        match self {
            Self::Dependencies => "factory code built on the map project's code",
            Self::Paths => "factory code naming the map project's folders and files",
            Self::Words => "factory code naming maps, research or the setting otherwise",
            Self::Documents => "factory decisions and documents naming any of these",
            Self::Candidates => {
                "the map project's files naming the factory's, which may hold its rules or code"
            }
            Self::Needs => "the map project's code built on factory code, not to be removed",
            Self::Names => "left out of the ties: this repository's own names in the factory's files, for one renaming",
            Self::OneProject => "left out of the ties: places in factory code that take it there is one project",
        }
    }

    // The side whose files hold it.
    #[must_use]
    pub const fn of(self) -> Side {
        match self {
            Self::Candidates | Self::Needs => Side::MapProject,
            _ => Side::Factory,
        }
    }

    // Whether the file at `path`, on that side, can hold a tie of the kind.
    #[must_use]
    pub fn may_hold(self, path: &str) -> bool {
        match self {
            Self::Dependencies | Self::Needs => {
                path.ends_with("Cargo.toml") || path.ends_with(".rs")
            }
            Self::Documents => place::document(path),
            Self::Paths | Self::Words | Self::OneProject => !place::document(path),
            Self::Candidates | Self::Names => true,
        }
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tie {
    pub kind: Kind,
    pub line: usize,
    pub name: String,
    pub place: Place,
}

// What a file marked `held` is shown by where it names nothing of the factory's: general code that the factory calls, or a rule in plain words.
const HELD: &str = "held, and names nothing of the factory's";

// Which text of a file is read: the one that stands in the tree, or one it had before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    Stands,
    Gone,
}

pub struct Reader<'t> {
    lists: &'t Lists,
    words: Words,
    paths: Paths<'t>,
    modules: Modules,
    single: Single,
    // the factory's process decisions, and the make targets of its make files
    decisions: BTreeSet<&'t str>,
    targets: BTreeSet<String>,
}

impl<'t> Reader<'t> {
    // The reader of `source`, whose tracked files are `tracked` and whose sides are `lists`.
    //
    // # Errors
    // The list of words could not be read, or is not of its form.
    pub fn of(source: &Source, tracked: &'t [String], lists: &'t Lists) -> Result<Self, String> {
        let at = format!("{DIR}/{}", words::FILE);
        let text = source.text(&at);
        let text = text.ok_or_else(|| format!("{}: it could not be read", source.named(&at)))?;
        let factory = |path: &str| lists.side(path) == Some(Side::Factory);
        let make = tracked.iter().map(String::as_str);
        let make: Vec<&str> = make
            .filter(|p| p.ends_with(".mk") || *p == "Makefile")
            .filter(|p| factory(p))
            .collect();
        let decisions = tracked.iter().filter_map(|p| {
            let name = p.strip_prefix(DECISIONS)?.strip_prefix('/')?;
            name.strip_suffix("/ident.json").filter(|_| factory(p))
        });
        let words = Words::of(&text)?;
        let at = format!("{DIR}/{}", single::FILE);
        let branches = source.text(&at).unwrap_or_else(|| "{}".to_owned());
        Ok(Self {
            lists,
            single: Single::of(&branches).map_err(|e| format!("{at}: {e}"))?,
            words,
            paths: Paths::of(tracked, lists),
            modules: Modules::of(source.clone(), tracked),
            decisions: decisions.collect(),
            targets: source
                .texts(&make)
                .iter()
                .flat_map(|t| targets(t))
                .collect(),
        })
    }

    // How many words of the map project `text` holds, each once a line: a help to whoever places a file by hand.
    #[must_use]
    pub fn map_words(&self, text: &str) -> usize {
        let on = |line| {
            self.words
                .found(line, &[])
                .iter()
                .filter(|f| !f.own)
                .count()
        };
        text.lines().map(on).sum()
    }

    // The ties of the file at `path`, whose text is `text`, in the order of its lines. A file that is on neither side ties nothing.
    // What its Rust code is built on is read from the tree's own text of it, not from `text`.
    pub fn ties(&mut self, path: &str, text: &str) -> Vec<Tie> {
        self.ties_on(path, text, Text::Stands, &|_| true)
    }

    // [`Reader::ties`] on the lines that `wanted` takes alone.
    pub fn ties_on(
        &mut self,
        path: &str,
        text: &str,
        which: Text,
        wanted: &dyn Fn(usize) -> bool,
    ) -> Vec<Tie> {
        let side = self.lists.side(path);
        let (depends, names) = match side {
            Some(Side::Factory) if place::document(path) => (Kind::Dependencies, Kind::Documents),
            Some(Side::Factory) => (Kind::Dependencies, Kind::Paths),
            Some(Side::MapProject) => (Kind::Needs, Kind::Candidates),
            _ => return Vec::new(),
        };
        // a file marked as only using the factory still shows what its code is built on
        let matter = self
            .lists
            .matter(path)
            .filter(|_| names == Kind::Candidates);
        let read = matter != Some(Matter::Used);
        let gone = (which == Text::Gone).then_some(text);
        let mut built = self.modules.ties(path, self.lists, gone, wanted);
        let mut places = Places::of(path, text);
        let mut manifest = path.ends_with("Cargo.toml").then(Manifest::default);
        let mut out = Vec::new();
        for (n, line) in (1..).zip(text.lines()) {
            let at = places.next(line);
            let package = manifest.as_mut().and_then(|m| m.package(path, line));
            if !wanted(n) {
                continue;
            }
            let built = built.remove(&n).unwrap_or_default();
            let mut found = match package {
                Some((package, place)) => {
                    let other = self.lists.side(&format!("{package}/Cargo.toml"));
                    let tied = other.is_some() && other != side;
                    tied.then_some((depends, package, place))
                        .into_iter()
                        .collect()
                }
                None if !read => Vec::new(),
                None if names == Kind::Candidates => self.of_factory(line, &at),
                None => self.of_map_project(line, &at, names, &built.spans),
            };
            if names == Kind::Paths {
                found.extend(self.one_project(line, &at));
            }
            let on = built.on.into_iter();
            found.extend(on.map(|(file, from)| (depends, file, at.at(from))));
            out.extend(found.into_iter().map(|(kind, name, place)| Tie {
                kind,
                line: n,
                name,
                place,
            }));
        }
        if matter == Some(Matter::Held) && !out.iter().any(|t| t.kind == names) {
            out.push(Tie {
                kind: names,
                line: 1,
                name: HELD.to_owned(),
                place: Places::of(path, text).next("").at(0),
            });
        }
        out
    }

    // The map project's folders and files that `line` names, as ties of the kind `paths`, then its other words.
    fn of_map_project(
        &mut self,
        line: &str,
        at: &Line,
        paths: Kind,
        built: &[(usize, usize)],
    ) -> Vec<(Kind, String, Place)> {
        let spans = self.named(line, Side::MapProject);
        let words = match paths {
            Kind::Paths => Kind::Words,
            other => other,
        };
        let mut out = once(line, at, paths, &spans);
        let told = |f: &words::Found| built.iter().any(|s| s.0 <= f.at && f.at < s.1);
        let mut found = self.words.found(line, &spans);
        // the repository's own name in such a path is still to be renamed
        found.retain(|f| f.own || !told(f));
        let tie = |f: words::Found| {
            let kind = if f.own { Kind::Names } else { words };
            (kind, f.name.to_owned(), at.at(f.at))
        };
        out.extend(found.into_iter().map(tie));
        out
    }

    // Where `line`, but for its comment, takes it that there is one project, each sort and name once.
    fn one_project(&self, line: &str, at: &Line) -> Vec<(Kind, String, Place)> {
        let mut seen = BTreeSet::new();
        let mut found = self.single.found(line, &self.words);
        found.retain(|(from, name)| !at.comments(*from) && seen.insert(name.clone()));
        let tie = |(from, name)| (Kind::OneProject, name, at.at(from));
        found.into_iter().map(tie).collect()
    }

    // Where `line` names a folder or a file on `side`.
    fn named(&mut self, line: &str, side: Side) -> Vec<(usize, usize)> {
        let mut spans = paths::tokens(line);
        spans.retain(|(from, to)| {
            let name = &line[*from..*to];
            let map = side == Side::MapProject;
            if map && self.words.from_root(name) {
                return true;
            }
            let mut on = |name: &str| self.paths.side(name) == Some(side);
            // in a folder of that side, a file of any name is its own
            let end = self.words.before_not_file(name).filter(|_| map);
            on(name) && end.is_none_or(|folder| on(&format!("{folder}/")))
        });
        spans
    }

    // The factory's folders, files, decisions and make targets that `line` names.
    fn of_factory(&mut self, line: &str, at: &Line) -> Vec<(Kind, String, Place)> {
        let mut spans = self.named(line, Side::Factory);
        let mut make = None;
        for (from, word) in named_words(line) {
            let to = from + word.len();
            if self.decisions.contains(word) {
                spans.push((from, to));
            }
            if let Some(from) = make.filter(|_| self.targets.contains(word)) {
                spans.push((from, to));
            }
            make = (word == "make").then_some(from);
        }
        once(line, at, Kind::Candidates, &spans)
    }
}

// What stands at `spans` of `line`, each name once.
fn once(line: &str, at: &Line, kind: Kind, spans: &[(usize, usize)]) -> Vec<(Kind, String, Place)> {
    let mut seen = BTreeSet::new();
    let new = spans.iter().filter(|s| seen.insert(&line[s.0..s.1]));
    new.map(|s| (kind, line[s.0..s.1].to_owned(), at.at(s.0)))
        .collect()
}

// The words of `line` as a decision's or a target's name is written, each with its place.
fn named_words(line: &str) -> impl Iterator<Item = (usize, &str)> {
    let start = line.as_ptr() as usize;
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|w| !w.is_empty())
        .map(move |w| (w.as_ptr() as usize - start, w))
}

// The targets that a make file's `text` has a rule for.
fn targets(text: &str) -> Vec<String> {
    let named = |line: &str| {
        let (names, rest) = line.split_once(':')?;
        let name = |c: char| c.is_ascii_alphanumeric() || " _-".contains(c);
        let rule = !rest.starts_with('=') && !names.starts_with(' ') && names.chars().all(name);
        rule.then(|| names.split(' ').map(str::to_owned).collect::<Vec<_>>())
    };
    text.lines().filter_map(named).flatten().collect()
}

// Where in a `Cargo.toml` the reading stands: whether in a table of dependencies, and in one for tests alone.
#[derive(Default)]
struct Manifest {
    dependencies: bool,
    dev: bool,
}

impl Manifest {
    // The folder of the package that `line` depends on by its path, in a test's place where tests alone need it. A crate that names itself, to turn its own
    // features on in its tests, is on its own side and so ties nothing.
    fn package(&mut self, manifest: &str, line: &str) -> Option<(String, Place)> {
        if line.starts_with('[') {
            self.dependencies = line.contains("dependencies");
            self.dev = line.contains("dev-dependencies");
        }
        if !self.dependencies || line.trim_start().starts_with('#') {
            return None;
        }
        let (_, rest) = line.split_once("path = \"")?;
        let (to, _) = rest.split_once('"')?;
        let (folder, _) = manifest.rsplit_once('/').unwrap_or_default();
        let place = if self.dev { Place::Test } else { Place::Code };
        Some((modules::below(folder, to), place))
    }
}

#[cfg(test)]
mod tests;
