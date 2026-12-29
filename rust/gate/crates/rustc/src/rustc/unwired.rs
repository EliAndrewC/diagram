// A RUST FILE THAT NO `mod` LINE NAMES IS REFUSED. The compiler never opens such a file, so its tests never run and no other check misses
// them: a tests file passed its builder's checks and its hand-in so on 2026-12-28, and another stood so for three days.
//
// Before a run of tests, or of the compile alone, asks for a build, each of its crates is walked from its roots (`src/lib.rs`,
// `src/main.rs`, `src/bin/`, a `path` of its `Cargo.toml`) along its `mod` lines, `#[path]`s and `include!`s, as the compiler does. A
// `.rs` file under its `src/` that the walk never meets is named. The whole crate is walked, not the changed files alone, since the
// line that named a file can go while the file stays.
//
// The same walk names the modules a `#[path]` leads away from where a file's place would name them ([`strayed`]), for the pick of a change's
// tests and for the kept keys. `kept/code.rs` reads `mod` lines too, but of a file alone.
//
// A file read as text (`include_str!`, `include_bytes!`) is data and counts as named. A `mod` under any `cfg` counts too: some build
// compiles it. NOT SEEN: a file only a `build.rs` or another crate's `#[path]` names, and an `include!` of a path put together by `concat!`,
// all refused though compiled; none stood on 2026-12-28.
// PROCESS: COVERAGE_FLOOR_FULL.every_file_named

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_rustc_base::{blanked, rust_sources};

use super::kept::module_under;
use super::{phase, re, World};
use crate::Reply;

static ROOT: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)\bpath\s*=\s*"([^"]+\.rs)""#));

// `path` with its `.` and `..` worked out by its words alone.
pub(super) fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => drop(out.pop()),
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

// Where the modules a source declares are looked for: a directory, and in it the declaring file's own folder (`a.rs`'s is `a/`; a crate's
// root, a `mod.rs` and a file a `#[path]` names have none), which a `#[path]` passes over; the module path of what is declared there, and
// whether a `#[path]` led to it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    dir: PathBuf,
    own: Option<String>,
    module: String,
    strayed: bool,
}

impl Place {
    fn at(file: &Path, own: Option<&str>) -> Self {
        Self {
            dir: file.parent().unwrap_or(Path::new("")).to_path_buf(),
            own: own.map(str::to_owned),
            module: String::new(),
            strayed: false,
        }
    }

    // The module `name` declared here, its own modules looked for in `dir`; `led` there by a `#[path]`.
    fn under(&self, name: &str, dir: PathBuf, led: bool) -> Self {
        Self {
            dir,
            own: None,
            module: module_under(&self.module, name),
            strayed: self.strayed || led,
        }
    }

    fn folder(&self) -> PathBuf {
        self.dir.join(self.own.as_deref().unwrap_or(""))
    }
}

// The string literal that opens `text`, if one does.
fn literal(text: &str) -> Option<&str> {
    text.trim_start().strip_prefix('"')?.split('"').next()
}

// The words of a blanked source, one byte a character: each name, and each other sign alone. By hand and not by a pattern: a walk of
// every crate by a pattern's captures took 50 s, one of them for each brace (2026-12-28).
struct Words<'t> {
    code: &'t str,
    at: usize,
}

impl<'t> Words<'t> {
    fn next(&mut self) -> Option<&'t str> {
        let bytes = self.code.as_bytes();
        let named = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
        let blank = bytes[self.at..]
            .iter()
            .take_while(|b| b.is_ascii_whitespace());
        let from = self.at + blank.count();
        let long = bytes[from..].iter().take_while(|b| named(b)).count();
        self.at = bytes.len().min(from + long.max(1));
        (from < bytes.len()).then(|| &self.code[from..self.at])
    }

    // Is the next word `word`? It is taken if so.
    fn takes(&mut self, word: &str) -> bool {
        let at = self.at;
        let it_is = self.next() == Some(word);
        if !it_is {
            self.at = at;
        }
        it_is
    }
}

// The walk of one crate: the files met, each with the place its own modules are looked for, and the files named at all. `strays` opens
// only what a `#[path]` led to, each file of it with its module's path in `led`.
#[derive(Default)]
struct Walk {
    met: BTreeSet<(PathBuf, Place)>,
    named: BTreeSet<PathBuf>,
    strays: bool,
    led: Vec<(PathBuf, String)>,
    // the files open now: one that names itself is no crate the compiler takes, and would be walked without end
    open: Vec<PathBuf>,
}

impl Walk {
    fn root(&mut self, file: &Path) {
        self.open(file, None, &Place::at(file, None));
    }

    // `file`, the source of the module `of`, its own modules in the folder `own` beside it.
    fn open(&mut self, file: &Path, own: Option<&str>, of: &Place) {
        let file = plain(file);
        let place = Place {
            module: of.module.clone(),
            strayed: of.strayed,
            ..Place::at(&file, own)
        };
        if self.strays && !place.strayed
            || self.open.contains(&file)
            || !self.met.insert((file.clone(), place.clone()))
        {
            return;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            return;
        };
        self.named.insert(file.clone());
        if place.strayed {
            self.led.push((file.clone(), place.module.clone()));
        }
        self.open.push(file);
        self.read(&text, place);
        self.open.pop();
    }

    // The modules and includes of one source, whose own are looked for at `place`.
    fn read(&mut self, text: &str, place: Place) {
        // one byte a character, so that a place in the blanked text is the same one in the text
        let text: String = text
            .chars()
            .map(|c| if c.is_ascii() { c } else { '_' })
            .collect();
        let code = blanked(&text);
        let mut words = Words { code: &code, at: 0 };
        let beside = place.clone();
        // the place of each block open, none for one that is no module's
        let mut within = vec![Some(place)];
        // the paths the attributes above the next item give it, and whether one of them holds under a condition only
        let (mut paths, mut maybe) = (Vec::new(), false);
        while let Some(word) = words.next() {
            let here = || within.iter().rev().flatten().next().cloned();
            match word {
                "cfg_attr" => maybe = true,
                "path" if words.takes("=") => {
                    paths.extend(literal(&text[words.at..]).map(str::to_owned));
                }
                "mod" => {
                    let Some((name, here)) = words.next().zip(here()) else {
                        break;
                    };
                    let name = if name == "r" && words.takes("#") {
                        words.next().unwrap_or_default()
                    } else {
                        name
                    };
                    let at = std::mem::take(&mut paths);
                    if words.takes(";") {
                        self.declared(&here, name, &at, maybe);
                    } else if words.takes("{") {
                        let dir = at
                            .first()
                            .map_or_else(|| here.folder().join(name), |p| here.dir.join(p));
                        within.push(Some(here.under(name, dir, !at.is_empty())));
                    }
                    maybe = false;
                }
                "include" | "include_str" | "include_bytes" if words.takes("!") => {
                    // its bracket, which is left to the walk: an `include!{` is a block that ends
                    let body = text[words.at..].trim_start().get(1..).unwrap_or_default();
                    match literal(body).map(|path| beside.dir.join(path)) {
                        Some(file) if word == "include" => self.open(&file, None, &beside),
                        Some(file) => drop(self.named.insert(plain(&file))),
                        None => {}
                    }
                }
                "{" | "}" | ";" => {
                    if word == "{" {
                        within.push(None);
                    } else if word == "}" {
                        within.pop();
                    }
                    paths.clear();
                    maybe = false;
                }
                _ => {}
            }
        }
    }

    // `mod name;` met at `here`, with the paths its attributes give it.
    fn declared(&mut self, here: &Place, name: &str, paths: &[String], maybe: bool) {
        let of = |led| here.under(name, PathBuf::new(), led);
        for path in paths {
            self.open(&here.dir.join(path), None, &of(true));
        }
        if paths.is_empty() || maybe {
            let folder = here.folder();
            self.open(&folder.join(format!("{name}.rs")), Some(name), &of(false));
            self.open(&folder.join(name).join("mod.rs"), None, &of(false));
        }
    }
}

// The files a `#[path]` of `file`, whose text is `text` and module path `module`, leads to - one that names a file, or one on an inline
// module, whose own `mod` lines are then looked for elsewhere - and the files those declare in turn, of whatever crate, each with its
// module path as libtest names it. `file` is taken to stand where its module path says.
pub(super) fn strayed(file: &Path, text: &str, module: &str) -> Vec<(PathBuf, String)> {
    if !text.contains("#[path") {
        return Vec::new();
    }
    let file = plain(file);
    let rooted = ["lib.rs", "main.rs", "mod.rs"]
        .iter()
        .any(|r| file.ends_with(r))
        || file.parent().is_some_and(|d| d.ends_with("src/bin"));
    let own = file.file_stem().filter(|_| !rooted);
    let place = Place {
        module: module.to_owned(),
        ..Place::at(&file, own.map(|s| s.to_string_lossy()).as_deref())
    };
    let mut walk = Walk {
        strays: true,
        open: vec![file],
        ..Walk::default()
    };
    walk.read(text, place);
    walk.led
}

// The `.rs` files under `src/` of `manifest`'s crate that nothing compiled or read names, in order.
fn of(manifest: &Path) -> Vec<PathBuf> {
    let dir = plain(manifest.parent().unwrap_or(Path::new("")));
    let src = dir.join("src");
    let mut files = Vec::new();
    rust_sources(&src, &mut files);
    let mut walk = Walk::default();
    for root in ["lib.rs", "main.rs"] {
        walk.root(&src.join(root));
    }
    let told = std::fs::read_to_string(manifest).unwrap_or_default();
    for root in ROOT.captures_iter(&told).map_while(Result::ok) {
        walk.root(&dir.join(&root[1]));
    }
    // a program of `src/bin/`: a file there, or a folder's `main.rs`
    let bin = src.join("bin");
    for file in &files {
        let up = file.parent();
        if up == Some(&bin)
            || (file.ends_with("main.rs") && up.and_then(Path::parent) == Some(&bin))
        {
            walk.root(file);
        }
    }
    files.retain(|f| !walk.named.contains(f));
    files.sort();
    files
}

// The refusal of a run over `crates` where one holds such a file, for the commands that run its tests or stand in for them.
pub(super) fn refused<'a>(
    world: &World,
    cmd: &str,
    crates: impl Iterator<Item = &'a PathBuf>,
) -> Option<Reply> {
    if !["test", "check"].contains(&cmd) {
        return None;
    }
    let root: &Path = &world.root;
    let crates: Vec<PathBuf> = crates.cloned().collect();
    let left = phase::stretch(world, "unwired", &crates, || {
        crates.iter().flat_map(|m| of(m)).collect::<Vec<_>>()
    });
    let names: String = left
        .iter()
        .map(|f| format!("  {}\n", f.strip_prefix(root).unwrap_or(f).display()))
        .collect();
    (!names.is_empty()).then(|| Reply {
        stdout: String::new(),
        stderr: format!("rust-checks: no `mod`, `#[path]` or `include` names these files, so nothing compiles them and no test in them runs:\n{names}  fix: add the `mod` line to the module above each, or delete the file\n"),
        code: 1,
    })
}

#[cfg(test)]
mod tests;
