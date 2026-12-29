// Reserve the next glossary, registry-entry, question or uncited prefix under a host-wide lock: `karo-gate record reserve` (`make
// reserve`), and [`reserve`] in process for the glossary terms of `apply-edits` and the `uncited` crate's entries.
//
// The next prefix is read under the lock, from the highest one held anywhere: by the main checkout (the "mirror" here), by any
// tree under its `.worktrees/`, or by the ledger `.tooling/prefixes.jsonl`. Every tree shares that one ledger and one lock. The
// reservation is the file itself, a stub written before the lock is released.
//
// A write session that has reserved as many registry keys as its cap (`L7R_KEY_CAP`) is refused another unless `KEY_CAP_OK` gives
// a reason.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::number_ranges;
use karo_maps_record::consulted;
use karo_os::tooling_home;
use karo_text::py_text::{fmt_g, repr, strip};
use karo_text::pyjson::{dumps, py_str};
use l7r_gate_pages::escape_log::{escape, Env};
use l7r_gate_research::record::source_tags::{load_vocabulary, parse};
use l7r_gate_research::resolve;
use serde_json::{json, Value};

// Each kind's directory under the clone, the kinds in alphabetical order. The glossary's and the registry's files may be in number folders.
pub const DIRS: [(&str, &str); 4] = [
    ("glossary", "map-data/interactive/assets/glossary"),
    ("question", "research/questions"),
    ("registry", "research/sources/010-works-cited"),
    ("uncited", "research/sources/040-uncited-works"),
];
pub const LEDGER: &str = "prefixes.jsonl";
// A registry stub's tags marker before its tags are given.
pub const TAGS_PLACEHOLDER: &str = "<!-- tags: period=<period>; region=<region>; kind=<kind> -->";

static NUMBERED: LazyLock<Regex> = LazyLock::new(|| l7r_gate_research::pyre::py(r"^(\d+)-"));

// Why a reservation did not happen: the tool's own refusal (`reserve: ...`, exit 2), or an error as its kind and its words (exit
// 1).
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Refusal(String),
    Raised(String, String),
}

fn raised(kind: &str, message: String) -> Refused {
    Refused::Raised(kind.to_owned(), message)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a `map_err` adapter, named so each call stays one line"
)]
fn os_error(e: std::io::Error) -> Refused {
    raised("OSError", e.to_string())
}

fn from_fault(f: karo_maps_record::blocked::Fault) -> Refused {
    raised(f.kind, f.message)
}

fn dir_of(kind: &str) -> &'static str {
    DIRS.iter().find(|(k, _)| *k == kind).map_or("", |(_, d)| d)
}

// The kinds that share one number sequence and one key space with `kind`, itself among them.
fn kinds(kind: &str) -> Vec<&str> {
    if matches!(kind, "registry" | "uncited") {
        vec!["registry", "uncited"]
    } else {
        vec![kind]
    }
}

// The file name after the prefix.
#[must_use]
pub fn name_for(kind: &str, key: &str) -> String {
    let base = if kind == "glossary" {
        key.replace('%', "%25").replace('/', "%2F")
    } else {
        key.to_owned()
    };
    format!(
        "{base}{}",
        if kind == "glossary" { ".json" } else { ".html" }
    )
}

// The number some decimal digits write, in any script's digits, since `NUMBERED` takes them all.
fn int_of(digits: &str) -> u64 {
    digits.chars().fold(0u64, |n, c| {
        n.saturating_mul(10)
            .saturating_add(u64::from(l7r_gate_research::digit_value(c).unwrap_or(0)))
    })
}

fn names(d: &Path) -> Vec<(PathBuf, String)> {
    std::fs::read_dir(d)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| (e.path(), e.file_name().to_string_lossy().into_owned()))
        .collect()
}

// [`names`], its number folders' files in place of the folders.
fn numbered(d: &Path) -> Vec<(PathBuf, String)> {
    number_ranges::listed(d)
        .into_iter()
        .map(|p| {
            let name = number_ranges::name_of(&p);
            (p, name)
        })
        .collect()
}

// Every tree under the mirror's `.worktrees/`, sorted.
fn trees(mirror: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = names(&mirror.join(karo_text::layout::WORKTREES))
        .into_iter()
        .map(|(p, _)| p)
        .collect();
    all.sort();
    all
}

// The files in `d` that hold exactly this key: a prefix, a hyphen, then the key's own file name.
#[must_use]
pub fn holding(d: &Path, kind: &str, key: &str) -> Vec<PathBuf> {
    let name = name_for(kind, key);
    numbered(d)
        .into_iter()
        .filter(|(_, n)| {
            n.strip_suffix(&format!("-{name}")).is_some_and(|head| {
                !head.is_empty()
                    && head
                        .chars()
                        .all(|c| l7r_gate_research::digit_value(c).is_some())
            })
        })
        .map(|(p, _)| p)
        .collect()
}

fn prefixes_in(d: &Path) -> Vec<u64> {
    numbered(d)
        .into_iter()
        .filter_map(|(_, n)| NUMBERED.captures(&n).ok().flatten().map(|c| int_of(&c[1])))
        .collect()
}

// The ledger's rows that parse; one that is no mapping is an error.
fn ledger_rows(mirror: &Path) -> Result<Vec<serde_json::Map<String, Value>>, Refused> {
    let path = tooling_home::path(mirror, LEDGER);
    let rows = consulted::read_lines(&path).map_err(from_fault)?;
    rows.into_iter()
        .map(|r| match r {
            Value::Object(m) => Ok(m),
            other => Err(raised(
                "AttributeError",
                format!(
                    "'{}' object has no attribute 'get'",
                    karo_maps_record::blocked::type_name(&other)
                ),
            )),
        })
        .collect()
}

// A row's prefix as a whole number, `default` where it has none.
fn prefix_of(row: &serde_json::Map<String, Value>, default: i64) -> Result<i64, Refused> {
    match row.get("prefix") {
        None => Ok(default),
        // a float is cut to its whole part; a JSON number is always one or the other
        #[expect(
            clippy::cast_possible_truncation,
            reason = "int() of a float is its truncation"
        )]
        Some(Value::Number(n)) => Ok(n
            .as_i64()
            .unwrap_or_else(|| n.as_f64().unwrap_or(0.0).trunc() as i64)),
        Some(Value::Bool(b)) => Ok(i64::from(*b)),
        Some(Value::String(s)) => strip(s).parse().map_err(|_| {
            raised(
                "ValueError",
                format!("invalid literal for int() with base 10: {}", repr(s)),
            )
        }),
        Some(other) => Err(raised(
            "TypeError",
            format!(
                "int() argument must be a string, a bytes-like object or a real number, not '{}'",
                karo_maps_record::blocked::type_name(other)
            ),
        )),
    }
}

// The highest prefix of the kind's sequence anywhere it is held.
fn highest(kind: &str, root: &Path, mirror: &Path) -> Result<i64, Refused> {
    let ks = kinds(kind);
    let mut held: Vec<i64> = Vec::new();
    for k in &ks {
        held.extend(
            prefixes_in(&mirror.join(dir_of(k)))
                .into_iter()
                .chain(prefixes_in(&root.join(dir_of(k))))
                .map(|p| i64::try_from(p).unwrap_or(i64::MAX)),
        );
    }
    for c in trees(mirror) {
        for k in &ks {
            held.extend(
                prefixes_in(&c.join(dir_of(k)))
                    .into_iter()
                    .map(|p| i64::try_from(p).unwrap_or(i64::MAX)),
            );
        }
    }
    for row in ledger_rows(mirror)? {
        if row
            .get("kind")
            .and_then(Value::as_str)
            .is_some_and(|k| ks.contains(&k))
        {
            held.push(prefix_of(&row, 0)?);
        }
    }
    Ok(held.into_iter().max().unwrap_or(0))
}

// Where another clone or tree already holds this key, else "".
fn held_elsewhere(kind: &str, key: &str, root: &Path, mirror: &Path) -> Result<String, Refused> {
    let ks = kinds(kind);
    let me = resolve(root);
    let cwd = std::env::current_dir().unwrap_or_default();
    for row in ledger_rows(mirror)? {
        let mine = row
            .get("kind")
            .and_then(Value::as_str)
            .is_some_and(|k| ks.contains(&k));
        let clone = row.get("clone").map(py_str).unwrap_or_default();
        if mine
            && row.get("key").and_then(Value::as_str) == Some(key)
            && resolve(&cwd.join(&clone)) != me
            // A clone whose directory is gone holds nothing: its row stays in the ledger, and would otherwise refuse
            // the key forever.
            && cwd.join(&clone).is_dir()
        {
            let f = |k: &str| row.get(k).map_or_else(|| "None".to_owned(), py_str);
            return Ok(format!(
                "{} (reserved {}, {})",
                f("clone"),
                f("prefix"),
                f("utc")
            ));
        }
    }
    for c in trees(mirror) {
        if resolve(&c) != me
            && ks
                .iter()
                .any(|k| !holding(&c.join(dir_of(k)), k, key).is_empty())
        {
            return Ok(c.to_string_lossy().into_owned());
        }
    }
    Ok(String::new())
}

// A write session's registry key past its cap is refused, unless `KEY_CAP_OK` gives a reason.
fn check_key_cap(kind: &str, key: &str, mirror: &Path, ask: &Ask<'_>) -> Result<(), Refused> {
    let var = ask.var;
    let (session, cap) = (var("KARO_PAGE_SESSION"), var("L7R_KEY_CAP"));
    if kind != "registry"
        || session.is_empty()
        || cap.is_empty()
        || !cap.chars().all(|c| c.is_ascii_digit())
    {
        return Ok(());
    }
    let mut n = 0;
    for row in ledger_rows(mirror)? {
        n += usize::from(
            row.get("kind").and_then(Value::as_str) == Some("registry")
                && row.get("session").and_then(Value::as_str) == Some(session.as_str()),
        );
    }
    if n < cap.parse().unwrap_or(usize::MAX) {
        return Ok(());
    }
    let context = json!({"key": key, "session": session, "reserved": n});
    let lookup = |k: &str| Some(var(k)).filter(|v| !v.is_empty());
    let env = Env {
        var: &lookup,
        cwd: std::env::current_dir().unwrap_or_default(),
        command: ask.command.clone(),
    };
    // ESCAPE RECORDED HERE: KEY_CAP_OK
    match escape("KEY_CAP_OK", "reserve", "key-cap", Some(&context), &env) {
        Ok(true) => return Ok(()),
        Ok(false) => {}
        Err(why) => return Err(Refused::Refusal(why)),
    }
    let cont = Some(var("L7R_CONTINUE"))
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "$L7R_CONTINUE".to_owned());
    Err(Refused::Refusal(format!(
        "this write session has reserved {n} new registry keys, its cap (feature 274: a write session takes at most {cap}; its cost grows with its length). Do not reserve {}. Finish the question in hand with the keys you have; then write the items you have not reached to {cont} as a brief of the same shape - the same header, a `## Your items` list of just those items, the same handoff path - commit, and stop. The runner starts that brief next, in a fresh session. For a deliberate larger load: KEY_CAP_OK='<reason>'",
        repr(key)
    )))
}

// The marker for `TAGS=`, checked against the clone's `source-tags.json`.
fn tags_marker(tags: &str, root: &Path) -> Result<String, Refused> {
    let checked = load_vocabulary(&root.join("research"))
        .and_then(|v| parse(&format!("<!-- tags: {tags} -->"), "TAGS", &v));
    match checked {
        // the marker is the one this builds, so a parse always finds it
        Ok(t) => Ok(t.map(|t| t.marker()).unwrap_or_default()),
        // tags the vocabulary does not allow are the caller's to mend, a refusal; any other failure, as of a vocabulary
        // that is not UTF-8, is an error
        Err(e) => Err(if e.kind == "SourceTagError" {
            Refused::Refusal(e.message)
        } else {
            raised(e.kind, e.message)
        }),
    }
}

// A registry entry's opening, naming its pointer, its tags marker last.
#[must_use]
pub fn registry_stub(key: &str, url: &str, marker: &str) -> String {
    let pointer = if url.is_empty() {
        String::new()
    } else {
        format!("<p>({url})</p>\n")
    };
    format!("<h3 id=\"{key}\"><code>{key}</code></h3>\n{pointer}{marker}\n")
}

// A new question's page. The build refuses its tags marker until it is filled in.
#[must_use]
pub fn question_stub(key: &str) -> String {
    format!("<h2 id=\"{key}\">TITLE</h2>\n<!-- tags: subject=<subject>; setting=<setting>; level=<level> -->\n<p></p>\n")
}

// A reservation's request.
pub struct Ask<'a> {
    pub kind: &'a str,
    pub key: &'a str,
    pub root: &'a Path,
    pub mirror: Option<&'a Path>,
    pub stub: Option<String>,
    pub timeout: f64,
    pub url: &'a str,
    pub tags: &'a str,
    // The caller's command line, for the key cap's escape entry.
    pub command: String,
    // The environment the key cap reads (`KARO_PAGE_SESSION`, `L7R_KEY_CAP`, `L7R_CONTINUE`, `KEY_CAP_OK`): the process's, or a test's.
    pub var: &'a dyn Fn(&str) -> String,
}

// The new file's path, its prefix reserved and a stub written before the lock is released.
//
// # Errors
// A refusal (`Refused::Refusal`), or any other failure (`Refused::Raised`).
pub fn reserve(ask: &Ask<'_>) -> Result<PathBuf, Refused> {
    let (kind, key, root) = (ask.kind, ask.key, ask.root);
    if !DIRS.iter().any(|(k, _)| *k == kind) {
        return Err(Refused::Refusal(
            "KIND must be one of ['glossary', 'question', 'registry', 'uncited']".to_owned(),
        ));
    }
    let entry = matches!(kind, "registry" | "uncited");
    if !ask.url.is_empty() && !entry {
        return Err(Refused::Refusal(
            "URL= names a registry entry's source - it is for KIND=registry or KIND=uncited only"
                .to_owned(),
        ));
    }
    if !ask.tags.is_empty() && !entry {
        return Err(Refused::Refusal("TAGS= are a registry entry's source tags - they are for KIND=registry or KIND=uncited only".to_owned()));
    }
    let mut stub = ask.stub.clone();
    if entry && stub.is_none() {
        let marker = if ask.tags.is_empty() {
            TAGS_PLACEHOLDER.to_owned()
        } else {
            tags_marker(ask.tags, root)?
        };
        stub = Some(registry_stub(key, ask.url, &marker));
    }
    if strip(key).is_empty() {
        return Err(Refused::Refusal(
            "KEY is required - the glossary term, the registry key, or the question's heading id"
                .to_owned(),
        ));
    }
    let mirror = ask.mirror.map_or_else(
        || karo_gate_core::record::repo::mirror_of(root),
        Path::to_path_buf,
    );
    let existing: Vec<PathBuf> = kinds(kind)
        .iter()
        .flat_map(|k| holding(&root.join(dir_of(k)), k, key))
        .collect();
    if let Some(first) = existing.first() {
        let shown = first
            .strip_prefix(root)
            .unwrap_or(first)
            .to_string_lossy()
            .into_owned();
        return Err(Refused::Refusal(format!(
            "{shown} already holds {} - edit it rather than reserving another",
            repr(key)
        )));
    }
    let lock = tooling_home::path(&mirror, "prefixes.lock");
    let held = karo_os::tool::flock_within(&lock, ask.timeout).map_err(os_error)?;
    let Some(held) = held else {
        let at = lock.display();
        return Err(Refused::Refusal(format!(
            "could not take the prefix lock within {}s: {at} is held (fuser {at})",
            fmt_g(ask.timeout)
        )));
    };
    let elsewhere = held_elsewhere(kind, key, root, &mirror)?;
    if !elsewhere.is_empty() {
        return Err(Refused::Refusal(format!("{} is already being defined in {elsewhere} - one home per {kind} key; pull that work in and edit it there", repr(key))));
    }
    check_key_cap(kind, key, &mirror, ask)?;
    let step = if kind == "question" { 1 } else { 10 };
    let prefix = (highest(kind, root, &mirror)?.div_euclid(step) + 1) * step;
    let d = root.join(dir_of(kind));
    let name = format!("{prefix:04}-{}", name_for(kind, key));
    let path = if matches!(kind, "glossary" | "registry") {
        number_ranges::new_file(&d, &name)
    } else {
        d.join(name)
    };
    let stub = stub.unwrap_or_else(|| match kind {
        "question" => question_stub(key),
        _ => {
            dumps(
                &json!({"term": key, "def": "", "variants": [key]}),
                Some(1),
                false,
            ) + "\n"
        }
    });
    std::fs::create_dir_all(path.parent().unwrap_or(&d)).map_err(os_error)?;
    std::fs::write(&path, stub).map_err(os_error)?;
    let row = json!({"kind": kind, "key": key, "prefix": prefix, "clone": root.to_string_lossy(), "session": (ask.var)("KARO_PAGE_SESSION"), "utc": consulted::now()});
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(tooling_home::path(&mirror, LEDGER))
        .and_then(|mut f| f.write_all((dumps(&row, None, false) + "\n").as_bytes()))
        .map_err(os_error)?;
    drop(held);
    if !ask.url.is_empty() && kind == "registry" {
        let ctx = consulted::context(root).map_err(from_fault)?;
        let line = consulted::line(&ctx, ask.url, &format!("cited:{key}"), &[]);
        let record_dir = karo_gate_core::record::repo::tree_of(root).join("research");
        consulted::append(&consulted::home(root), &[line], &record_dir).map_err(from_fault)?;
    }
    Ok(path)
}

// Whether the ledger holds this prefix for this kind and, given a key, for this key.
//
// # Errors
// A ledger that cannot be read, or a row in it that is malformed.
pub fn reserved(
    kind: &str,
    prefix: i64,
    mirror: &Path,
    key: Option<&str>,
) -> Result<bool, Refused> {
    if !tooling_home::path(mirror, LEDGER).is_file() {
        return Ok(false);
    }
    for row in ledger_rows(mirror)? {
        if row.get("kind").and_then(Value::as_str) == Some(kind)
            && prefix_of(&row, -1)? == prefix
            && key.is_none_or(|k| row.get("key").and_then(Value::as_str) == Some(k))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

// The reservation the `uncited` crate's `install` makes: an uncited entry for `key`, its URL named, from the mirror of `root`.
// The archive's error carries one of a fixed set of kinds, so a kind outside the list below becomes a `RuntimeError` that names
// it in its words.
//
// # Errors
// The reservation's refusal, as the kind `Refusal`, or its failure.
pub fn reserve_uncited(key: &str, root: &Path, url: &str) -> l7r_gate_archive::Result<PathBuf> {
    let mirror = karo_gate_core::record::repo::mirror_of(root);
    let ask = Ask {
        kind: "uncited",
        key,
        root,
        mirror: Some(&mirror),
        stub: None,
        timeout: 30.0,
        url,
        tags: "",
        command: std::env::args().collect::<Vec<_>>().join(" "),
        var: &consulted::var,
    };
    reserve(&ask).map_err(|r| match r {
        Refused::Refusal(why) => l7r_gate_archive::Error::new("Refusal", why),
        Refused::Raised(kind, why) => {
            const BY_NAME: [&str; 12] = [
                "Blocked",
                "BlockedListError",
                "OSError",
                "TimeoutError",
                "ValueError",
                "KeyError",
                "FileNotFoundError",
                "PermissionError",
                "IndexError",
                "TypeError",
                "RuntimeError",
                "AttributeError",
            ];
            match BY_NAME.iter().find(|k| **k == kind) {
                Some(k) => l7r_gate_archive::Error::new(k, why),
                None => l7r_gate_archive::Error::new("RuntimeError", format!("{kind}: {why}")),
            }
        }
    })
}

// A source archived as it is cited, by the archive's `url` command on the new entry's URL. Its report goes to stderr, and its
// failure never blocks the reservation, since `make archive` can retry it.
pub fn archive_at_cite(root: &Path, url: &str, key: &str, err: &mut String) -> i32 {
    archive_at_cite_with(
        root,
        url,
        key,
        &l7r_gate_archive::cli::start_browser,
        &l7r_gate_archive::cli::production_store,
        err,
    )
}

// [`archive_at_cite`] with the browser `start` makes and the working copy `store` (a test's stand-ins).
pub fn archive_at_cite_with(
    root: &Path,
    url: &str,
    key: &str,
    start: &dyn Fn(&Path) -> l7r_gate_archive::Result<Box<dyn l7r_gate_archive::fetch::Client>>,
    store: &dyn Fn(&Path) -> l7r_gate_archive::store::Archive,
    err: &mut String,
) -> i32 {
    let code = match l7r_gate_archive::cli::archive_one(root, url, key, start, store, err) {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(err, "{e}");
            1
        }
    };
    if code != 0 {
        let _ = writeln!(err, "reserve: archiving {url} failed (exit {code}) - `make archive URL='{url}' KEY={key}` retries it");
    }
    code
}

// The prefix a file's name opens with.
#[must_use]
pub fn prefix_of_name(name: &str) -> Option<i64> {
    NUMBERED
        .captures(name)
        .ok()
        .flatten()
        .map(|c| i64::try_from(int_of(&c[1])).unwrap_or(i64::MAX))
}

// `karo-gate record reserve <kind> <key> [--root R] [--mirror M] [--url U] [--tags T] [--check PATH]` (`make reserve`): the new
// file's path on stdout; with `--check`, exit 0 where the ledger holds the path's prefix for this kind and key, and 1 where it
// does not.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> crate::Reply {
    cli_with(args, cwd, &archive_at_cite)
}

// [`cli`] with the archiving at citation handed in (a test's stand-in: the real one starts a browser).
#[must_use]
pub fn cli_with(
    args: &[String],
    cwd: &Path,
    archive: &dyn Fn(&Path, &str, &str, &mut String) -> i32,
) -> crate::Reply {
    use crate::record::args::{parse_with, Spec};
    let reply = |stdout: String, stderr: String, code: i32| crate::Reply {
        stdout,
        stderr,
        code,
    };
    let specs = [
        Spec::value("--root"),
        Spec::value("--mirror"),
        Spec::value("--url"),
        Spec::value("--tags"),
        Spec::value("--check"),
    ];
    let p = match parse_with(args, &specs, 2) {
        Ok(p) if p.positional.len() == 2 => p,
        Ok(_) => {
            return reply(
                String::new(),
                "reserve-prefix.py: error: the following arguments are required: kind, key
"
                .to_owned(),
                2,
            )
        }
        Err(e) => {
            return reply(
                String::new(),
                format!(
                    "reserve-prefix.py: error: {e}
"
                ),
                2,
            )
        }
    };
    let (kind, key) = (p.positional[0].as_str(), p.positional[1].as_str());
    if !DIRS.iter().any(|(k, _)| *k == kind) {
        return reply(
            String::new(),
            format!(
                "reserve-prefix.py: error: argument kind: invalid choice: {}
",
                repr(kind)
            ),
            2,
        );
    }
    let root = match p.text("--root", "") {
        "" => consulted::repo_root(Some(cwd)),
        r => resolve(&cwd.join(r)),
    };
    let mirror = match p.text("--mirror", "") {
        "" => karo_gate_core::record::repo::mirror_of(&root),
        m => resolve(&cwd.join(m)),
    };
    let check = p.text("--check", "");
    if !check.is_empty() {
        let name = Path::new(check)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let held = prefix_of_name(&name)
            .map(|n| reserved(kind, n, &mirror, Some(key).filter(|k| !k.is_empty())));
        return match held {
            Some(Err(Refused::Raised(k, m))) => reply(String::new(), format!("{k}: {m}\n"), 1),
            Some(Ok(true)) => reply(String::new(), String::new(), 0),
            _ => reply(String::new(), String::new(), 1),
        };
    }
    let (url, tags) = (p.text("--url", ""), p.text("--tags", ""));
    let command = std::env::args().collect::<Vec<_>>().join(" ");
    let ask = Ask {
        kind,
        key,
        root: &root,
        mirror: Some(&mirror),
        stub: None,
        timeout: 30.0,
        url,
        tags,
        command,
        var: &consulted::var,
    };
    match reserve(&ask) {
        Ok(path) => {
            let mut err = String::new();
            if !url.is_empty() && kind == "registry" {
                archive(&root, url, key, &mut err);
            }
            reply(format!("{}\n", path.display()), err, 0)
        }
        Err(Refused::Refusal(why)) => reply(String::new(), format!("reserve: {why}\n"), 2),
        Err(Refused::Raised(kind, why)) => reply(String::new(), format!("{kind}: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
