// PROCESS: `RESEARCH_CLAIMS_CHECKED`
//
// The research claims' tools: `l7r-gate claims <command>` behind `make claims-*`, `l7r-gate tunables` behind `make tunables`, and
// `l7r-gate impl-check` behind `make impl-check` and the closing check. A claim belongs to a unit: a Rust item of the crates the
// claims walk reads, or a section of a procedure document ([`scope`]).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::record::args::{given_root, parse, Spec};
use crate::Reply;

pub mod backlog;
mod bundle;
mod carry;
mod commands;
mod context;
mod counters;
mod drawn;
mod flight;
mod grammar;
mod hand_in;
pub mod impl_check;
mod index;
pub mod item_labels;
mod labels;
mod landing;
mod owed_in;
mod own_units;
pub use index::{map_of, INDEX as RESEARCH, STORE};
pub use owed_in::{in_flight_keys, owed_in, Owed};
mod pager;
mod ports;
pub mod process;
mod reads;
mod reply;
mod report;
pub mod scope;
mod seam;
mod silent;
mod stale;
mod triage;
mod tunables;
mod units;

// The files `claims rekey` carries rows in and by: the index, the deferred list and the port map. A hand-in's carry asks the
// rekey again only where one of them moved.
pub const REKEYED: [&str; 3] = [index::INDEX, index::DEFERRED, ports::PORTS];

// Whether a change to `path` can leave `claims rekey` a row to carry: a file it carries rows in and by ([`REKEYED`]), or one that holds
// claimed units, a Rust source the walk reads or a procedure document with its parts. A row moves only with its unit, so a hand-in that
// changes none of these asks no rekey.
#[must_use]
pub fn rekeys(path: &str) -> bool {
    let source = path
        .strip_prefix("rust/")
        .is_some_and(|inner| inner.ends_with(".rs") && units::walked(inner));
    let part = |doc: &str| {
        path.strip_prefix(doc.trim_end_matches(".md"))
            .is_some_and(|rest| rest == ".md" || rest.starts_with('/'))
    };
    source
        || REKEYED.contains(&&*l7r_text::settings_dir::named(path))
        || units::PROCEDURES.iter().any(|(doc, _)| part(doc))
}

// Each Rust item of `source` as the claims walk reads it - (qualname, kind, first line, last line, doc, item text), an `impl`
// block's items inside it, a `mod` block and a function's body not entered. `check process-idents` reads the tooling crates with
// it, which the claims walk itself leaves out.
#[must_use]
pub fn rust_items(source: &str) -> Vec<units::Item> {
    units::items(source, 0, "", false)
}

// Every path the claims tools read at a tree: the engine, the procedures and the questions, and the claims' own records. A test
// of the push gate holds that each is judged.
#[must_use]
pub fn read_paths() -> Vec<&'static str> {
    let mut out = report::BASE_PATHS.to_vec();
    out.extend([
        index::INDEX,
        index::DEFERRED,
        index::STORE,
        index::QUESTIONS,
        ports::PORTS,
    ]);
    out
}

// What the round arbiter's bundle reads of the claims at `root`: each claim's backing and line by key, and the index.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn rows_and_index(
    root: &Path,
) -> Result<(serde_json::Value, serde_json::Value), crate::record::repo::Fail> {
    let cur = index::current(root, &root.join(index::QUESTIONS))?;
    let rows: serde_json::Map<String, serde_json::Value> = cur
        .iter()
        .map(|r| {
            (
                r.key.clone(),
                serde_json::json!({"backing": r.claim.backing, "line": r.claim.line}),
            )
        })
        .collect();
    let index = index::load_map(&root.join(index::INDEX))?;
    Ok((
        serde_json::Value::Object(rows),
        serde_json::Value::Object(index),
    ))
}

// The open findings a Rust stage's landing answers for, and the rest in the files it changes: `make land`'s question.
//
// `_root` and `_seam` are not read. They and the result type stand because the landing's call has that form
// (`rust/gate/crates/land_run/src/inproc.rs`).
//
// # Errors
//
// None.
pub fn scope_split(
    _root: &Path,
    report: &str,
    changed: &[String],
    _seam: &[String],
) -> Result<(Vec<String>, Vec<String>), crate::record::repo::Fail> {
    Ok(seam::split(report, changed))
}

// `keys` filed as a carry into feature directory `d` - a new open box where `task` is "", its row in the carry record: the
// landing's replay of a carry onto `staging` (`rust/gate/crates/land_run/src/carry_filed.rs`).
//
// # Errors
//
// A ticked or missing `task`, or a file that cannot be read or written.
pub fn carry_keys(d: &Path, task: &str, keys: &[String], ruling: &str) -> Result<String, String> {
    carry::file_keys(d, task, keys, ruling)
}

// The claims bundles in flight now.
//
// # Errors
//
// Where a flight mark cannot be read.
pub fn flight_live(root: &Path) -> Result<Vec<String>, crate::record::repo::Fail> {
    flight::live(root, flight::now())
}

// A temporary directory no other run of this process or another takes, removed when it is dropped - on a `?` and a panic too.
pub fn temp_dir(tag: &str) -> l7r_os::tempdir::TempDir {
    l7r_os::tempdir::TempDir::new(&format!("claims-{tag}"))
}

// `git -C dir args...` fed `input`; its stdout, or None where it failed.
#[must_use]
pub fn stdin_git(dir: &Path, args: &[&str], input: &str) -> Option<String> {
    let mut cmd = std::process::Command::new("git");
    let done = l7r_os::spawn::fed(cmd.arg("-C").arg(dir).args(args), input.to_owned()).ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}

fn usage(what: &str, why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("{what}: {why}\n"),
        code: 2,
    }
}

// The flags each subcommand takes, and those it requires.
fn specs(cmd: &str) -> Option<(Vec<Spec>, &'static [&'static str])> {
    let v = Spec::value;
    Some(match cmd {
        "owed" => (vec![v("--kind")], &[]),
        "triage-owed" | "backfill" | "backfill-sections" | "rekey" | "refingerprint" | "gate"
        | "known" => (Vec::new(), &[]),
        "bundle" => (
            vec![
                Spec::flag("--owed"),
                v("--module"),
                v("--units"),
                v("--ident"),
                v("--old"),
                v("--out"),
                v("--reason"),
                v("--with"),
                v("--pages"),
                v("--feature"),
                v("--kind"),
            ],
            &[],
        ),
        "record" => (
            vec![v("--bundle"), v("--reply"), v("--feature"), v("--kind")],
            &["--bundle", "--reply"],
        ),
        "triaged" => (
            vec![v("--bundle"), v("--reply"), v("--kind")],
            &["--bundle", "--reply"],
        ),
        "triage" => (vec![v("--out"), v("--kind")], &[]),
        "triage-replay" => (vec![v("--out")], &["--out"]),
        "report" => (vec![Spec::flag("--all"), v("--kind")], &[]),
        "carry" => (
            vec![v("--feature"), v("--task"), v("--keys"), v("--ruling")],
            &["--feature"],
        ),
        "accept" => (vec![v("--keys"), v("--trigger")], &["--keys", "--trigger"]),
        "coverage" => (vec![v("--path"), Spec::flag("--rust")], &[]),
        _ => return None,
    })
}

// The top level's `--root` and `--delta-base`, and the subcommand with its own arguments.
fn split_top(args: &[String]) -> Result<Top<'_>, String> {
    let mut root = ".".to_owned();
    let mut base = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if let Some(value) = a.strip_prefix(DELTA_BASE) {
            base = Some(value.to_owned());
            i += 1;
        } else if let Some(value) = a.strip_prefix("--root=") {
            value.clone_into(&mut root);
            i += 1;
        } else if a.len() > 2 && "--root".starts_with(a.as_str()) {
            match args.get(i + 1) {
                Some(value) if !value.starts_with('-') => root.clone_from(value),
                _ => return Err("argument --root: expected one argument".to_owned()),
            }
            i += 2;
        } else if a.starts_with('-') {
            return Err(format!("unrecognized arguments: {a}"));
        } else {
            return Ok((root, base, a, &args[i + 1..]));
        }
    }
    Err("the following arguments are required: cmd".to_owned())
}

// `--delta-base=<commit>`: the base a hand-in reads its delta from, given to a call in `make land`'s own process. Such a call
// does not see `L7R_DELTA_BASE`, which the hand-in hands its child processes alone; without the flag it would read the merge base
// with `develop` and judge every staged batch. Given, it stands in for the variable for the one call
// ([`l7r_gate_core::delta_base::with`]); given empty, as a landing gives it, the call reads no base even where the variable is
// exported. Only the `=` form is read, so that an empty value is a value.
const DELTA_BASE: &str = "--delta-base=";

// The top level's root, its base given (None: none given), the subcommand and its arguments.
type Top<'a> = (String, Option<String>, &'a str, &'a [String]);

// The repository `--root` names: its top level, or `--root` as given outside one.
fn toplevel(root: &str) -> PathBuf {
    let top = crate::record::repo::git(Path::new(root), &["rev-parse", "--show-toplevel"]);
    let top = if top.is_empty() { root.to_owned() } else { top };
    PathBuf::from(l7r_text::py_text::strip(&top))
}

// The patterns are compiled side by side, once a process: each on a thread of its own while the command asks git for the tree, a
// pattern the command reaches first waiting on its thread as it would on its own compiling. Compiled one after another as a
// command reached them, they took 15 ms of its first run, and a test of a command took over the tenth of a second a test may
// take.
//
// `owed` and `triage-owed` warm the walk's patterns alone. `triage-owed`, a count asked by hand (`make plan-delta` and
// `make decide` asked it until 516 T19), reads no others, and compiling the rest was about 4% of its instructions, for nothing. A pattern a command reads that its
// sets leave out, as `owed` reads those of the labels and the stale figures, is compiled where it is first read.
static WALK: [&[&LazyLock<Regex>]; 4] = [&context::WARM, grammar::WARM, &index::WARM, &units::WARM];
static REST: [&[&LazyLock<Regex>]; 11] = [
    &bundle::WARM,
    &carry::WARM,
    &counters::WARM,
    &impl_check::WARM,
    &labels::WARM,
    &reply::WARM,
    &report::WARM,
    &seam::WARM,
    &stale::WARM,
    &triage::WARM,
    &tunables::WARM,
];

// The pattern sets `cmd` warms: the walk's alone for `owed` and `triage-owed`, every set for any other.
fn warm_sets(cmd: &str) -> Vec<&'static [&'static LazyLock<Regex>]> {
    let mut sets = WALK.to_vec();
    if !matches!(cmd, "owed" | "triage-owed") {
        sets.extend(REST);
    }
    sets
}

static WARM_WALK: LazyLock<()> = LazyLock::new(|| spawn(&WALK));
static WARM_REST: LazyLock<()> = LazyLock::new(|| spawn(&REST));

// Each pattern of `sets` compiled on a thread of its own.
fn spawn(sets: &[&'static [&'static LazyLock<Regex>]]) {
    for set in sets {
        for pattern in *set {
            let pattern: &'static LazyLock<Regex> = pattern;
            std::thread::spawn(move || LazyLock::force(pattern));
        }
    }
}

// [`warm_sets`] of `cmd` set compiling, each set once a process.
fn warm(cmd: &str) {
    LazyLock::force(&WARM_WALK);
    if warm_sets(cmd).len() > WALK.len() {
        LazyLock::force(&WARM_REST);
    }
}

// `l7r-gate claims [--root DIR] <command> [...]`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let (root, base, cmd, rest) = match split_top(args) {
        Ok(t) => t,
        Err(why) => return usage("l7r-gate claims", &why),
    };
    warm(cmd);
    let Some((specs, required)) = specs(cmd) else {
        return usage(
            "l7r-gate claims",
            &format!("argument cmd: invalid choice: '{cmd}'"),
        );
    };
    let parsed = match parse(rest, &specs) {
        Ok(p) => p,
        Err(why) => return usage(&format!("l7r-gate claims {cmd}"), &why),
    };
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|r| !parsed.has(r))
        .collect();
    if !missing.is_empty() {
        return usage(
            &format!("l7r-gate claims {cmd}"),
            &format!(
                "the following arguments are required: {}",
                missing.join(", ")
            ),
        );
    }
    // `--kind process`: the process claims, through the same verbs
    let kind = match process::asked(&parsed) {
        Ok(kind) => kind,
        Err(why) => return usage(&format!("l7r-gate claims {cmd}"), &why),
    };
    // these two flags name a process ident, now and before its conversion: a research claim cites a page, never an ident
    let of_process = ["--ident", "--old"].into_iter().find(|f| parsed.has(f));
    if let Some(flag) = of_process.filter(|_| !kind) {
        return usage(
            &format!("l7r-gate claims {cmd}"),
            &format!("argument {flag}: the process claims' alone - KIND=process"),
        );
    }
    if let Err(said) = given_root(&root) {
        return said;
    }
    let root = toplevel(&root);
    let mut out = commands::Out::default();
    let ran = |out: &mut commands::Out| {
        if kind {
            process::run(cmd, &parsed, &root, out)
        } else {
            commands::run(cmd, &parsed, &root, out)
        }
    };
    let ran = match base {
        Some(base) => l7r_gate_core::delta_base::with(&base, || ran(&mut out)),
        None => ran(&mut out),
    };
    let code = match ran {
        Ok(code) => code,
        Err(why) => {
            let _ = write!(
                out.err,
                "Traceback (most recent call last):\n  l7r-gate claims {cmd}\n{why}\n"
            );
            1
        }
    };
    Reply {
        stdout: out.out,
        stderr: out.err,
        code,
    }
}

// `l7r-gate tunables [--root DIR] [--path P] [--all] [--count] [--inline]`.
#[must_use]
pub fn tunables_cli(args: &[String]) -> Reply {
    let specs = [
        Spec::value("--root"),
        Spec::value("--path"),
        Spec::flag("--all"),
        Spec::flag("--count"),
        Spec::flag("--inline"),
    ];
    let p = match parse(args, &specs) {
        Ok(p) => p,
        Err(why) => return usage("l7r-gate tunables", &why),
    };
    let root = match given_root(p.text("--root", ".")) {
        Ok(root) => root,
        Err(said) => return said,
    };
    let path = p.text("--path", "");
    let said = index::current(&root, &root.join(index::QUESTIONS)).and_then(|cur| {
        if p.on("--inline") {
            tunables::inline(&root, &cur, path)
                .map(|found| tunables::render_inline(&found, p.on("--count")))
        } else {
            Ok(tunables::render(
                &tunables::tunables(&cur, path, !p.on("--all")),
                p.on("--count"),
            ))
        }
    });
    match said {
        Ok(text) => Reply {
            stdout: text + "\n",
            stderr: String::new(),
            code: 0,
        },
        Err(why) => Reply {
            stdout: String::new(),
            stderr: format!("Traceback (most recent call last):\n  l7r-gate tunables\n{why}\n"),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
