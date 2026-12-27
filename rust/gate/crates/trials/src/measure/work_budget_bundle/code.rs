// What the bundles read of today's code: for MODE AUDIT, a stage's modules and every module its counters name or its code calls; for MODE
// BUDGET, today's names, which a derivation may not use.
//
// A stage's modules, and those defining a function its counters name, are looked for in Rust and in Python. Today's names, the calls that
// are followed and the keys counted by their own name are looked for in Python alone. `map-data/` holds no Python any longer, so those three
// find something only in the tests' trees. Python is read by a parser and not by pattern; `pyast.rs` says why.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use fancy_regex::Regex;
use serde_json::Value;

use super::pyast::{self, Callee, Module, What};
use super::{glob, py_re, read, rglob, R};

pub(super) const HAMLET: &str = l7r_text::map_data_path!("hamletgen");
// The package the Python in `map-data/` calls itself by, from the folder's place before 2026-12-25 (`l7r_text::map_data`).
const PACKAGE: &str = "l7r.diagram";
// The Rust workspace, which holds the phases' crate.
pub(super) const RUST: &str = "rust";

static KNOB: LazyLock<Regex> =
    LazyLock::new(|| py_re(r#"Knob\(\s*"([a-z0-9_]+)"\s*,\s*\[([^\]]*)\]"#));
static QUOTED: LazyLock<Regex> = LazyLock::new(|| py_re(r#""([a-z0-9_]+)""#));
// a name in backticks, which may be a dotted name or a path, or a bare word shaped as code (an underscore, or a capital inside it)
static IDENT: LazyLock<Regex> =
    LazyLock::new(|| py_re(r"`([A-Za-z_][\w./:]*)`|\b([A-Za-z]\w*_\w*|[A-Z][a-z0-9]+[A-Z]\w*)\b"));
static DOCUMENT: LazyLock<Regex> = LazyLock::new(|| py_re(r"\.(txt|md|json|html)$"));
static CRATE_PATH: LazyLock<Regex> = LazyLock::new(|| py_re(r"\bcrate::([a-z_][a-z0-9_]*)::"));

// [`py_re`] of a pattern made from a stage's or a counter's name, built once a process: a bundle asks some more than once, and building
// one takes longer than searching with it.
fn kept_re(pattern: &str) -> Arc<Regex> {
    static KEPT: LazyLock<Mutex<HashMap<String, Arc<Regex>>>> = LazyLock::new(Mutex::default);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let made = || Arc::new(py_re(pattern));
    Arc::clone(kept.entry(pattern.to_owned()).or_insert_with(made))
}

fn matches(re: &Regex, text: &str) -> bool {
    re.is_match(text).unwrap_or(false)
}

// Whether a path has a component named `target`, a build tree.
fn in_build_tree(p: &Path) -> bool {
    p.components()
        .any(|c| c == Component::Normal("target".as_ref()))
}

// The stage's own files, in both languages:
// - the Python file under the hamlet package defining `stage_<phase>`, and its siblings when it sits in a subpackage;
// - the `.rs` file under `rust/` defining `fn stage_<phase>`, its siblings when it sits in a module directory of its own, and the crate's
//   modules they reach by path.
//
// A form's stage, `<stage>.<form>` (`waterward.polder`, budgeted at its own sizes), has the stage's code: `stage_<stage>`.
//
// # Errors
//
// A source that does not read.
pub fn stage_files(root: &Path, phase: &str) -> R<Vec<PathBuf>> {
    let phase = phase.split_once('.').map_or(phase, |(stage, _)| stage);
    let escaped = fancy_regex::escape(phase);
    let pat = kept_re(&format!(r"(?m)^def stage_{escaped}\("));
    let hamlet = root.join(HAMLET);
    let mut found = Vec::new();
    if hamlet.is_dir() {
        for p in rglob(&hamlet, ".py") {
            if matches(&pat, &read(&p)?) {
                found.push(p);
            }
        }
    }
    // finding no Python is no reason to stop: a stage may exist in Rust alone
    let mut files = match found.first() {
        Some(first) if first.parent() != Some(hamlet.as_path()) => {
            glob(first.parent().unwrap_or(root), "", ".py")
        }
        Some(_) => found,
        None => vec![],
    };
    let rs = kept_re(&format!(
        r"(?m)^\s*(?:pub(?:\(crate\))?\s+)?fn\s+stage_{escaped}\b"
    ));
    let mut rust = Vec::new();
    if root.join(RUST).is_dir() {
        // the pattern is asked only of files holding the stage's name, because running it over every source took a quarter of a second
        let literal = format!("stage_{phase}");
        for p in rglob(&root.join(RUST), ".rs") {
            let text = read(&p)?;
            if text.contains(&literal) && matches(&rs, &text) {
                rust.push(p);
            }
        }
    }
    if let Some(first) = rust.first() {
        let home = first.parent().unwrap_or(root);
        if home.file_name().is_some_and(|n| n != "src") {
            // the module's own file above its directory (`src/sink.rs` for `src/sink/`), where it is not a `mod.rs` inside it
            let own = home.parent().unwrap_or(root).join(format!(
                "{}.rs",
                home.file_name().unwrap_or_default().to_string_lossy()
            ));
            if own.is_file() {
                files.push(own);
            }
            files.extend(glob(home, "", ".rs"));
        } else {
            files.push(first.clone());
        }
        let rs_files: Vec<PathBuf> = files
            .iter()
            .filter(|f| f.extension().is_some_and(|e| e == "rs"))
            .cloned()
            .collect();
        for q in crate_modules(root, &rs_files)? {
            if !files.contains(&q) {
                files.push(q);
            }
        }
    }
    Ok(files)
}

// The crate's modules the stage's Rust reaches by path (`crate::course::drawn` brings `src/course.rs`). The audit has to read every loop
// the stage runs, and some of them, with the counters in them, are in these modules.
fn crate_modules(root: &Path, rs: &[PathBuf]) -> R<Vec<PathBuf>> {
    let src = root.join(RUST).join("phases").join("src");
    let mut out = Vec::new();
    for p in rs {
        let text = read(p)?;
        let names: BTreeSet<String> = CRATE_PATH
            .captures_iter(&text)
            .map_while(Result::ok)
            .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
            .collect();
        for name in names {
            for q in [
                src.join(format!("{name}.rs")),
                src.join(&name).join("mod.rs"),
            ] {
                if q.is_file() && !out.contains(&q) && !rs.contains(&q) {
                    out.push(q);
                }
            }
        }
    }
    Ok(out)
}

// A file's name in the bundle's `code/`: its path from the repository root, `/` as `__`, so that two modules of one name never overwrite
// each other.
pub(super) fn bundled_name(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).map_or_else(
        |_| {
            p.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        },
        |rel| rel.to_string_lossy().replace('/', "__"),
    )
}

// The counters' keys a stage's rows name (`<kind>@<function>`). A row's `ops` may be a mapping, a list of names, or empty.
//
// # Errors
//
// An `ops` of any other shape.
pub fn counter_keys(counts: &[Value]) -> R<Vec<String>> {
    let mut out = Vec::new();
    for r in counts {
        match r.get("ops") {
            None | Some(Value::Null | Value::Bool(false)) => {}
            Some(Value::String(s)) if s.is_empty() => {}
            Some(Value::Number(n)) if n.as_f64() == Some(0.0) => {}
            Some(Value::Object(m)) => out.extend(m.keys().filter(|k| k.contains('@')).cloned()),
            Some(Value::Array(items)) => {
                for k in items {
                    let k = k
                        .as_str()
                        .ok_or("TypeError: argument of type is not iterable")?;
                    if k.contains('@') {
                        out.push(k.to_owned());
                    }
                }
            }
            Some(_) => return Err("TypeError: a stage's ops is not iterable".to_owned()),
        }
    }
    Ok(out)
}

// The modules, in either language, defining each function the stage's counters name (`<kind>@<function>`, a method's class dropped), and
// the Python modules that count one of its keys by its own name ([`keyed_files`]). Work may be counted outside the stage's own module,
// and the audit can only see whether a loop there goes uncounted if it has that module.
//
// # Errors
//
// A source that does not read, or a counters' row of the wrong shape.
pub fn counted_files(root: &Path, counts: &[Value]) -> R<Vec<PathBuf>> {
    let names: BTreeSet<String> = counter_keys(counts)?
        .iter()
        .map(|k| {
            let function = k.split_once('@').map_or("", |(_, f)| f);
            function.rsplit('.').next().unwrap_or(function).to_owned()
        })
        .collect();
    // one pattern for all the names, so that each file is searched once
    let alternation = names
        .iter()
        .map(|n| fancy_regex::escape(n).into_owned())
        .collect::<Vec<_>>()
        .join("|");
    let python = kept_re(&format!(r"(?m)^\s*def (?:{alternation})\("));
    let rust = kept_re(&format!(
        r"(?m)^\s*(?:pub(?:\(crate\))?\s+)?fn (?:{alternation})\b"
    ));
    let defines = |text: &str, rust_file: bool| {
        !names.is_empty() && matches(if rust_file { &rust } else { &python }, text)
    };
    let mut found = Vec::new();
    for p in rglob(&root.join(l7r_text::map_data::DIR), ".py") {
        if defines(&read(&p)?, false) {
            found.push(p);
        }
    }
    for p in rglob(&root.join(RUST), ".rs") {
        if !in_build_tree(&p) && defines(&read(&p)?, true) {
            found.push(p);
        }
    }
    // a key that names no function brings a module only this way, and only a Python one
    for p in keyed_files(root, counts)? {
        if !found.contains(&p) {
            found.push(p);
        }
    }
    Ok(found)
}

// The Python modules under `map-data/` that count one of the stage's keys by its own name (`"write@field_ink"` in the source).
//
// # Errors
//
// A source that does not read, or a counters' row of the wrong shape.
pub(super) fn keyed_files(root: &Path, counts: &[Value]) -> R<Vec<PathBuf>> {
    let keys: Vec<String> = counter_keys(counts)?
        .iter()
        .map(|k| format!("\"{k}\""))
        .collect();
    let mut out = Vec::new();
    for p in rglob(&root.join(l7r_text::map_data::DIR), ".py") {
        let text = read(&p)?;
        if keys.iter().any(|k| text.contains(k.as_str())) {
            out.push(p);
        }
    }
    Ok(out)
}

// The stage's section of the newest call-chain report kept among the run records (`perf-log/*-fanout-*.txt`), or a line saying why there
// is none. Nothing writes these reports any longer, so an old one is passed on as history and never refused for its age.
//
// # Errors
//
// A report that does not read.
pub(super) fn fanout_section(root: &Path, phase: &str) -> R<String> {
    let Some(newest) = glob(
        &l7r_records::records::log_dir(root, l7r_records::records::PERF),
        "",
        ".txt",
    )
    .into_iter()
    .filter(|p| is_fanout(p))
    .next_back() else {
        return Ok(format!(
            "no call-chain report is kept for {phase}, and nothing writes one now (the Python engine's perf-fanout left with it): the counts by function in this bundle are the evidence\n"
        ));
    };
    let rel = newest
        .strip_prefix(root)
        .unwrap_or(&newest)
        .to_string_lossy()
        .into_owned();
    let text = read(&newest)?;
    // a stage's section opens `<stage>: ` at column 0
    let section = kept_re(&format!(
        r"(?ms)^{}: .*?(?=^[a-z_]+: |\Z)",
        fancy_regex::escape(phase)
    ));
    let found = section
        .find(&text)
        .ok()
        .flatten()
        .map(|m| m.as_str().to_owned());
    Ok(format!(
        "from {rel} (history: nothing regenerates it, so it may describe an older engine)\n\n{}",
        found.unwrap_or_else(|| format!("(the report has no section for {phase})\n"))
    ))
}

// `*-fanout-*.txt`.
fn is_fanout(p: &Path) -> bool {
    let name = p.file_name().unwrap_or_default().to_string_lossy();
    name.strip_suffix(".txt")
        .is_some_and(|stem| stem.contains("-fanout-"))
}

// A module's tree and what it defines, read once a run.
struct Parsed {
    tree: Module,
    defined: HashSet<String>,
}

// Every function and class a module defines, at its top level or as a method.
fn defined(tree: &Module) -> HashSet<String> {
    pyast::walk(tree)
        .into_iter()
        .filter_map(|n| match &n.what {
            What::Def(name) | What::Class(name, _) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

// A module's imports from `l7r`: each name brought in by `from M import n as b` (b -> (M, n)), each `import M as m` (m -> M).
type Imports = (HashMap<String, (String, String)>, HashMap<String, String>);

// The parsed modules of one run, each parsed once: an audit asks for the same modules over a thousand times, and parsing them each time
// took 18 seconds.
pub(super) struct Code<'a> {
    root: &'a Path,
    parsed: HashMap<PathBuf, std::rc::Rc<Parsed>>,
}

impl<'a> Code<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Code {
            root,
            parsed: HashMap::new(),
        }
    }

    fn parse(&mut self, path: &Path) -> R<std::rc::Rc<Parsed>> {
        if let Some(p) = self.parsed.get(path) {
            return Ok(p.clone());
        }
        let tree = pyast::parse(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        let p = std::rc::Rc::new(Parsed {
            defined: defined(&tree),
            tree,
        });
        self.parsed.insert(path.to_owned(), p.clone());
        Ok(p)
    }

    fn module_file(&self, dotted: &str) -> Option<PathBuf> {
        let (top, inner) = match dotted.strip_prefix(PACKAGE) {
            Some(rest) => (self.root.join(l7r_text::map_data::DIR), rest),
            None => (self.root.to_owned(), dotted),
        };
        let p = inner
            .split('.')
            .filter(|s| !s.is_empty())
            .fold(top, |p, part| p.join(part));
        let py = p.with_extension("py");
        if py.is_file() {
            return Some(py);
        }
        let init = p.join("__init__.py");
        init.is_file().then_some(init)
    }

    // A module's imports from `l7r`. They are taken in the walk's order, a later binding of a name winning, as it does in Python.
    fn imports(&self, path: &Path, tree: &Module) -> Imports {
        let rel = path.strip_prefix(self.root).unwrap_or(path);
        let (package, inner) = match rel.strip_prefix(l7r_text::map_data::DIR) {
            Ok(inner) => (PACKAGE, inner),
            Err(_) => ("", rel),
        };
        let folders = inner.parent().into_iter().flat_map(Path::iter);
        let pkg: Vec<String> = package
            .split('.')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .chain(folders.map(|c| c.to_string_lossy().into_owned()))
            .collect();
        let (mut names, mut mods) = (HashMap::new(), HashMap::new());
        for n in pyast::walk(tree) {
            match &n.what {
                What::From(module, level, aliases) => {
                    let base = if *level == 0 {
                        String::new()
                    } else {
                        let len = isize::try_from(pkg.len()).unwrap_or(0);
                        let end = len - isize::try_from(*level).unwrap_or(0) + 1;
                        let end = usize::try_from(if end < 0 {
                            (len + end).max(0)
                        } else {
                            end.min(len)
                        })
                        .unwrap_or(0);
                        pkg[..end].join(".")
                    };
                    let module = [base.as_str(), module.as_str()]
                        .iter()
                        .filter(|x| !x.is_empty())
                        .copied()
                        .collect::<Vec<_>>()
                        .join(".");
                    for (name, asname) in aliases {
                        let bound = asname.clone().unwrap_or_else(|| name.clone());
                        let whole = format!("{module}.{name}");
                        if whole.starts_with("l7r.") && self.module_file(&whole).is_some() {
                            mods.insert(bound, whole); // a module imported by name (`from . import water`)
                        } else if module.starts_with("l7r.") {
                            names.insert(bound, (module.clone(), name.clone()));
                        }
                    }
                }
                What::Import(aliases) => {
                    for (name, asname) in
                        aliases.iter().filter(|(name, _)| name.starts_with("l7r."))
                    {
                        mods.insert(asname.clone().unwrap_or_else(|| name.clone()), name.clone());
                    }
                }
                _ => {}
            }
        }
        (names, mods)
    }

    // The file defining `name` imported from `module`: the module itself, the module it re-exports the name from (followed),
    // or, for a package, the submodule that defines it.
    fn definer(&mut self, module: &str, name: &str, seen: &BTreeSet<String>) -> R<Option<PathBuf>> {
        let Some(f) = self.module_file(module) else {
            return Ok(None);
        };
        if seen.contains(module) {
            return Ok(None);
        }
        let parsed = self.parse(&f)?;
        if parsed.defined.contains(name) {
            return Ok(Some(f));
        }
        let mut deeper = seen.clone();
        deeper.insert(module.to_owned());
        let (names, _) = self.imports(&f, &parsed.tree);
        if let Some((m, n)) = names.get(name) {
            // `from .law_water import crossing_points`
            if let Some(q) = self.definer(m, n, &deeper)? {
                return Ok(Some(q));
            }
        }
        if f.file_name().is_some_and(|n| n == "__init__.py") {
            for q in rglob(f.parent().unwrap_or(self.root), ".py")
                .into_iter()
                .filter(|q| *q != f)
            {
                let rel = q.strip_prefix(self.root).unwrap_or(&q).with_extension("");
                let sub = rel
                    .iter()
                    .map(|c| c.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join(".");
                let sub = sub.strip_suffix(".__init__").unwrap_or(&sub).to_owned();
                // a submodule's own, or its re-export
                if let Some(found) = self.definer(&sub, name, &deeper)? {
                    return Ok(Some(found));
                }
            }
        }
        Ok(None)
    }

    // The modules defining what the stage's own code calls, and each called name whose definition cannot be found. A call counts where it
    // is of a function imported from `l7r`, of a module's function through the module, or of a Settlement method on `self` or `s` that
    // the calling file does not define. The names not found are reported because a bundle that silently lacks called code costs a wasted
    // audit.
    pub(super) fn called_files(&mut self, seeds: &[PathBuf]) -> R<(Vec<PathBuf>, Vec<String>)> {
        let settlement = self.root.join(l7r_text::map_data_path!("settlement"));
        let mut mixins: Vec<(PathBuf, std::rc::Rc<Parsed>)> = Vec::new();
        if settlement.is_dir() {
            for q in rglob(&settlement, ".py") {
                let parsed = self.parse(&q)?;
                mixins.push((q, parsed));
            }
        }
        let (mut found, mut missing): (Vec<PathBuf>, BTreeSet<String>) =
            (Vec::new(), BTreeSet::new());
        for p in seeds {
            let parsed = self.parse(p)?;
            let (names, mods) = self.imports(p, &parsed.tree);
            let rel = p
                .strip_prefix(self.root)
                .unwrap_or(p)
                .to_string_lossy()
                .into_owned();
            for n in pyast::walk(&parsed.tree) {
                let What::Call(callee) = &n.what else {
                    continue;
                };
                let (hit, what) = match callee {
                    Callee::Name(id) if names.contains_key(id) => {
                        let (m, name) = &names[id];
                        (
                            vec![self.definer(m, name, &BTreeSet::new())?],
                            format!("{name} (from {m}, called in {rel})"),
                        )
                    }
                    Callee::Attr(base, attr) if mods.contains_key(base) => {
                        let m = &mods[base];
                        (
                            vec![self.definer(m, attr, &BTreeSet::new())?],
                            format!("{m}.{attr} (called in {rel})"),
                        )
                    }
                    // a name not found here is not reported: it may be a dict's or a list's own method
                    Callee::Attr(base, attr)
                        if (base == "self" || base == "s") && !parsed.defined.contains(attr) =>
                    {
                        (
                            mixins
                                .iter()
                                .filter(|(_, d)| d.defined.contains(attr))
                                .map(|(q, _)| Some(q.clone()))
                                .collect(),
                            String::new(),
                        )
                    }
                    _ => continue,
                };
                for q in hit {
                    match q {
                        None => {
                            missing.insert(what.clone());
                        }
                        Some(q) if !found.contains(&q) && !seeds.contains(&q) => found.push(q),
                        Some(_) => {}
                    }
                }
            }
        }
        Ok((found, missing.into_iter().collect()))
    }

    // Today's names, and the names a derivation may use all the same. Today's are every module, package, function, method and class
    // defined under `map-data/`, and each name of more than two letters bound at a module's or a class's level; a local variable is not one.
    // Allowed are each knob's name and forms, each stage's name, and each key of the pool's hamlet manifests, their nested records' keys
    // too.
    fn code_names(&mut self) -> R<(HashSet<String>, HashSet<String>)> {
        let (mut defined_names, mut allowed) = (HashSet::new(), HashSet::new());
        for f in rglob(&self.root.join(l7r_text::map_data::DIR), ".py") {
            let src = read(&f)?;
            let stem = f
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let parent = f
                .parent()
                .and_then(Path::file_name)
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            defined_names.extend([stem, parent].into_iter().filter(|n| n != "__init__"));
            for c in KNOB.captures_iter(&src).map_while(Result::ok) {
                allowed.insert(c.get(1).map_or("", |m| m.as_str()).to_owned());
                let forms = c.get(2).map_or("", |m| m.as_str());
                allowed.extend(
                    QUOTED
                        .captures_iter(forms)
                        .map_while(Result::ok)
                        .filter_map(|q| q.get(1).map(|m| m.as_str().to_owned())),
                );
            }
            let Ok(tree) = pyast::parse(&src) else {
                continue;
            };
            defined_names.extend(defined(&tree));
            defined_names.extend(
                pyast::scope_names(&tree)
                    .into_iter()
                    .filter(|n| n.chars().count() > 2),
            );
        }
        // the stages are what is budgeted, so a derivation has to be able to name them
        let budgets =
            l7r_text::settings_dir::at(&self.root, "rust/gate/crates/trials/work-budget.json");
        if budgets.is_file() {
            let table: Value = super::loads(&read(&budgets)?)
                .map_err(|e| format!("{}: {e}", budgets.display()))?;
            let Value::Object(top) = table else {
                return Err("AttributeError: the budget table has no .get".to_owned());
            };
            match top.get("stages") {
                None => {}
                Some(Value::Object(stages)) => allowed.extend(stages.keys().cloned()),
                Some(Value::Array(items)) if items.iter().all(Value::is_string) => {
                    allowed.extend(items.iter().filter_map(|v| v.as_str().map(str::to_owned)));
                }
                Some(Value::String(s)) => allowed.extend(s.chars().map(String::from)),
                Some(_) => {
                    return Err("TypeError: the budget table's stages are no names".to_owned())
                }
            }
        }
        for dir in glob(&self.root.join("pool").join("hamlets"), "", "") {
            for f in glob(&dir, "", ".json") {
                // a manifest that cannot be read is an error; one that is not UTF-8 or not JSON is passed over
                let bytes = std::fs::read(&f).map_err(|e| format!("{}: {e}", f.display()))?;
                if let Some(v) = String::from_utf8(bytes)
                    .ok()
                    .and_then(|t| super::loads(&t).ok())
                {
                    keys(&v, &mut allowed);
                }
            }
        }
        Ok((defined_names, allowed))
    }

    // The rebuild starts from the research and not from the old code, so a derivation that names a module, function, method, class or
    // module- or class-level name of today's code is refused: with the names comes today's design. A knob's name or form, a stage's name
    // and a manifest's key are allowed. Where a figure is found only in today's code, the derivation treats it as a knob and gives it a
    // name of its own. Only a name shaped as code counts ([`code_shaped`]).
    pub(super) fn code_name_problems(&mut self, text: &str) -> R<Vec<String>> {
        let (defined_names, allowed) = self.code_names()?;
        let mut names = BTreeSet::new();
        for c in IDENT.captures_iter(text).map_while(Result::ok) {
            let r = c.get(1).or_else(|| c.get(2)).map_or("", |m| m.as_str());
            // a document beside the derivation (`placer.py.txt`) is not a name of the code
            if matches(&DOCUMENT, r) {
                continue;
            }
            names.extend(code_shaped(self.root, r));
        }
        let found: Vec<&String> = names
            .iter()
            .filter(|n| defined_names.contains(*n) && !allowed.contains(*n))
            .collect();
        if found.is_empty() {
            return Ok(vec![]);
        }
        let shown: Vec<&str> = found.iter().take(12).map(|s| s.as_str()).collect();
        Ok(vec![format!(
            "today's code's names ({}): {}{} - write the contract from the research and the reference manifests in your own words, a figure only the code holds as a knob you name (FR-015)",
            found.len(),
            shown.join(", "),
            if found.len() > 12 { " ..." } else { "" }
        )])
    }
}

// The names in a matched reference that a derivation could only have learned from the code. Of a `.`, `::` or `/` path into the code
// (`Shape.area`, `crate::labels::placer`, `labels/placer`) that is every name. Of a lone name, or of a path into the rest of the
// repository (`research/questions/`: its first directory is one of the tree's, `map-data/` aside), it is only the names shaped as code, with
// an underscore or a capital (`leader_score`, `ObstacleIndex`, `Placer`). A lone lowercase word is English before it is code, and
// counting it would refuse derivations written in plain words, since the code defines names like `write` too.
fn code_shaped(root: &Path, r: &str) -> Vec<String> {
    let parts: Vec<&str> = r
        .split("::")
        .flat_map(|p| p.split(['.', '/']))
        .filter(|w| !w.is_empty())
        .collect();
    let repository = r.contains('/')
        && parts
            .first()
            .is_some_and(|top| *top != l7r_text::map_data::DIR && root.join(top).is_dir());
    let into_code = parts.len() > 1 && !repository;
    parts
        .into_iter()
        .filter(|w| into_code || w.contains('_') || w.chars().any(char::is_uppercase))
        .map(str::to_owned)
        .collect()
}

// Every key of a manifest's mappings, nested ones too; of a list only the first fifty items are read.
fn keys(v: &Value, into: &mut HashSet<String>) {
    match v {
        Value::Object(m) => {
            into.extend(m.keys().cloned());
            for w in m.values() {
                keys(w, into);
            }
        }
        Value::Array(items) => {
            for w in items.iter().take(50) {
                keys(w, into);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
