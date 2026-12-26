// A crate's kept result: what a check of a crate depends on, as one key - its sources, the crates it builds from, the workspace's
// manifests and what its tests declare they read - and, for the tests, a second key over the compiled test binaries, asked only when
// the first moved. A check whose key stands is not run again.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::sha256;
use serde_json::Value;

use super::{crates, own, re, run, rust_text, World};
pub(super) use l7r_gate_rustc_base::{
    blanked, declared_reads, library_tests_only, metadata_list, under, unit_tests_only,
};

pub(super) mod alone;
mod code;
mod forget;
pub(super) mod joined;
pub(super) mod outside;
pub(super) mod part;
pub(super) mod program;
mod reach;
mod readers;
mod run_key;
mod said;
pub(super) mod same_code;
pub(super) mod specs;
pub(super) mod stood;
mod test_files;
pub(super) mod twice;
use crate::Reply;
pub(super) use alone::Told;
pub(super) use forget::after_red;
pub(super) use reach::{changed_lines, own as own_reached};
#[cfg(test)]
pub(super) use readers::unnamed_readers;
pub(super) use readers::{
    declared_readers, fn_end, named as reads_the_tree, readers_refused, readers_said,
};
pub(super) use run_key::Covered;
use run_key::{keyed, run_key};
pub(super) use said::bare;
use stood::{keep_line, kept_lines, line_of, now, time_of};
pub(super) use test_files::test_only;

// What every crate's build reads beside its own sources: `.cargo/config.toml` holds its flags (the linker's among them), so a change to
// it runs every check again.
pub(super) const WORKSPACE: [&str; 7] = [
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    ".cargo/config.toml",
    "clippy.toml",
    "rust/clippy.toml",
    "rust-toolchain",
    "rust-toolchain.toml",
];

// What rustfmt reads beside a crate's own files: its configuration, wherever rustfmt finds it, though none need be there.
const RUSTFMT: [&str; 4] = [
    "rustfmt.toml",
    ".rustfmt.toml",
    "rust/rustfmt.toml",
    "rust/.rustfmt.toml",
];

// A name of the tree: `CARGO_MANIFEST_DIR`, or a call of the free `top()` or `toplevel()` - never a method of that name, `self.top()`,
// as a parser's stack has.
static TREE_READER: LazyLock<Regex> =
    LazyLock::new(|| re(r"CARGO_MANIFEST_DIR|(?<!\.)\btop(?:level)?\(\)"));

// What a check depends on: `Source` the crate, the crates it builds from and the workspace's manifests; `Tests` that and what its tests
// read of the tree at run time, as its manifest declares (`[package.metadata.l7r] reads`); `Own` the crate's own files, the workspace's
// manifests and rustfmt's configuration alone.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Reads {
    Source,
    Tests,
    Own,
}

// What each check that can be kept reads, none for a check that always runs. Without it an edit of one crate would run every other
// crate's checks again.
pub(super) fn kept_reads(cmd: &str) -> Option<Reads> {
    match cmd {
        "lint" | "dead" | "check" => Some(Reads::Source),
        "test" | "test-counters" | "cover" => Some(Reads::Tests),
        // a crate's formatting is its own files' alone, so an edit of a crate it builds from leaves it standing
        "format" => Some(Reads::Own),
        _ => None,
    }
}

// The crates whose own sources name the tree outside the crate (`CARGO_MANIFEST_DIR`, `top()`, `toplevel()`) and whose manifest
// declares nothing they read: a kept result keyed on their sources alone could stand over a tree their tests no longer pass on.
pub(super) fn undeclared(found: &[PathBuf]) -> Vec<&PathBuf> {
    found
        .iter()
        .filter(|m| {
            declared_reads(m).is_empty()
                && TREE_READER
                    .is_match(&rust_text(
                        &m.parent().unwrap_or(Path::new(".")).join("src"),
                    ))
                    .unwrap_or(false)
        })
        .collect()
}

fn hash_file(path: &Path) -> String {
    sha256::hex(&std::fs::read(path).unwrap_or_default())
}

pub(super) fn git_z(root: &Path, args: &[&str]) -> Vec<String> {
    let done = l7r_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args));
    let out = done.map(|o| o.stdout).unwrap_or_default();
    String::from_utf8_lossy(&out)
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

// `{path: content id}`: each file's git blob id - the index's for a tracked file, `git hash-object`'s where the work tree differs or
// git does not track it, empty for a file deleted from the work tree. The blob id gives one content one id whether it is edited, staged
// or committed; a plain hash of an edited file's bytes would differ from its id once committed and run its crate again.
pub(super) fn content_ids(root: &Path) -> BTreeMap<String, String> {
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    for record in git_z(root, &["ls-files", "-s", "-z"]) {
        if let Some((meta, path)) = record.split_once('\t') {
            ids.insert(
                path.to_owned(),
                meta.split_whitespace().nth(1).unwrap_or("").to_owned(),
            );
        }
    }
    let moved = l7r_base::untracked::moved(root);
    let (here, gone): (Vec<String>, Vec<String>) =
        moved.into_iter().partition(|p| root.join(p).is_file());
    for path in gone {
        ids.insert(path, String::new());
    }
    let blobs = blob_ids(root, &here);
    ids.extend(here.into_iter().zip(blobs));
    ids
}

// `git hash-object` of each path, one process for them all.
fn blob_ids(root: &Path, paths: &[String]) -> Vec<String> {
    if paths.is_empty() {
        return Vec::new();
    }
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(root)
        .args(["hash-object", "--stdin-paths"]);
    let done = l7r_os::spawn::fed(&mut git, paths.join("\n") + "\n");
    let out = done.map(|o| o.stdout).unwrap_or_default();
    String::from_utf8_lossy(&out)
        .lines()
        .map(str::to_owned)
        .collect()
}

pub(super) fn rel_dir(manifest: &Path, root: &Path) -> String {
    format!(
        "{}/",
        manifest
            .parent()
            .unwrap_or(root)
            .strip_prefix(root)
            .unwrap_or(Path::new(""))
            .display()
    )
}

// A path relative to `base`, as a manifest writes a path dependency.
pub(super) fn relative(to: &Path, base: &Path) -> String {
    let (a, b): (Vec<_>, Vec<_>) = (to.components().collect(), base.components().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let up = vec![".."; b.len() - same];
    let down: Vec<String> = a[same..]
        .iter()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    [up.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(), down]
        .concat()
        .join("/")
}

// The crates of `all` that `manifest` builds from by path, and those they build from: a dependency's dependency's edit changes this
// crate's build too.
pub(super) fn depended<'a>(root: &Path, manifest: &Path, all: &'a [PathBuf]) -> Vec<&'a PathBuf> {
    let mut found: Vec<&PathBuf> = Vec::new();
    let mut todo = vec![manifest.to_path_buf()];
    while let Some(at) = todo.pop() {
        let text = std::fs::read_to_string(&at).unwrap_or_default();
        let parent = at.parent().unwrap_or(root);
        for m in all {
            if m.as_path() != manifest
                && !found.contains(&m)
                && text.contains(&format!(
                    "\"{}\"",
                    relative(m.parent().unwrap_or(root), parent)
                ))
            {
                found.push(m);
                todo.push(m.clone());
            }
        }
    }
    found
}

// The crates of `all` that `manifest` itself names by path, its dev-dependencies' with them where `dev`.
pub(super) fn built_from(root: &Path, manifest: &Path, all: &[PathBuf], dev: bool) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let mut on = true;
    let named: String = text
        .lines()
        .filter(|l| {
            if l.starts_with('[') {
                on = dev || !l.contains("dev-dependencies");
            }
            on
        })
        .map(|l| format!("{l}\n"))
        .collect();
    let dir = manifest.parent().unwrap_or(root);
    all.iter()
        .filter(|m| m.as_path() != manifest)
        .filter(|m| {
            named.contains(&format!(
                "\"{}\"",
                relative(m.parent().unwrap_or(root), dir)
            ))
        })
        .cloned()
        .collect()
}

// What this check of this crate depends on, as one id: a change to any of it runs the check again (the tests' form; a run's adds the
// code ids, `verdict_key_with`).
#[cfg(test)]
pub(super) fn verdict_key(
    root: &Path,
    manifest: &Path,
    cmd: &str,
    reads: Reads,
    all: &[PathBuf],
    ids: &BTreeMap<String, String>,
    compiler: &str,
) -> String {
    verdict_key_with(root, manifest, cmd, reads, all, ids, compiler, None)
}

// A run's views of the Rust files: each one's code id and its interface id, the files each compiles in, and the files only their own
// crate's tests compile ([`test_only`]).
pub(super) type Views<'a> = (
    &'a BTreeMap<String, String>,
    &'a BTreeMap<String, String>,
    &'a Includes,
    &'a BTreeSet<String>,
);

// The files each Rust file compiles in (`include_str!`, `include_bytes!`, `include!`), as paths from the tree's root.
pub(super) type Includes = BTreeMap<String, Vec<String>>;

// A run's views as [`code_ids_kept`] gives them: each Rust file's code id and interface id, the files each compiles in, the files
// only their own crate's tests compile, and the files that name a lint that reads comments.
pub(super) type AllViews = (
    BTreeMap<String, String>,
    BTreeMap<String, String>,
    Includes,
    BTreeSet<String>,
    BTreeSet<String>,
);

// The checks a comment cannot change: clippy, the tests, coverage and a crate's compile alone (`reaching.rs`). rustfmt formats
// comments, and the dead check counts a word in one as a use, so they read the whole text.
const BY_CODE: [&str; 5] = ["lint", "test", "test-counters", "cover", "check"];

// `verdict_key`, each Rust file of a check in `BY_CODE` keyed by its code (`code`, its text without its plain comments) where it is
// given, and each manifest and cargo's configuration by what it says (`kept/said.rs`), but for a file the crate's tests declare they read, whose comments they may read.
#[expect(
    clippy::too_many_arguments,
    reason = "verdict_key's seven, and the code ids beside them"
)]
pub(super) fn verdict_key_with(
    root: &Path,
    manifest: &Path,
    cmd: &str,
    reads: Reads,
    all: &[PathBuf],
    ids: &BTreeMap<String, String>,
    compiler: &str,
    views: Option<Views>,
) -> String {
    let views = views.filter(|_| BY_CODE.contains(&cmd));
    // what the crate's tests declare they read: a test or coverage key's, never a lint's, which runs no test
    let declared = if reads == Reads::Tests {
        declared_reads(manifest)
    } else {
        Vec::new()
    };
    let own = rel_dir(manifest, root);
    let dirs: Vec<String> = all
        .iter()
        .map(|m| rel_dir(m, root))
        .chain(std::iter::once(own.clone()))
        .collect();
    let owner = |p: &str| {
        dirs.iter()
            .filter(|d| p.starts_with(d.as_str()))
            .max_by_key(|d| d.len())
            .cloned()
    };
    let mut hash: Vec<u8> = format!("{cmd}\n{compiler}\n").into_bytes();
    // WHAT THE LINT RUNS: its passes, so a pass changed in `lint.rs` moves the key; no other check's key moves
    if cmd == "lint" {
        hash.extend(super::lint::words(manifest).into_bytes());
    }
    for (path, id) in key_inputs(root, manifest, cmd, reads, all, ids, views) {
        let read = declared.iter().any(|d| under(path, d));
        // THE DEPENDENCIES' INTERFACE: a lint key reads a file of a crate this one builds from by its interface
        let theirs = cmd == "lint" && owner(path).is_some_and(|o| o != own);
        let view = views.map(|(code, interface, _, _)| if theirs { interface } else { code });
        let id = view
            .and_then(|v| v.get(path))
            .filter(|_| !read)
            .map_or(id, String::as_str);
        hash.extend(format!("{path} {id}\n").into_bytes());
    }
    sha256::hex(&hash)
}

// The files a check's key of a crate reads (the paths [`verdict_key_with`] hashes): the crate's inputs, the files its Rust files compile
// in for a test or coverage key, and for the dead check its whole family. [`Kept::reads_any`] asks it of a fix-up's files.
fn key_inputs<'a>(
    root: &Path,
    manifest: &Path,
    cmd: &str,
    reads: Reads,
    all: &[PathBuf],
    ids: &'a BTreeMap<String, String>,
    views: Option<Views<'a>>,
) -> Vec<(&'a str, &'a str)> {
    let mut keyed: Vec<(&str, &str)> = inputs(root, manifest, reads, all, ids);
    // A DEPENDENCY'S TEST FILES: never compiled into this crate, so out of its key
    if let Some((_, _, _, tests)) = views.filter(|v| reads != Reads::Own && !v.3.is_empty()) {
        test_files::drop_theirs(&mut keyed, (root, manifest, reads), all, tests);
    }
    // WHAT THE TESTS COMPILE IN: a file a crate's sources include may be another crate's (`guard` compiles in the record crate's HTML
    // entity table), outside every input above, and a kept test result would stand over a change of it. So a test or coverage key reads
    // every file its Rust files include.
    if let Some((_, _, includes, _)) = views.filter(|_| reads == Reads::Tests) {
        let extra: Vec<(&str, &str)> = keyed
            .iter()
            .filter_map(|(p, _)| includes.get(*p))
            .flatten()
            .map(|p| (p.as_str(), ids.get(p).map_or("", String::as_str)))
            .collect();
        keyed.extend(extra);
        keyed.sort_unstable();
        keyed.dedup();
    }
    // THE DEAD CHECK READS ITS WHOLE FAMILY: it counts a `pub fn`'s callers across every crate of the family (all of `rust/gate/`), so a
    // dependent crate that drops the last call makes a function dead with this crate's own inputs unmoved. Its key is every file of the
    // family, and of each family built on the crate (`dead.rs`).
    if cmd == "dead" {
        let fams: Vec<String> = super::dead::counted_dirs(root, manifest, all)
            .iter()
            .map(|d| relative(d, root))
            .collect();
        keyed.extend(
            ids.iter()
                .filter(|(p, _)| fams.iter().any(|f| Path::new(p.as_str()).starts_with(f)))
                .map(|(p, i)| (p.as_str(), i.as_str())),
        );
        keyed.sort_unstable();
        keyed.dedup();
    }
    keyed
}

// A lint that reads plain comments, configured: clippy's `SAFETY:` comment lints (of its restriction group, so off unless asked for)
// named in a manifest or a `clippy.toml`, or in a lint attribute of a Rust file.
static COMMENT_LINT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?m)^\s*(?:undocumented_unsafe_blocks|unnecessary_safety_comment)\s*=|(?:warn|deny|forbid|expect)\s*\([^)]*clippy::(?:undocumented_unsafe_blocks|unnecessary_safety_comment)",
    )
});

// Is a lint that reads plain comments configured in the tree? Of the Rust files only `named` are read, the ones whose kept view says they
// name such a lint: every Rust file read and searched here was over half of what a check read before its first build.
pub(super) fn comment_lints(
    root: &Path,
    ids: &BTreeMap<String, String>,
    named: &BTreeSet<String>,
) -> bool {
    ids.keys()
        .filter(|p| p.ends_with("Cargo.toml") || p.ends_with("clippy.toml") || named.contains(*p))
        .any(|p| {
            COMMENT_LINT
                .is_match(&std::fs::read_to_string(root.join(p)).unwrap_or_default())
                .unwrap_or(true)
        })
}

// COMMENT-INSENSITIVE KEYS: each Rust file's code id, its text without its plain comments (`code::code_text`), so a comment-only edit
// moves no lint, test or coverage key and runs none of the checks whose verdict it cannot change; and so for a comment of a manifest or
// of cargo's configuration (`kept/said.rs`). A run keeps the ids by content
// ([`code_ids_kept`]); this is the tests' form, with nothing kept.
#[cfg(test)]
pub(super) fn code_ids(root: &Path, ids: &BTreeMap<String, String>) -> AllViews {
    code_ids_kept(root, ids, None)
}

// THE VIEWS KEPT BY CONTENT: reading and hashing every tracked Rust file took most of a second of each `l7r-gate rust` call, more than
// all else it did before its check ran. A file's views are a function of its path and its content, which its blob id names, so they are
// kept in `cache` under `<path> <blob id>` and a run reads only the files whose content moved. The cache's first line is the hash of
// the code that computes a view (`code::stamp`), so a change to how a view is read starts it again and no other rebuild of the checks
// does; it holds only the tree's current files, and is replaced whole by a rename, so two checks running at once each leave a whole
// one.
pub(super) fn code_ids_kept(
    root: &Path,
    ids: &BTreeMap<String, String>,
    cache: Option<&Path>,
) -> AllViews {
    code_ids_kept_by(root, ids, cache, &code::stamp())
}

// `code_ids_kept`, its cache stamped `stamp`: a kept cache is read only where its first line is that stamp.
pub(super) fn code_ids_kept_by(
    root: &Path,
    ids: &BTreeMap<String, String>,
    cache: Option<&Path>,
    stamp: &str,
) -> AllViews {
    let text = cache
        .and_then(|c| std::fs::read_to_string(c).ok())
        .unwrap_or_default();
    let same = text.lines().next() == Some(stamp);
    let kept: BTreeMap<String, code::View> = if same {
        text.lines().skip(1).filter_map(code::View::parse).collect()
    } else {
        BTreeMap::new()
    };
    let mut now: BTreeMap<String, code::View> = BTreeMap::new();
    let mut lints = BTreeSet::new();
    let (mut code, mut interface, mut includes, mut modules) = (
        BTreeMap::new(),
        BTreeMap::new(),
        Includes::new(),
        BTreeMap::new(),
    );
    for (p, id) in ids
        .iter()
        .filter(|(p, id)| !id.is_empty() && crate::checks::has_ext(p, "rs"))
    {
        let at = format!("{p} {id}");
        let views = kept.get(&at).cloned().or_else(|| {
            let t = std::fs::read_to_string(root.join(p)).ok()?;
            Some(code::View::of(p, &t))
        });
        let Some(views) = views else { continue };
        code.insert(p.clone(), views.code().to_owned());
        interface.insert(p.clone(), views.interface().to_owned());
        if !views.includes().is_empty() {
            includes.insert(p.clone(), views.includes().to_vec());
        }
        if !views.modules().is_empty() {
            modules.insert(p.clone(), views.modules().to_vec());
        }
        if views.names_a_comment_lint() {
            lints.insert(p.clone());
        }
        now.insert(at, views);
    }
    // a manifest and cargo's configuration by what they say, for a dependent's lint as for the crate
    for p in ids
        .iter()
        .filter(|(p, id)| !id.is_empty() && said::read_so(p))
        .map(|(p, _)| p)
    {
        let text = std::fs::read_to_string(root.join(p)).ok();
        if let Some(id) = text.and_then(|t| said::id(&t)) {
            code.insert(p.clone(), id.clone());
            interface.insert(p.clone(), id);
        }
    }
    if let Some(c) = cache.filter(|_| !same || now != kept) {
        let body: String = now.iter().map(|(at, v)| v.line(at)).collect();
        let tmp = c.with_extension(format!("{}.tmp", std::process::id()));
        let _ = std::fs::create_dir_all(c.parent().unwrap_or(Path::new(".")));
        if std::fs::write(&tmp, format!("{stamp}\n{body}")).is_ok() {
            let _ = std::fs::rename(&tmp, c);
        }
    }
    let tests = test_only(&modules, ids);
    (code, interface, includes, tests, lints)
}

// The second key, asked only when the first moved: the crate's compiled test binaries and what its tests read at run time - every input
// but its Rust sources, which the binaries are, and all of what it declares. An edit that leaves the binaries as they were (a
// dependency's code the tests never reach) runs nothing, and the counting build shares the plain one's result where the binaries are
// the same, as for every crate with no feature of its own. The binaries come back too, in the order `cargo test` runs them, so a run
// that is owed runs them without asking cargo again (`side.rs`).
fn binary_key(
    world: &World,
    cmd: &str,
    manifest: &Path,
    kept: &Kept,
    told: &Told,
    passed: &mut bool,
) -> Option<(String, Option<String>, Vec<String>)> {
    let args = binary_args(cmd);
    let began = std::time::SystemTime::now();
    // in the lane it was told: a build of this crate alone takes the small lane, never a place in the wide queue
    let built = told.cargo(world, &args, manifest);
    // its JSON says whether cargo compiled anything (`phase::Compiled`)
    let count = super::phase::Compiled::of(&built);
    super::phase::wrote_compiled(world, "build", &[manifest], (began, built.code), &count);
    *passed = built.code == 0;
    if *passed {
        twice::say(world, cmd, manifest, &built.stdout);
    }
    let exes = executables(&built.stdout);
    let order = test_targets(&built.stdout);
    if built.code != 0 || exes.is_empty() {
        return None;
    }
    let exes: Vec<&Path> = exes.iter().map(Path::new).collect();
    // the key it passed WHOLE under, but for its declared reads: asked only of a crate naming its readers
    let own = (!declared_readers(manifest).is_empty())
        .then(|| readers::own_key(&world.root, manifest, kept, &exes));
    Some((
        run_key(&world.root, manifest, kept, "binary", &exes),
        own,
        order,
    ))
}

// The binary key's build: the crate's test build, its binaries named as JSON; the counting build's with every feature.
fn binary_args(cmd: &str) -> Vec<&'static str> {
    let mut args = vec!["test", "--no-run", "--message-format=json", "--quiet"];
    if cmd == "test-counters" {
        args.push("--all-features");
    }
    args
}

// The test binaries a `--message-format=json` build names, in the order `cargo test` runs them: the library's unit tests, then each
// binary's, then each integration test's, each kind by its target's name.
pub(super) fn test_targets(stdout: &str) -> Vec<String> {
    let mut found: Vec<(usize, String, String)> = stdout
        .lines()
        .filter(|l| l.starts_with('{'))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        // a test build's artifacts only: with an integration test, cargo's build names a binary target's plain executable too
        .filter(|v| v["profile"]["test"] != Value::Bool(false))
        .filter_map(|v| {
            let exe = v["executable"].as_str()?.to_owned();
            let kind = v["target"]["kind"][0].as_str().unwrap_or_default();
            let rank = ["lib", "bin", "test"]
                .iter()
                .position(|k| *k == kind)
                .unwrap_or(3);
            Some((
                rank,
                v["target"]["name"].as_str().unwrap_or_default().to_owned(),
                exe,
            ))
        })
        .collect();
    found.sort();
    found.dedup_by(|a, b| a.2 == b.2);
    found.into_iter().map(|(_, _, exe)| exe).collect()
}

// The executables a `--message-format=json` build names.
pub(super) fn executables(stdout: &str) -> BTreeSet<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with('{'))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v["executable"].as_str().map(str::to_owned))
        .collect()
}

// The `(path, content id)` pairs a check of this crate depends on.
fn inputs<'a>(
    root: &Path,
    manifest: &Path,
    reads: Reads,
    all: &[PathBuf],
    ids: &'a BTreeMap<String, String>,
) -> Vec<(&'a str, &'a str)> {
    let declared = if reads == Reads::Tests {
        declared_reads(manifest)
    } else {
        Vec::new()
    };
    let others = if reads == Reads::Own {
        Vec::new()
    } else {
        depended(root, manifest, all)
    };
    let mine: Vec<String> = std::iter::once(rel_dir(manifest, root))
        .chain(others.iter().map(|m| rel_dir(m, root)))
        .collect();
    let dirs: Vec<String> = all
        .iter()
        .map(|m| rel_dir(m, root))
        .chain(std::iter::once(rel_dir(manifest, root)))
        .collect();
    // a path belongs to the crate whose directory holds it most nearly: the gate's `crates/*` sit inside the binary's
    let owner = |p: &str| {
        dirs.iter()
            .filter(|d| p.starts_with(d.as_str()))
            .max_by_key(|d| d.len())
    };
    ids.iter()
        .filter(|(path, _)| {
            (owner(path).is_some_and(|o| mine.contains(o)) && !super::changed::notes(path))
                || WORKSPACE.contains(&path.as_str())
                || (reads == Reads::Own && RUSTFMT.contains(&path.as_str()))
                || declared.iter().any(|d| under(path, d))
        })
        .map(|(p, i)| (p.as_str(), i.as_str()))
        .collect()
}

// Where a crate's kept result for `cmd` lives: under the tree's own git directory `dir` (a worktree's, not the shared one), none outside
// a repository (`dir` empty). The directory is the one [`Kept::read`] asked git for, once a run: asked here, it would start a `git` for
// each crate and check.
pub(super) fn kept_path(dir: &str, cmd: &str, manifest: &Path) -> Option<PathBuf> {
    (!dir.is_empty()).then(|| {
        Path::new(&dir).join("rust-checks").join(format!(
            "{cmd}-{}",
            manifest
                .parent()
                .and_then(Path::file_name)
                .unwrap_or_default()
                .to_string_lossy()
        ))
    })
}

// What a kept check reads once a run: the tree's content ids, the compiler, and every crate (a named crate's key still follows the
// crates it builds from, which a named run does not list).
#[derive(Clone)]
pub(super) struct Kept {
    pub(super) reads: Reads,
    // The tree's own git directory (a worktree's, not the shared one), empty outside a repository: where its crates' kept results live.
    pub(super) git_dir: String,
    pub(super) ids: BTreeMap<String, String>,
    // Each Rust file's code id, and the id of what each manifest says (`kept/said.rs`), for the checks a comment cannot change.
    pub(super) code: BTreeMap<String, String>,
    // What the workspace's manifest and lock say beyond its own crates (`kept/outside.rs`), for the checks a comment cannot change.
    pub(super) outside: BTreeMap<&'static str, String>,
    // Each Rust file's interface id, what a dependent's lint reads of it.
    pub(super) interface: BTreeMap<String, String>,
    // The files each Rust file compiles in.
    pub(super) includes: Includes,
    // The files only their own crate's tests compile ([`test_only`]).
    pub(super) tests: BTreeSet<String>,
    // Is a lint that reads plain comments (the `SAFETY:` comment lints) configured anywhere? Then lint keys keep the whole text.
    pub(super) comment_lints: bool,
    pub(super) compiler: String,
    pub(super) all: Vec<PathBuf>,
}

impl Kept {
    pub(super) fn read(world: &World, cmd: &str, reads: Reads, found: &[PathBuf]) -> Self {
        let mut all = crates(&world.root, &[]);
        all.extend(
            found
                .iter()
                .filter(|m| !all.contains(m))
                .cloned()
                .collect::<Vec<_>>(),
        );
        let ids = content_ids(&world.root);
        let git_dir = crate::plan::git_line(&world.root, &["rev-parse", "--absolute-git-dir"]);
        // only the checks a comment cannot change read the views (`BY_CODE`): a format or dead key reads the whole text
        let by_code = BY_CODE.contains(&cmd);
        let (code, interface, includes, tests, lints) = if by_code {
            let cache =
                (!git_dir.is_empty()).then(|| Path::new(&git_dir).join("rust-checks/code-views"));
            code_ids_kept(&world.root, &ids, cache.as_deref())
        } else {
            (
                BTreeMap::new(),
                BTreeMap::new(),
                Includes::new(),
                BTreeSet::new(),
                BTreeSet::new(),
            )
        };
        let outside = outside::FILES
            .into_iter()
            .filter(|_| by_code)
            .filter_map(|p| {
                let text = std::fs::read_to_string(world.root.join(p)).ok()?;
                Some((p, outside::id(p, &text)?))
            })
            .collect();
        Kept {
            reads,
            outside,
            git_dir,
            comment_lints: by_code && comment_lints(&world.root, &ids, &lints),
            code,
            interface,
            includes,
            tests,
            ids,
            compiler: run(&world.cargo, &own(&["--version"]), &BTreeMap::new())
                .stdout
                .trim()
                .to_owned(),
            all,
        }
    }

    // Does `cmd`'s key of `manifest` read any of `files`? The kept key's own inputs ([`key_inputs`]), so a crate that builds on
    // one of theirs, or whose tests read one of them, reads them too.
    pub(super) fn reads_any(
        &self,
        root: &Path,
        cmd: &str,
        manifest: &Path,
        files: &BTreeSet<String>,
    ) -> bool {
        let views = Some((&self.code, &self.interface, &self.includes, &self.tests))
            .filter(|_| BY_CODE.contains(&cmd));
        key_inputs(root, manifest, cmd, self.reads, &self.all, &self.ids, views)
            .iter()
            .any(|(p, _)| files.contains(*p))
    }
}

// A crate's kept result for one check: where its keys live and the last eight green ones, this run's key, and for a test run the
// binary key and where the binaries that passed are kept (`test` and `test-counters` share them, so a binary either built once is green
// for both).
pub(super) struct Verdict {
    at: Option<PathBuf>,
    kept: Vec<String>,
    key: Option<String>,
    binary: Option<String>,
    passed_at: Option<PathBuf>,
    passed: Vec<String>,
    // The test binaries the binary key's build named, in `cargo test`'s order: none unless that build ran and named some.
    pub(super) exes: Vec<String>,
    // The binary key's build ran and passed: its `build` phase line is written and the test binaries are built, so a `cargo test`
    // after it - a build that named no binary - compiles nothing and is booked `test` alone.
    pub(super) built: bool,
    // What the binary key's build was told before it started (`kept/alone.rs`): the small lane where it compiles this crate alone.
    // `stepped`'s second asking of a red build runs in the same lane. A build nothing told is a wide one.
    pub(super) told: Told,
    // Where the key stands, when the green it stands on was kept (`kept/stood.rs`): none where its line names no time.
    pub(super) stood: Option<u64>,
    // Whether it stands on a filtered run's own green, or leaves its whole run to the coverage after it (`kept/part.rs`).
    part: bool,
    pub(super) left: bool,
    // Its binaries' key without the declared reads, for a crate naming its readers (`kept/readers.rs`).
    whole: readers::Whole,
    // The readers to run alone: the binaries passed whole and only the declared reads moved since. None runs the whole crate.
    pub(super) readers: Vec<String>,
    // What a green whole run writes of its programs, for promotion to run them unbuilt (`kept/program.rs`).
    program: program::Record,
}

impl Verdict {
    // The crate's kept result for `cmd`, and whether it stands: its key among the last green ones, or, for a test run, a binary that
    // already passed (its key then kept too). A fresh run (`L7R_RUST_FRESH`) stands on nothing, and still keeps what it finds green.
    pub(super) fn ask(
        world: &World,
        cmd: &str,
        manifest: &Path,
        inputs: Option<&Kept>,
    ) -> (Self, bool) {
        // what stands before any build (`kept/joined.rs`, which reads it of every crate before it joins their builds)
        let (mut verdict, stands) = Self::standing(world, cmd, manifest, inputs);
        let (None, Some(k)) = (stands, inputs) else {
            return (verdict, stands == Some(true));
        };
        verdict.told = Told::of(world, cmd, manifest, k, &binary_args(cmd));
        let named = binary_key(world, cmd, manifest, k, &verdict.told, &mut verdict.built);
        if let Some((binary, whole, exes)) = named {
            verdict.binary = Some(binary);
            verdict.program = (cmd == "test")
                .then(|| program::record(world, manifest, k, &exes))
                .flatten();
            verdict.exes = exes;
            (verdict.whole, verdict.readers) = readers::Whole::ask(&k.git_dir, manifest, whole);
        }
        verdict.passed_at = kept_path(&k.git_dir, "binary", manifest);
        verdict.passed = kept_lines(verdict.passed_at.as_deref());
        let passed = verdict
            .binary
            .as_deref()
            .and_then(|b| line_of(&verdict.passed, b));
        if let Some(line) = passed {
            // the key kept at the binary's own green, so a later stand on it names that run
            verdict.stood = time_of(line);
            let (at, kept) = (verdict.at.as_deref(), verdict.kept.clone());
            keep_line(at, kept, verdict.key.clone(), verdict.stood);
            program::keep(verdict.program.take());
            return (verdict, true);
        }
        (verdict, false)
    }

    // Whether its test binary was asked and did not build.
    pub(super) const fn red(&self) -> bool {
        self.passed_at.is_some() && !self.built
    }

    // A coverage pass's word for the crate's tests: the coverage run ran every test `cargo test` runs, instrumented, where the crate
    // has no other test target (`unit_tests_only`), and no code depends on the coverage build (`cfg(coverage)`), so its tests' green
    // result is kept too and they are not run a second time. Only the key is kept: asking the binary key would build the plain test
    // binary, the cost this saves.
    pub(super) fn keep_tests(world: &World, manifest: &Path, inputs: &Kept) {
        let at = kept_path(&inputs.git_dir, "test", manifest);
        let key = verdict_key_with(
            &world.root,
            manifest,
            "test",
            inputs.reads,
            &inputs.all,
            &inputs.ids,
            &inputs.compiler,
            Some((
                &inputs.code,
                &inputs.interface,
                &inputs.includes,
                &inputs.tests,
            )),
        );
        keep_line(
            at.as_deref(),
            kept_lines(at.as_deref()),
            Some(key),
            Some(now()),
        );
    }

    // A green run: its key kept, and its binary among those that passed.
    pub(super) fn keep(self) {
        keep_line(self.at.as_deref(), self.kept, self.key, Some(now()));
        keep_line(
            self.passed_at.as_deref(),
            self.passed,
            self.binary,
            Some(now()),
        );
        self.whole.keep();
        program::keep(self.program);
    }
}

// The refusal when a crate's sources read the tree undeclared.
pub(super) fn undeclared_refusal(world: &World, blind: &[&PathBuf]) -> Reply {
    let names: String = blind
        .iter()
        .map(|m| format!("  {}\n", rel_dir(m, &world.root)))
        .collect();
    Reply {
        stdout: String::new(),
        stderr: format!("rust-checks: these crates' sources name the tree outside the crate (CARGO_MANIFEST_DIR, top(), toplevel()) but their Cargo.toml declares nothing their tests read, so a kept result could stand over a tree the tests no longer pass on:\n{names}add `[package.metadata.l7r]` with `reads = [\"<path>/\", ...]` (\".\" the whole tree) to each Cargo.toml\n"),
        code: 1,
    }
}
