// `karo-gate claim`: the next feature number, claimed under a host-wide lock (`make claim SLUG=<slug>`). Sessions work side by
// side in trees of their own, so without the lock two of them take the same number and one has to be renumbered.
//
// A number is taken when any of these holds it, all read under the lock:
//
// - the mirror's `specs/` (the mirror is the main checkout, as this container last saw main);
// - the mirror's `origin/main`, which may have been fetched but not merged; it is read with no network;
// - the `specs/` of every tree under `<mirror>/.worktrees/`, where another session's claim stands until it lands;
// - the ledger of every claim this tool made.
//
// The next number is one more than the highest. The claim is the directory itself, made in the caller's tree before the lock is
// released, so the next caller's scan sees it.
//
// The ledger is a safety net and never the only source. It alone holds a number claimed and then abandoned before it reached
// main; should the ledger be lost, that number is used again, which harms nothing, since it identifies nothing. A counter file in
// its place would have to be rebuilt whenever it was lost. The lock and the ledger sit in the mirror's tooling home, which git
// ignores.
//
// The lock is `flock` on a file, so a shell holding `flock(1)` on the same path waits its turn with it. Nothing is fetched under
// it, and nothing need be: the push that lands a feature moves `origin/main`, which every tree shares.
//
// A refusal exits 2 with nothing made and nothing appended: the command run from the mirror itself, a slug that is not lower-case
// kebab or is already in use, a `--renumber` that names no existing feature directory, or the lock not taken within the timeout,
// since a lock held so long means a hung process. A number main holds twice is reported on every claim and moved only by
// `--renumber` (`make claim RENUMBER=specs/open/features/NNN-slug`), because which of the two moves is a person's decision.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_check_rounds::checks::resolved;
use karo_gate_core::record::args::{parse_with, Spec};
use karo_gate_core::record::repo::{flock_within, mirror_of, utc_now};
use karo_gate_core::Reply;
use karo_os::tooling_home;
use karo_records::features::lookup;
use karo_records::features::{feature_dirs, py_name, py_path, splitlines};
use karo_text::layout;
use karo_text::py_text::{fmt_g, py_float_text, repr, strip};
use karo_text::pyjson::{dumps, py_str};
use serde_json::{json, Value};

use crate::{raised, read_strict, reply};

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A slug names the directory made, so nothing may follow it, a final newline included.
static SLUG: LazyLock<Regex> = LazyLock::new(|| re(r"^[a-z0-9]+(?:-[a-z0-9]+)*\z"));
// One newline at the end of a name already on disk is allowed, and only ASCII digits make a number.
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| re(r"^([0-9]{3,})-(.+)\n?\z"));
const LEDGER_NAME: &str = "feature-numbers.jsonl";
const LOCK_NAME: &str = "feature-numbers.lock";
const USAGE: &str = "usage: karo-gate claim [-h] [--renumber FEATURE_DIR] [--dry-run] [--root ROOT] [--main MAIN] [--lock-timeout LOCK_TIMEOUT] [slug]\n";

// Why a claim stopped: a refusal (exit 2, nothing written) or an unexpected failure (exit 1).
enum Stop {
    Refusal(String),
    Raised(String),
}

fn raise<E: std::fmt::Display>(e: E) -> Stop {
    Stop::Raised(e.to_string())
}

// The folder a new feature is written in, from the root of its tree. The one lookup answers it, so that every tool
// agrees on the layout.
fn home_of() -> String {
    lookup::home(lookup::Kind::Feature)
}

// `(number, name)` of a `NNN-<slug>` name.
fn numbered(name: &str) -> Option<(i128, String)> {
    let caps = NUMBERED.captures(name).ok()??;
    Some((caps[1].parse().ok()?, name.to_owned()))
}

// `(number, name)` for every feature directory of `specs`, whether it stands directly there or under `open/features/` or
// `closed/features/`, in name order; nothing when `specs` does not exist.
fn numbered_dirs(specs: &Path) -> Vec<(i128, String)> {
    let mut names: Vec<String> = feature_dirs(specs).iter().map(|d| py_name(d)).collect();
    names.sort();
    names.iter().filter_map(|n| numbered(n)).collect()
}

// The numbered features of the mirror's fetched `origin/main`. A mirror without that ref contributes nothing.
// NAMES MAIN: a feature's number is taken on any branch or tree
fn origin_main_dirs(mirror: &Path) -> Vec<(i128, String)> {
    let at = lookup::At::Rev(mirror, "origin/main");
    let listed = lookup::features(at, lookup::Which::All).unwrap_or_default();
    listed.iter().filter_map(|f| numbered(&f.name)).collect()
}

// A ledger row's number: an integer as it is, a float cut to its whole part, a bool as one or zero, a string by the number it
// writes.
fn py_int(v: &Value) -> Result<i128, String> {
    match v {
        Value::Bool(b) => Ok(i128::from(*b)),
        Value::Number(n) => n.as_i64().map(i128::from).map_or_else(
            #[expect(
                clippy::cast_possible_truncation,
                reason = "Python's int() of a float truncates it"
            )]
            || Ok(n.as_f64().unwrap_or(0.0).trunc() as i128),
            Ok,
        ),
        Value::String(s) => {
            let t = strip(s).replace('_', "");
            t.parse().map_err(|_| {
                format!(
                    "ValueError: invalid literal for int() with base 10: {}",
                    repr(s)
                )
            })
        }
        _ => Err(
            "TypeError: int() argument must be a string, a bytes-like object or a real number"
                .to_owned(),
        ),
    }
}

// Every ledger row's `(number, name)`. A torn line is skipped, and so is an object, a list or a string that does not hold
// `number`. A list or a string that does hold it, and any other value, is an error.
fn ledger(path: &Path) -> Result<Vec<(i128, String)>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for line in splitlines(&read_strict(path)?) {
        // a torn line is not a reason to refuse every future claim
        let Ok(row) = serde_json::from_str::<Value>(strip(line)) else {
            continue;
        };
        let holds = match &row {
            Value::Object(m) => m.contains_key("number"),
            Value::Array(a) => a.iter().any(|v| v == "number"),
            Value::String(s) => s.contains("number"),
            _ => {
                return Err(format!(
                    "TypeError: argument of type '{}' is not iterable",
                    kind(&row)
                ))
            }
        };
        if !holds {
            continue;
        }
        let Value::Object(m) = &row else {
            return Err(format!(
                "TypeError: {} indices must be integers or slices, not str",
                kind(&row)
            ));
        };
        let n = py_int(&m["number"])?;
        let slug = m.get("slug").map_or_else(String::new, py_str);
        out.push((n, format!("{n:03}-{slug}")));
    }
    Ok(out)
}

// A JSON value's type by the name Python gives it, which this tool's error messages use.
fn kind(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

// Each source's name and the `(number, name)`s it holds.
type Sources = Vec<(&'static str, Vec<(i128, String)>)>;

// Every source by its name, main's first, where [`claim`] looks for a number held twice. Read under the lock.
// NAMES MAIN: a feature's number is taken on any branch or tree
fn collect(root: &Path, mirror: &Path) -> Result<Sources, String> {
    let mut trees = Vec::new();
    let mut seen = BTreeSet::new();
    // an unpushed claim may stand in any tree
    let mut each: Vec<PathBuf> = std::fs::read_dir(mirror.join(layout::WORKTREES))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    each.sort();
    for tree in each.into_iter().filter(|t| t.is_dir()) {
        seen.insert(resolved(&tree));
        trees.extend(numbered_dirs(&tree.join("specs")));
    }
    if !seen.contains(root) && root != mirror {
        // a root outside .worktrees/ (a fixture) still counts itself
        trees.extend(numbered_dirs(&root.join("specs")));
    }
    Ok(vec![
        ("main", numbered_dirs(&mirror.join("specs"))),
        ("origin/main", origin_main_dirs(mirror)),
        ("trees", trees),
        ("ledger", ledger(&tooling_home::path(mirror, LEDGER_NAME))?),
    ])
}

// What one claim is asked.
struct Ask<'a> {
    slug: String,
    root: &'a Path,
    mirror: &'a Path,
    dry_run: bool,
    lock_timeout: f64,
    move_from: Option<PathBuf>,
}

// The claim: its directory's name, or why it stopped; `err` takes the lines it says on the way.
#[expect(
    clippy::too_many_lines,
    reason = "the Python's `claim`, one function, kept in its order"
)]
fn claim(ask: &Ask, err: &mut String) -> Result<String, Stop> {
    let (root, mirror) = (ask.root, ask.mirror);
    let mut slug = ask.slug.clone();
    let mut old_number = None;
    let moving = ask.move_from.as_deref().map(py_name);
    if let (Some(from), Some(name)) = (&ask.move_from, &moving) {
        let hit = numbered(name).filter(|_| lookup::dir_named(root, name).is_some());
        let Some((n, _)) = hit else {
            return Err(Stop::Refusal(format!(
                "{} is not an existing feature directory (its number, then its slug) in {}",
                from.display(),
                root.display()
            )));
        };
        old_number = Some(n);
        slug = NUMBERED
            .captures(name)
            .ok()
            .flatten()
            .map_or_else(String::new, |c| c[2].to_owned());
    }
    if !SLUG.is_match(&slug).unwrap_or(false) {
        return Err(Stop::Refusal(format!(
            "slug {} is not lower-case kebab (letters, digits, single hyphens - the house style)",
            repr(&slug)
        )));
    }
    if root == mirror {
        return Err(Stop::Refusal(format!(
            "{} is the MIRROR - main is the integration point, never a workspace; run this from your tree under {m}/{}/",
            root.display(),
            layout::WORKTREES,
            m = mirror.display()
        )));
    }
    let lock_path = tooling_home::path(mirror, LOCK_NAME);
    let Some(held) = flock_within(&lock_path, ask.lock_timeout).map_err(raise)? else {
        let shown = lock_path.display();
        return Err(Stop::Refusal(format!(
            "could not take the feature-number lock within {}s: {shown} is held by another process - a hung claim, not a queue; look at who holds it (fuser {shown})",
            fmt_g(ask.lock_timeout)
        )));
    };
    let sources = collect(root, mirror).map_err(raise)?;
    let mut by: BTreeMap<i128, BTreeSet<&str>> = BTreeMap::new();
    for (n, name) in &sources[0].1 {
        by.entry(*n).or_default().insert(name);
    }
    for (n, names) in by.iter().filter(|(_, v)| v.len() > 1) {
        let names: Vec<&str> = names.iter().copied().collect();
        let _ = writeln!(
            err,
            "claim-feature: WARNING - main holds {n:03} twice: {} (reported, never renumbered on a claim - spec 197 D3; `make claim RENUMBER=<the path of one>` moves it deliberately)",
            names.join(", ")
        );
    }
    let every: Vec<&(i128, String)> = sources.iter().flat_map(|(_, v)| v).collect();
    let in_use: BTreeSet<&str> = every
        .iter()
        .map(|(_, name)| name.as_str())
        .filter(|name| {
            name.split_once('-').is_some_and(|(_, s)| s == slug) && Some(*name) != moving.as_deref()
        })
        .collect();
    if !in_use.is_empty() {
        return Err(Stop::Refusal(format!(
            "slug {} is already in use: {} - a second directory with the same slug is a mistake nobody wants; pick another",
            repr(&slug),
            in_use.into_iter().collect::<Vec<_>>().join(", ")
        )));
    }
    let top = every.iter().map(|(n, _)| *n).max().unwrap_or(0);
    let name = format!("{:03}-{slug}", top + 1);
    let maxima = sources
        .iter()
        .map(|(k, v)| format!("{k}={:03}", v.iter().map(|(n, _)| *n).max().unwrap_or(0)))
        .collect::<Vec<_>>()
        .join("  ");
    if ask.dry_run {
        let _ = writeln!(err, "claim-feature: DRY RUN - next is {name}  ({maxima})");
        return Ok(name);
    }
    let mut renamed = None;
    if let Some(from) = &moving {
        // renumbered in the folder it stands in
        let old = karo_gate_core::spec_dir::dir(root, from);
        let new = old.parent().unwrap_or(root).join(&name);
        renamed = Some((lookup::place_of(&old).1, lookup::place_of(&new).1));
        let mut mv = Command::new("git");
        mv.arg("-C").arg(root).arg("mv").arg(&old).arg(&new);
        let moved = karo_os::spawn::output(&mut mv).is_ok_and(|o| o.status.success());
        if !moved {
            // untracked (a claim not yet committed): a plain rename is the same move
            std::fs::rename(&old, &new).map_err(raise)?;
        }
    } else {
        let home = root.join(home_of());
        std::fs::create_dir_all(&home).map_err(raise)?;
        std::fs::create_dir(home.join(&name)).map_err(raise)?;
    }
    let mut row =
        json!({"number": top + 1, "slug": slug, "clone": py_name(root), "utc": utc_now()});
    if let Some(n) = old_number {
        row["renumbered_from"] = json!(n);
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(tooling_home::path(mirror, LEDGER_NAME))
        .and_then(|mut f| f.write_all(format!("{}\n", dumps(&row, None, true)).as_bytes()))
        .map_err(raise)?;
    drop(held);
    if let Some((from, to)) = &renamed {
        let _ = writeln!(
            err,
            "claim-feature: renumbered {from}/ -> {to}/ in {}  ({maxima}); now fix every reference to the old number (grep for it) and commit the move",
            root.display()
        );
        return Ok(name);
    }
    let rel = format!("{}/{name}", home_of());
    let pointer = json!({"feature_directory": rel});
    tooling_home::point(root, &format!("{}\n", dumps(&pointer, Some(2), true))).map_err(raise)?;
    let _ = writeln!(
        err,
        "claim-feature: claimed {rel}/ in {}  ({maxima}); .tooling/feature.json points at it",
        root.display()
    );
    // PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted
    // PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.overflow_line
    // PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.proposed_last
    // said at the claim, before the spec is written, because the commit guard takes no feature without the GM's approval
    let _ = writeln!(
        err,
        "claim-feature: its spec.md needs the GM's approval, verbatim, on a line of its own - **Approved**: the GM, {}, \"<their words>\" - or no commit will take it (the hook {}); a successor of a feature at its task cap carries {} instead. Not approved yet? Propose it in your final message instead.",
        karo_gate_core::record::bundle::today(),
        karo_hooks::guards::feature_approval_hooks::GUARD.name,
        karo_hooks::guards::feature_approval_hooks::overflow::FORM
    );
    let _ = writeln!(err, "export SPECIFY_FEATURE={name}");
    let _ = writeln!(err, "export SPECIFY_FEATURE_DIRECTORY={rel}");
    Ok(name)
}

// The top level of the repository `cwd` stands in.
fn repo_root(cwd: &Path) -> Result<PathBuf, String> {
    let mut ask = Command::new("git");
    ask.args(["rev-parse", "--show-toplevel"]).current_dir(cwd);
    let out = karo_os::spawn::output(&mut ask).map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "subprocess.CalledProcessError: Command '['git', 'rev-parse', '--show-toplevel']' returned non-zero exit status {}.",
            out.status.code().unwrap_or(-1)
        ));
    }
    Ok(PathBuf::from(strip(&String::from_utf8_lossy(&out.stdout))))
}

// `karo-gate claim [--dry-run] [--root DIR] [--main DIR] [--lock-timeout S] [--renumber specs/open/features/NNN-slug] [--] [slug]` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    // what follows `--` is positional; the parser below takes up to one positional before it
    let (head, tail) = args
        .iter()
        .position(|a| a == "--")
        .map_or((args, &[][..]), |i| (&args[..i], &args[i + 1..]));
    let specs = [
        Spec::value("--renumber"),
        Spec::flag("--dry-run"),
        Spec::value("--root"),
        Spec::value("--main"),
        Spec::value("--lock-timeout"),
    ];
    let usage = |why: &str| {
        reply(
            String::new(),
            format!("{USAGE}karo-gate claim: error: {why}\n"),
            2,
        )
    };
    let mut parsed = match parse_with(head, &specs, 1) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    parsed.positional.extend(tail.iter().cloned());
    if parsed.positional.len() > 1 {
        return usage(&format!(
            "unrecognized arguments: {}",
            parsed.positional[1..].join(" ")
        ));
    }
    let timeout_text = parsed.text("--lock-timeout", "30.0");
    let Some(lock_timeout) = py_float_text(timeout_text) else {
        return usage(&format!(
            "argument --lock-timeout: invalid float value: {}",
            repr(timeout_text)
        ));
    };
    let slug = parsed.positional.first().cloned();
    let renumber = parsed
        .has("--renumber")
        .then(|| py_path(parsed.text("--renumber", "")));
    if slug.is_none() == renumber.is_none() {
        return reply(String::new(), "claim-feature: REFUSED - give exactly one of a slug (claim a new number) or --renumber <a feature's directory> (move an existing directory to the next number)\n".to_owned(), 2);
    }
    let root = if parsed.has("--root") {
        resolved(&cwd.join(py_path(parsed.text("--root", ""))))
    } else {
        match repo_root(cwd) {
            Ok(r) => resolved(&r),
            Err(why) => return raised("claim", String::new(), "", &why),
        }
    };
    let mirror = if parsed.has("--main") {
        resolved(&cwd.join(py_path(parsed.text("--main", ""))))
    } else {
        resolved(&mirror_of(&root))
    };
    let ask = Ask {
        slug: slug.unwrap_or_default(),
        root: &root,
        mirror: &mirror,
        dry_run: parsed.on("--dry-run"),
        lock_timeout,
        move_from: renumber,
    };
    let mut err = String::new();
    match claim(&ask, &mut err) {
        Ok(name) => reply(format!("{name}\n"), err, 0),
        Err(Stop::Refusal(why)) => reply(
            String::new(),
            format!("{err}claim-feature: REFUSED - {why}\n"),
            2,
        ),
        Err(Stop::Raised(why)) => raised("claim", String::new(), &err, &why),
    }
}

#[cfg(test)]
mod tests;
