// PROCESS: `PUSH_NEEDS_GREEN_GATE`
// The green-gate stamps (feature 449 T063 slice 2, from `scripts/gates/gate-stamp.py`): each area's key is a hash of what its gate ran over, kept under the git directory when the gate goes green, and the
// push refuses an area whose code changed with no matching stamp. The keys equaled the Python's byte for byte at the port; the diagram area
// has since grown to every engine path (feature 449 T224), so a stamp kept before that verifies nothing.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::layout;
use l7r_base::sha256;

use crate::codeid::{self, stated, Cache};

// PROCESS: COVERAGE_FLOOR_FULL.older_standard_refused
// A record taken under an older gate standard cannot satisfy a newer one: bump this when what the gate DEMANDS changes, never for a change in the code it runs over.
const GATE_RECIPE: &str = "2026-08-31/174-whole-tree-100-no-ratchet";

struct Area {
    name: &'static str,
    root: &'static str,
    patterns: &'static [&'static str],
    // hashed by bytes: the one place a docstring counts as a change
    raw: bool,
    // a skip key for a gate, never a push obligation
    skip_only: bool,
    // each file named in the key by its path in the tree, so every tree at that content shares the key (464 T65 part 2: the
    // correctness tier stamps hooks in its own tree, the lane's batch gate reads it in another; three trees at one commit gave three
    // keys, 2026-11-29); the other areas keep the absolute path, as they always did
    relative: bool,
}

const AREAS: [Area; 4] = [
    Area {
        name: "browser",
        root: "",
        patterns: &[
            // no `.py` (477 T697): 0 tracked under `l7r/` or `tests/` since feature 444 T39 deleted the Python engine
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
        // every path `delta::is_engine` names (the pool's `.json`, `.svg` and `.notes.md` too, feature 449 T224): a pool-only change
        // routed GATED left this key unmoved, so `make land` skipped the `make done` the push then refused it for; a parity test
        // (`every_engine_path_is_in_the_diagram_area`) holds the two lists together
        // no `*.py` (477 T697), as `delta::ENGINE_DIRS` names none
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
        // THE HOOK PATHS, THE ONE PLACE THEY ARE NAMED (468 T208; the GM 2026-12-05, docs/process/process-decisions.md "Validation skips the
        // hook tests when no hook changed": "we want to run all hook tests if any hook has changed since the last time we ran the full
        // hook tests in a validation. However, if no hook has changed, then I think it is a waste of time"). A green `make hooks-test`
        // keeps this key, so `make done` skips hooks-test and the landing's stamp check names none while no path here has changed since
        // a green run; any change reruns it whole. WHY THIS SET: the hook tests are "just a different project" - the map's code and its
        // records (l7r/, pool/, research/, the engine crates), the docs and the specs are out ("I am not concerned about map generation
        // code breaking our hook tests"), a hooks-test red one of them causes being what reopens the decision. The gate is in (468
        // T210, reversing T208's leaving it out): its binary is one the hooks and the suites run - 135 of the 146 tests/hooks/*.sh
        // suites run l7r-gate or make targets (grep, 2026-12-05). Hashed by code, so a comment edit moves nothing.
        patterns: &[
            // everything under scripts/: the hook launchers (scripts/hooks/l7r-hook among them), every shell script on hooks-test's
            // roster (the gate scripts, sync-with-main, land-tooling), and the data files and briefs they and the guards read
            // (scripts/gates/closed-before-375.txt, scripts/container/*; 468 T210)
            "scripts/*",
            // the suites and their fixtures
            "tests/hooks/*",
            // which hook fires on which tool
            ".claude/settings*.json",
            // the suites drive make targets throughout (feature 449 T186) and no list of them is kept, so the Makefile whole stands for
            // "the Makefile's hooks targets"
            "Makefile",
            // the `l7r-guard` and `l7r-gate` binaries' sources (464 T75: a guard module edited alone owes the run; 468 T210: the
            // guard's hooks run `scripts/gates/l7r-gate.sh` - review_round_hooks.rs, builder_stop_hooks.rs, pool_idle_hooks.rs and
            // more - and 44 of the 148 files under tests/hooks/ call l7r-gate, so a gate-only edit changes a hook). An engine crate's
            // Rust stays out: of 1,236 commits over 2026-11-26..29, 394 touched guard or gate Rust and 1 another crate's
            "rust/guard/*.rs",
            "rust/gate/*.rs",
            "rust/guard/*Cargo.toml",
            "rust/gate/*Cargo.toml",
            // the tables compiled into the gate (`include_str!`: mimetypes, codecs, casefold, html5 entities); its CLAUDE.md and test
            // fixtures stay out
            "rust/gate/*.tsv",
            // the workspace's dependency versions and build profile, which both binaries build under, and the lock, tracked since
            // 449 T251, that pins them (a moved lock alone left the stamp standing until 496 T12)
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

// What `diagram` excludes as declared: a subtree the coverage floor measures is hashed all the same (feature 178).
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

// The repository's top level, the root every key is taken from; its absolute text is in the key, as it always was, but for an
// area named [`Area::relative`] (hooks, 464 T65).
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

// `[tool.coverage.run] source` as path prefixes; an unreadable config is `l7r/`, never nothing, which would restore the exclusion feature 178 closed.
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

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let done = stated(
        Command::new("git").arg("-C").arg(root).args(args).output(),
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
        .filter(|l| !l.trim().is_empty() && !excluded.iter().any(|e| l.starts_with(e.as_str())))
        .map(|l| root.join(l))
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

// An area's non-file inputs: for `browser`, the Chromium the browser crate drives, since a browser upgrade is an input to a browser test -
// the version `scripts/container/chromium.pin` pins (feature 449 T146: the crate's one source for which Chromium it launches, where
// this read the installed Playwright and its `ms-playwright` builds), `absent` where the tree has no pin.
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

// An area's stamp, in the git COMMON directory every tree of the repository shares (451 T304 keeps one key a tree): `/diagram/.git`
// from any `/diagram/.worktrees/<role>`. Read through the layout resolver
// (463 T066, FR-008), from the files alone - a `.git` directory, or a worktree's `.git` file and its `commondir` - where this asked
// `git rev-parse --git-common-dir` (`codeid::common_git_dir`), the same answer with no process spawned per stamp read.
fn stamp_path(root: &Path, area: &Area) -> Option<PathBuf> {
    layout::common_dir(root).map(|d| d.join(format!("gate-green-{}", area.name)))
}

// How many green keys an area's stamp keeps (feature 451 T304), a GUESS knob: one for each tree that gates at once - the clone, its
// landing and review trees, three pool trees. The stamp held ONE key in the COMMON git directory, so a tree's green gate replaced the
// key another tree's content had gone green at: of the gate runs from 2026-11-20 to 11-27, hooks-test reran in 32 of 37 that followed
// another tree's gate, against 72 of 134 that followed the same tree's (the event log's gate Phase lines). A key past it gates again.
// PROCESS: `PUSH_NEEDS_GREEN_GATE`
const STAMP_KEEP: usize = 6;

// The keys an area's stamp keeps, newest first: one a line (a stamp written before T304 is its one key).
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

fn write_stamp(root: &Path, area: &Area) -> Result<(), String> {
    let key = area_key(root, area)?;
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

// Refuse an area whose gated code changed since `base` with no matching stamp; the lines to print.
fn refusals(root: &Path, base: &str) -> Result<Vec<String>, String> {
    let diff = git(root, &["diff", "--name-only", &format!("{base}...HEAD")])?;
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
                !excluded.iter().any(|e| c.starts_with(e.as_str()))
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
            Some(have) if !have.contains(&want) => bad.push(format!("{}: the last green gate ran against DIFFERENT code than you are pushing ({gate} again)", area.name)),
            Some(_) => {}
        }
    }
    Ok(bad)
}

// The name its runs are recorded under, as `usage_log.exited` recorded the Python's.
const USAGE_LOG_TOOL: &str = "gate-stamp";

// One line in `<git common dir>/tool-usage.jsonl`, the record every refusing check leaves (feature 406): the guard's one writer
// (`l7r_base::usage`, feature 449 T129), which never fails the tool.
pub fn record_for(root: &Path, tool: &str, outcome: &str) {
    l7r_base::usage::record(root, tool, "check", outcome);
}

fn record(root: &Path, outcome: &str) {
    record_for(root, USAGE_LOG_TOOL, outcome);
}

// Prove the hash still bites, since a checker never seen failing is not a checker; the failure, if it does not.
fn selftest(root: &Path) -> Result<(), String> {
    let dir = l7r_base::tempdir::TempDir::new("gate-selftest");
    selftest_in(&dir, root, &SELFTEST)
}

// One self-test row: (file, its new text or gone, what the hash must do against the last baseline, what it means if it does not).
type Row = (&'static str, Option<&'static str>, Rule, &'static str);

// The rows the self-test runs. The semantic file is a `.rs` one since feature 449 T247 deleted `codeid.py`, whose `.py` rows (a docstring the edit kept) these were.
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

// Repository-relative paths, one a line: what a caller asks for once a process rather than once a file.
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

// Is `path` in a byte-hashed area, by pattern (so a file not yet on disk answers too)? Ported unchanged from `gate-stamp._matches`, including that an area on the repository root takes `diagram`'s exclusions
// (`_area_exclusions` named the first area with that root): `ask:T063-browser-raw` holds what that leaves.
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

// `l7r-gate stamp --write <area> | --fresh <area> | --check <base> | --selftest | --key <area> | --list <area> | --raw-match` (the paths on stdin): the first four answer and record as `gate-stamp.py` did, the other three are what a
// Python caller asks once a process until it is ported.
pub fn cli(args: &[String], top: Option<&Path>, stdin: &mut dyn Read) -> crate::Reply {
    let reply = answer(args, top, stdin);
    if let (Some(root), Some("--write" | "--fresh" | "--check" | "--selftest")) =
        (top, args.first().map(String::as_str))
    {
        record(root, if reply.code == 0 { "passed" } else { "refused" });
    }
    reply
}

fn answer(args: &[String], top: Option<&Path>, stdin: &mut dyn Read) -> crate::Reply {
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
        (Some("--write"), Some(area)) => match write_stamp(root, area) {
            Ok(()) => say(String::new(), String::new(), 0),
            Err(why) => say(String::new(), format!("gate-stamp: {why}\n"), 1),
        },
        (Some("--fresh"), Some(area)) => {
            let kept = kept_keys(root, area);
            let same = kept.is_some_and(|k| area_key(root, area).is_ok_and(|want| k.contains(&want)));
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
        (Some("--check"), _) => match refusals(root, args.get(1).map_or("origin/main", String::as_str)) {
            Err(why) => say(String::new(), format!("gate-stamp: {why}\n"), 1),
            Ok(bad) if bad.is_empty() => say(String::new(), String::new(), 0),
            Ok(bad) => {
                let lines: Vec<String> = bad.iter().map(|l| format!("  {l}\n")).collect();
                say(String::new(), format!("gate-stamp: refusing to push code that no green gate has seen (docs/process/PUSH_NEEDS_GREEN_GATE/):\n{}gate-stamp: run the named gate at the repository root and push again - it stamps on success.\ngate-stamp: a cohort/sweep regression is NOT covered here; check it separately.\ngate-stamp: escape hatch, with a reason: GATE_STAMP_OK='<why this push is safe>'\n", lines.concat()), 1)
            }
        },
        _ => say(String::new(), "usage: l7r-gate stamp --write <area> | --fresh <area> | --check <base> | --selftest | --key <area> | --list <area> | --raw-match\n".to_owned(), 2),
    }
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
