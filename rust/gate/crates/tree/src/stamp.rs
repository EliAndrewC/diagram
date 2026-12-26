// PROCESS: PUSH_NEEDS_GREEN_GATE
// The green-gate stamps: each area's key is a hash of what its gate ran over, kept under the git directory when the gate goes green,
// and the push refuses an area whose code changed with no matching stamp.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::sha256;
use l7r_text::layout;

use crate::codeid::{self, stated, Cache};

// PROCESS: COVERAGE_FLOOR_FULL.older_standard_refused
// A record taken under an older gate standard cannot satisfy a newer one: bump this when what the gate DEMANDS changes, never for a
// change in the code it runs over.
const GATE_RECIPE: &str = "2026-08-31/174-whole-tree-100-no-ratchet";

struct Area {
    name: &'static str,
    root: &'static str,
    patterns: &'static [&'static str],
    // PROCESS: PUSH_NEEDS_GREEN_GATE.comments_move_nothing
    // every file hashed by its bytes, so that a change to a comment counts too
    raw: bool,
    // PROCESS: PUSH_NEEDS_GREEN_GATE.skip_key_never_owed
    // a skip key for a gate, never a push obligation
    skip_only: bool,
    // PROCESS: PUSH_NEEDS_GREEN_GATE.one_hooks_stamp
    // each file is named in the key by its path in the tree, so that every tree at that content has the same key: the correctness tier
    // stamps hooks in its own tree, and the lane's batch gate reads the stamp in another. The other areas name the absolute path, so
    // a key of theirs holds in one tree alone
    relative: bool,
}

const AREAS: [Area; 4] = [
    Area {
        name: "browser",
        root: "",
        patterns: &[
            // no `.py`: none is tracked under `l7r/` or `tests/`
            "l7r/diagram/interactive/assets/*",
            "research/*.html",
        ],
        raw: true,
        skip_only: true,
        relative: false,
    },
    Area {
        name: "diagram",
        root: "",
        // every path that `delta::is_engine` names. A change to one missing here would owe the gate and leave this key unmoved, so
        // that `make land` skipped the `make done` for want of which the push then refused it. The test
        // `every_engine_path_is_in_the_diagram_area` holds the two lists together
        patterns: &[
            "l7r/*/buildings/types.json",
            "rust/*.rs",
            "rust/*Cargo.toml",
            "rust/*Cargo.lock",
            "pool/*.json",
            "pool/*.svg",
            "pool/*.notes.md",
            "legacy-hand-authored-pool/*.json",
        ],
        raw: false,
        skip_only: false,
        relative: false,
    },
    Area {
        name: "hooks",
        root: "",
        // PROCESS: PUSH_NEEDS_GREEN_GATE.hooks_test_skipped
        // The hook paths, the one place they are named. A green `make hooks-test` keeps this key, so `make done` skips hooks-test and
        // the landing's stamp check asks for none while no path here has changed since a green run. Any change runs it whole again.
        //
        // The map's code and its records (l7r/, pool/, research/, the engine crates), the docs and the specs are out, because a change
        // to them is not expected to break a hook test; a hook test broken by one would reopen that
        // (`docs/process/process-decisions/part-9.md`, "Validation skips the hook tests when no hook changed"). The gate is in,
        // because most of the hook suites run `l7r-gate` or a make target. Rust is hashed by its code, so that an edit of a comment
        // moves nothing.
        patterns: &[
            // everything under scripts/: the hook launchers (`scripts/hooks/l7r-hook` among them), every shell script that hooks-test
            // covers (the gate scripts, `sync-with-main.sh`, `land-tooling.sh`), and the data files and briefs that they and the
            // guards read (`scripts/gates/closed-before-375.txt`, `scripts/container/*`)
            "scripts/*",
            // the suites and their fixtures
            "tests/hooks/*",
            // which hook fires on which tool
            ".claude/settings*.json",
            // the suites drive make targets throughout and no list of those is kept, so the whole Makefile stands for them
            "Makefile",
            // the sources of the `l7r-guard` and `l7r-gate` binaries. An edit of the gate alone can change what a hook does, since
            // guards run `scripts/gates/l7r-gate.sh` (`review_round_hooks.rs`, `builder_stop_hooks.rs`, `pool_idle_hooks.rs` and
            // more), as do many of the suites. An engine crate's Rust is in neither binary and stays out
            "rust/guard/*.rs",
            "rust/gate/*.rs",
            "rust/guard/*Cargo.toml",
            "rust/gate/*Cargo.toml",
            // the tables compiled into the gate (`include_str!`: mimetypes, codecs, casefold, html5 entities); its CLAUDE.md and test
            // fixtures stay out
            "rust/gate/*.tsv",
            // the workspace's dependency versions and build profile, which both binaries build under, and the lock that pins them
            "rust/Cargo.toml",
            "rust/Cargo.lock",
        ],
        raw: false,
        skip_only: false,
        relative: true,
    },
    Area {
        name: "page",
        root: "l7r/diagram/interactive",
        patterns: &["assets/*", "classes/*.py"],
        raw: true,
        skip_only: false,
        relative: false,
    },
];

// PROCESS: PUSH_NEEDS_GREEN_GATE.ungated_owes_nothing
// What `diagram` leaves out as declared. A subtree here that the coverage floor measures is hashed all the same ([`exclusions`]).
const DIAGRAM_EXCLUDED: [&str; 8] = [
    "tests/",
    "l7r/diagram/ci/",
    "scripts/",
    "specs/",
    ".claude/",
    ".tooling/",
    ".clones/",
    "docs/",
];

fn prefix(area_root: &str) -> String {
    if area_root.is_empty() {
        String::new()
    } else {
        format!("{area_root}/")
    }
}

// The repository's top level, the root every key is taken from. Its absolute path is in the key, but for an area that is
// [`Area::relative`].
#[must_use]
pub fn toplevel() -> Option<PathBuf> {
    let out = git(Path::new("."), &["rev-parse", "--show-toplevel"]).ok()?;
    Some(PathBuf::from(String::from_utf8_lossy(&out).trim()))
}

// `fnmatch` for these patterns, whose only wildcard is `*`, which crosses `/` as `git ls-files` does.
fn matches(text: &str, pattern: &str) -> bool {
    let Some((head, rest)) = pattern.split_once('*') else {
        return text == pattern;
    };
    let Some(mut left) = text.strip_prefix(head) else {
        return false;
    };
    let pieces: Vec<&str> = rest.split('*').collect();
    let (last, middle) = pieces.split_last().unwrap_or((&"", &[]));
    for piece in middle {
        let Some(at) = left.find(piece) else {
            return false;
        };
        left = &left[at + piece.len()..];
    }
    left.ends_with(last)
}

// `[tool.coverage.run] source` as path prefixes. A config that is not there or cannot be read gives `l7r/` and never nothing, which
// would leave code that the coverage floor measures out of the key.
fn coverage_sources(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join("pyproject.toml")).unwrap_or_default();
    let section = text.split("[tool.coverage.run]").nth(1).unwrap_or("");
    let body = section.split("\n[").next().unwrap_or("");
    let list = body
        .find("source")
        .and_then(|at| body[at..].split_once('['))
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or("", |(inner, _)| inner);
    let got: Vec<String> = list
        .split(',')
        .map(|s| s.trim().trim_matches(['"', '\'', '/']))
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s}/"))
        .collect();
    if got.is_empty() {
        vec!["l7r/".to_owned()]
    } else {
        got
    }
}

fn exclusions(area: &Area, root: &Path) -> Vec<&'static str> {
    if area.name != "diagram" {
        return Vec::new();
    }
    let measured = coverage_sources(root);
    DIAGRAM_EXCLUDED
        .iter()
        .copied()
        .filter(|sub| !measured.iter().any(|m| sub.starts_with(m.as_str())))
        .collect()
}

// A frozen map's notes and drawing in `pool/legacy/`, which the patterns of `pool/` reach and `delta::is_engine` does not name: they
// are documentation, as they are in `legacy-hand-authored-pool/`.
fn frozen_record(path: &str) -> bool {
    path.starts_with("pool/legacy/") && !path.ends_with(".json")
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let done = stated(
        l7r_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args)),
        "cannot start git",
    )?;
    if done.status.success() {
        Ok(done.stdout)
    } else {
        Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&done.stderr).trim()
        ))
    }
}

// Tracked and untracked-but-not-ignored files of the area, its exclusions out, sorted as paths.
fn area_files(root: &Path, area: &Area) -> Result<Vec<PathBuf>, String> {
    let head = prefix(area.root);
    let specs: Vec<String> = area.patterns.iter().map(|p| format!("{head}{p}")).collect();
    let mut args = vec!["ls-files", "-coz", "--exclude-standard", "--"];
    args.extend(specs.iter().map(String::as_str));
    let excluded: Vec<String> = exclusions(area, root)
        .iter()
        .map(|sub| format!("{head}{sub}"))
        .collect();
    let out = git(root, &args)?;
    let text = String::from_utf8_lossy(&out).into_owned();
    let mut files: Vec<PathBuf> = text
        .split('\0')
        .filter(|l| {
            !l.trim().is_empty()
                && !frozen_record(l)
                && !excluded.iter().any(|e| l.starts_with(e.as_str()))
        })
        .map(|l| root.join(l))
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

// What an area's key takes in that is no file of the area. For `browser` it is the Chromium the browser crate drives, since a browser
// upgrade is an input to a browser test: the version that `scripts/container/chromium.pin` pins, the crate's one source for which
// Chromium it launches, or `absent` where the tree has no pin.
fn salt(area: &Area, root: &Path) -> String {
    if area.name != "browser" {
        return String::new();
    }
    std::fs::read_to_string(root.join("scripts/container/chromium.pin"))
        .ok()
        .and_then(|pin| {
            pin.lines()
                .find_map(|l| l.strip_prefix("CHROMIUM_VERSION="))
                .map(|v| format!("chromium={}", v.trim()))
        })
        .unwrap_or_else(|| "absent".to_owned())
}

// The content hash of `files`: each path with its semantic id, or the sha of its bytes in a raw area; a file gone is `<missing>`.
#[must_use]
pub fn hash_files(files: &[PathBuf], root: &Path, raw: bool, salt_text: &str) -> String {
    hash_named(files, root, raw, salt_text, false)
}

// [`hash_files`], each file named by its path under `root` where `relative` (an area's [`Area::relative`]).
fn hash_named(
    files: &[PathBuf],
    root: &Path,
    raw: bool,
    salt_text: &str,
    relative: bool,
) -> String {
    let readable: Vec<(PathBuf, Vec<u8>)> = files
        .iter()
        .filter(|p| p.is_file())
        .filter_map(|p| Some((p.clone(), std::fs::read(p).ok()?)))
        .collect();
    let ids = if raw {
        readable.iter().map(|(_, d)| sha256::hex(d)).collect()
    } else {
        codeid::content_ids(&readable, &mut Cache::at(root))
    };
    let mut by_path = readable.iter().map(|(p, _)| p).zip(ids);
    let mut data = format!("{GATE_RECIPE}\0{salt_text}\0").into_bytes();
    let mut next = by_path.next();
    for path in files {
        let named = if relative {
            path.strip_prefix(root).unwrap_or(path)
        } else {
            path
        };
        data.extend_from_slice(named.to_string_lossy().as_bytes());
        data.push(0);
        match next.as_ref().filter(|(p, _)| *p == path) {
            Some((_, id)) => {
                data.extend_from_slice(id.as_bytes());
                next = by_path.next();
            }
            None => data.extend_from_slice(b"<missing>"),
        }
        data.push(0);
    }
    sha256::hex(&data)
}

fn area_named(name: &str) -> Option<&'static Area> {
    AREAS.iter().find(|a| a.name == name)
}

fn area_key(root: &Path, area: &Area) -> Result<String, String> {
    Ok(hash_named(
        &area_files(root, area)?,
        root,
        area.raw,
        &salt(area, root),
        area.relative,
    ))
}

// An area's key by name, for the verification state.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn area_key_named(root: &Path, name: &str) -> Result<String, String> {
    area_key(root, area_named(name).ok_or("no such area")?)
}

// An area's stamp, in the git common directory that every tree of the repository shares. The layout resolver finds that directory from
// the files alone, so that no git process is started for each stamp read.
fn stamp_path(root: &Path, area: &Area) -> Option<PathBuf> {
    layout::common_dir(root).map(|d| d.join(format!("gate-green-{}", area.name)))
}

// A guess, not a measured number: how many green keys an area's stamp keeps. Every tree writes the same stamp, so with one key a
// tree's green gate would replace the key that another tree's content had gone green at, and that tree would gate again for nothing.
// Six is one for each tree that gates at once: the session's, its landing and review trees, and three of the pool's. Content whose key
// was pushed out gates again. How often one tree's gate cost another a run is measured in `docs/process/audits/stamp-key-sets.md`.
// PROCESS: PUSH_NEEDS_GREEN_GATE.green_keys_kept
const STAMP_KEEP: usize = 6;

// The keys an area's stamp keeps, newest first, one a line.
fn kept_keys(root: &Path, area: &Area) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(stamp_path(root, area)?).ok()?;
    Some(
        text.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

// The variable naming the attempt a run is part of, `<batch>-<n>` (the lane's; `lane_base/src/ask.rs`).
pub(crate) const ATTEMPT: &str = "L7R_LANE_ATTEMPT";

// The lane attempt this run is part of; none outside the lane.
#[must_use]
pub fn lane_attempt() -> Option<String> {
    std::env::var(ATTEMPT).ok().filter(|a| !a.trim().is_empty())
}

// The key as `attempt` alone may read it. A gate that kept suites across a fix-up did not run them on this content, so its green
// stands for the landing it is part of and for no gate after it, which runs them.
fn attempt_key(key: &str, attempt: &str) -> String {
    format!("{key}@{attempt}")
}

// Whether the stamp's lines `kept` cover `want`: a whole green of that content, or this very attempt's own.
fn covers(kept: &[String], want: &str, attempt: Option<&str>) -> bool {
    let own = attempt.map(|a| attempt_key(want, a));
    kept.iter().any(|k| k == want || own.as_ref() == Some(k))
}

// `ran` is the key the gate took as it started, for a gate whose run is long enough for a file to change under it: where the content
// now is another, the stamp would name what no run saw, so none is written. `only` is the attempt the green is kept for, where the
// gate kept suites unrun; with none it is kept for every reader.
// PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
fn write_stamp(
    root: &Path,
    area: &Area,
    ran: Option<&str>,
    only: Option<&str>,
) -> Result<(), String> {
    let whole = area_key(root, area)?;
    if ran.is_some_and(|k| k != whole) {
        return Err(format!("no {} stamp written - a file it covers changed while the gate ran, so the run vouches for neither content\n  fix: run the gate again and leave its files alone till it ends", area.name));
    }
    let key = only.map_or_else(|| whole.clone(), |a| attempt_key(&whole, a));
    let path = stamp_path(root, area).ok_or("no git directory to record into")?;
    let mut keys = vec![key.clone()];
    keys.extend(
        kept_keys(root, area)
            .unwrap_or_default()
            .into_iter()
            .filter(|k| *k != key),
    );
    keys.truncate(STAMP_KEEP);
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let what = path.to_string_lossy();
    stated(std::fs::write(&tmp, keys.join("\n") + "\n"), &what)?;
    stated(std::fs::rename(&tmp, &path), &what).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

// PROCESS: PUSH_NEEDS_GREEN_GATE.unstamped_refused
// Refuse an area whose gated code changed since `base` with no matching stamp; the lines to print. Code moved out of an area is a
// change of it.
fn refusals(root: &Path, base: &str, attempt: Option<&str>) -> Result<Vec<String>, String> {
    let since = format!("{base}...HEAD");
    let diff = git(root, &["diff", "--no-renames", "--name-only", &since])?;
    let text = String::from_utf8_lossy(&diff).into_owned();
    let mut bad = Vec::new();
    for area in AREAS.iter().filter(|a| !a.skip_only) {
        let head = prefix(area.root);
        let excluded: Vec<String> = exclusions(area, root)
            .iter()
            .map(|sub| format!("{head}{sub}"))
            .collect();
        let touched = text.lines().any(|c| {
            c.strip_prefix(head.as_str()).is_some_and(|rel| {
                !frozen_record(c)
                    && !excluded.iter().any(|e| c.starts_with(e.as_str()))
                    && area.patterns.iter().any(|p| matches(rel, p))
            })
        });
        if !touched {
            continue;
        }
        let gate = match area.name {
            "hooks" => "make hooks-test",
            "page" => "make page-check",
            _ => "make done",
        };
        let kept = kept_keys(root, area);
        let want = area_key(root, area)?;
        match kept {
            None => bad.push(format!("{}: no green gate has been recorded at all ({gate} stamps it)", area.name)),
            Some(have) if !covers(&have, &want, attempt) => bad.push(format!("{}: the last green gate ran against DIFFERENT code than you are pushing ({gate} again)", area.name)),
            Some(_) => {}
        }
    }
    Ok(bad)
}

// The name its runs are recorded under in the usage log (`usage_log`).
const USAGE_LOG_TOOL: &str = "gate-stamp";

// One line in `<git common dir>/tool-usage.jsonl`, where every refusing check leaves its outcome. The guard's one writer
// (`l7r_base::usage`) writes it and never fails the tool.
pub fn record_for(root: &Path, tool: &str, outcome: &str) {
    l7r_base::usage::record(root, tool, "check", outcome);
}

fn record(root: &Path, outcome: &str) {
    record_for(root, USAGE_LOG_TOOL, outcome);
}

// PROCESS: PUSH_NEEDS_GREEN_GATE.hash_tested_first
// Prove the hash still bites, since a checker never seen failing is not a checker; the failure, if it does not.
fn selftest(root: &Path) -> Result<(), String> {
    let dir = l7r_os::tempdir::TempDir::new("gate-selftest");
    selftest_in(&dir, root, &SELFTEST)
}

// One self-test row: (file, its new text or gone, what the hash must do against the last baseline, what it means if it does not).
type Row = (&'static str, Option<&'static str>, Rule, &'static str);

// The rows the self-test runs.
const SELFTEST: [Row; 9] = [
    ("a.rs", Some("const X: u8 = 1;\n"), Rule::Baseline, ""),
    ("b.rs", Some("const Y: u8 = 2;\n"), Rule::Baseline, ""),
    ("a.rs", Some("const X: u8 = 2;\n"), Rule::Moves, "a changed .rs did NOT change the hash"),
    ("a.rs", None, Rule::Moves, "a deleted .rs did NOT change the hash"),
    ("a.rs", Some("fn f(x: u8) -> u8 {\n    x + 1\n}\n"), Rule::Baseline, ""),
    ("a.rs", Some("//! module doc\n\n// a comment\n\n/// f doc\nfn f(x: u8) -> u8 {\n    x+1 /* trailing */\n}\n"), Rule::Stays, "a comment/doc-comment/format-only edit CHANGED the hash"),
    ("a.rs", Some("fn f(x: u8) -> u8 {\n    x + 2\n}\n"), Rule::Moves, "a one-token code change did NOT change the hash"),
    ("c.json", Some("{}\n"), Rule::Baseline, ""),
    ("c.json", Some("{} \n"), Rule::Moves, "a non-.rs file is hashed by its bytes and must move on any edit"),
];

#[derive(PartialEq, Clone, Copy)]
enum Rule {
    Baseline,
    Moves,
    Stays,
}

fn selftest_in(dir: &Path, root: &Path, rows: &[Row]) -> Result<(), String> {
    stated(std::fs::create_dir_all(dir), "the self-test's directory")?;
    let files = [dir.join("a.rs"), dir.join("b.rs"), dir.join("c.json")];
    let mut base = String::new();
    for &(name, text, rule, why) in rows {
        let path = dir.join(name);
        match text {
            Some(text) => stated(std::fs::write(&path, text), name)?,
            None => stated(std::fs::remove_file(&path), name)?,
        }
        let now = hash_files(&files, root, false, "");
        if rule == Rule::Baseline {
            base = now;
        } else if (now == base) == (rule == Rule::Moves) {
            return Err(why.to_owned());
        }
    }
    Ok(())
}

// Repository-relative paths, one a line, so that a caller asks once for all of them and not once for each file.
fn listing(files: &[PathBuf], root: &Path) -> String {
    files
        .iter()
        .filter_map(|f| f.strip_prefix(root).ok())
        .map(|f| {
            f.to_string_lossy().into_owned()
                + "
"
        })
        .collect()
}

// Is `path` in a byte-hashed area? The patterns decide, so a file not yet on disk is answered too. An area at the repository's root is
// held to `diagram`'s exclusions, which [`area_files`] applies to `diagram` alone; the two agree, because no pattern of `browser`, the
// one such area hashed by bytes, reaches an excluded path.
#[must_use]
pub fn in_raw_area(root: &Path, path: &str) -> bool {
    AREAS.iter().filter(|a| a.raw).any(|area| {
        let owner = if area.root.is_empty() {
            area_named("diagram").unwrap_or(area)
        } else {
            area
        };
        let head = prefix(area.root);
        let excluded = exclusions(owner, root)
            .iter()
            .any(|sub| path.starts_with(&format!("{head}{sub}")));
        !excluded
            && path
                .strip_prefix(head.as_str())
                .is_some_and(|rel| area.patterns.iter().any(|p| matches(rel, p)))
    })
}

// Those of the newline-separated `paths` that are in a byte-hashed area, a whole batch in one process.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn raw_matches(root: &Path, paths: &mut dyn Read) -> Result<String, String> {
    let mut text = String::new();
    stated(paths.read_to_string(&mut text), "reading the paths")?;
    Ok(text
        .lines()
        .filter(|p| in_raw_area(root, p))
        .flat_map(|p| [p, "\n"])
        .collect())
}

// `l7r-gate stamp --write <area> [<key at the gate's start>] [--this-attempt] | --fresh <area> | --check <base> | --selftest | --key <area> | --list <area> | --raw-match` (the
// paths on stdin). Each run of the first four leaves its outcome in the usage log; the other three only answer a question.
// `--this-attempt` keeps the green for the lane attempt [`ATTEMPT`] names alone, and is refused where none is named.
pub fn cli(args: &[String], top: Option<&Path>, stdin: &mut dyn Read) -> crate::Reply {
    let attempt = lane_attempt();
    let reply = answer(args, top, stdin, attempt.as_deref());
    if let (Some(root), Some("--write" | "--fresh" | "--check" | "--selftest")) =
        (top, args.first().map(String::as_str))
    {
        record(root, if reply.code == 0 { "passed" } else { "refused" });
    }
    reply
}

// PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
// PROCESS: PUSH_NEEDS_GREEN_GATE.unstamped_refused
fn answer(
    args: &[String],
    top: Option<&Path>,
    stdin: &mut dyn Read,
    attempt: Option<&str>,
) -> crate::Reply {
    // not a git checkout: the guard is a no-op rather than an obstacle, and nothing can be fresh
    let Some(root) = top else {
        return crate::Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: i32::from(args.first().is_some_and(|f| f == "--fresh")),
        };
    };
    let say = |stdout: String, stderr: String, code: i32| crate::Reply {
        stdout,
        stderr,
        code,
    };
    let area = args.get(1).and_then(|n| area_named(n));
    match (args.first().map(String::as_str), area) {
        (Some("--write"), Some(area)) => match written(root, area, &args[2..], attempt) {
            Ok(()) => say(String::new(), String::new(), 0),
            Err(why) => say(String::new(), format!("gate-stamp: {why}\n"), 1),
        },
        (Some("--fresh"), Some(area)) => {
            let kept = kept_keys(root, area);
            let same = kept.is_some_and(|k| area_key(root, area).is_ok_and(|want| covers(&k, &want, attempt)));
            say(String::new(), String::new(), i32::from(!same))
        }
        (Some("--selftest"), _) => selftest_reply(selftest(root)),
        (Some("--list"), Some(area)) => match area_files(root, area) {
            Ok(files) => say(listing(&files, root), String::new(), 0),
            Err(why) => say(String::new(), format!("gate-stamp: {why}\n"), 1),
        },
        (Some("--raw-match"), _) => match raw_matches(root, stdin) {
            Ok(found) => say(found, String::new(), 0),
            Err(why) => say(String::new(), format!("gate-stamp: {why}\n"), 1),
        },
        (Some("--key"), Some(area)) => match area_key(root, area) {
            Ok(key) => say(format!("{key}\n"), String::new(), 0),
            Err(why) => say(String::new(), format!("gate-stamp: {why}\n"), 1),
        },
        (Some("--check"), _) => match refusals(root, args.get(1).map_or_else(|| l7r_gate_core::delta_base::against(root), String::as_str), attempt) {
            Err(why) => say(String::new(), format!("gate-stamp: {why}\n"), 1),
            Ok(bad) if bad.is_empty() => say(String::new(), String::new(), 0),
            Ok(bad) => {
                let lines: Vec<String> = bad.iter().map(|l| format!("  {l}\n")).collect();
                say(String::new(), format!("gate-stamp: refusing to push code that no green gate has seen (docs/process/PUSH_NEEDS_GREEN_GATE/):\n{}gate-stamp: run the named gate at the repository root and push again - it stamps on success.\ngate-stamp: a cohort/sweep regression is NOT covered here; check it separately.\ngate-stamp: escape hatch, with a reason: GATE_STAMP_OK='<why this push is safe>'\n", lines.concat()), 1)
            }
        },
        _ => say(String::new(), "usage: l7r-gate stamp --write <area> [<key at the gate's start>] [--this-attempt] | --fresh <area> | --check <base> | --selftest | --key <area> | --list <area> | --raw-match\n".to_owned(), 2),
    }
}

// `--write`'s words after its area: the key at the gate's start, and `--this-attempt`, which keeps the green for the attempt named.
fn written(root: &Path, area: &Area, rest: &[String], attempt: Option<&str>) -> Result<(), String> {
    let only = rest.iter().any(|w| w == "--this-attempt");
    let ran = rest.iter().find(|w| *w != "--this-attempt");
    if only && attempt.is_none() {
        return Err(format!(
            "no {} stamp written - {ATTEMPT} names no attempt to keep it for",
            area.name
        ));
    }
    write_stamp(
        root,
        area,
        ran.map(String::as_str),
        attempt.filter(|_| only),
    )
}

// The self-test's verdict as the command's reply.
fn selftest_reply(done: Result<(), String>) -> crate::Reply {
    let (stderr, code) = done.map_or_else(
        |why| (format!("gate-stamp selftest: {why}\n"), 1),
        |()| (String::new(), 0),
    );
    crate::Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
