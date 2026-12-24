// `l7r-gate close-check`: the closing check's command line. The reasons are `reviews::closing`'s, which `gm_review` asks in
// process; the command is in this crate because the push here runs its `--push` row.
//
// ```text
// close-check <feature dir>              the reasons it may not close, one a line (none: it may)
// close-check --push [<range>]           the same, for every touched feature that reads closed (origin/main...HEAD by default; at
//                                        a hand-in the working tree against the base it names)
// close-check --carries                  every carry
// close-check --write-grandfathered      the features closed now, written to scripts/gates/closed-before-375.txt
// close-check --reasons-json DIR SPECS   the reasons of DIR as JSON, its carries read under SPECS (the feature-approval guard's form)
// ```
//
// A run is recorded in the `usage_log` of the working directory's repository: `passed`, or `refused` on a non-zero exit, a usage
// error's among them. A run that ends in an error, and `--reasons-json`, record nothing. An error is exit 1 after a `Traceback`
// line, by which the feature-approval guard tells it from a refusal.

use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

use l7r_base::pyjson::dumps;
use l7r_gate_reviews::reviews::closing::{
    carries, reasons, Closing, ImplCheck, Tools, GRANDFATHERED,
};
use l7r_records::features::{py_path, state};
use serde_json::Value;

use crate::Reply;

// The name the usage log records a run under (`scripts/tool-registry.json`).
const USAGE_LOG_TOOL: &str = "close_check";

const USAGE: &str = "    close_check.py <feature dir>        the reasons it may not close, one a line (none: it may)
    close_check.py --push <range>       the same, for every touched feature that reads closed
    close_check.py --carries            every carry, with whether it is met

";

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// `p` made absolute from `cwd`: each link that exists is followed, and a part that does not exist is taken as written.
fn resolve(p: &str, cwd: &Path) -> PathBuf {
    let mut out = PathBuf::from("/");
    for c in cwd.join(p).components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(n) => {
                out.push(n);
                if let Ok(real) = std::fs::canonicalize(&out) {
                    out = real;
                }
            }
            _ => {}
        }
    }
    out
}

// Each directory's state by `make open-features`'s one rule, all of them before any reason is asked.
fn states(dirs: &[PathBuf]) -> Result<Vec<String>, String> {
    dirs.iter()
        .map(|d| state(d).map_err(|e| format!("open-features --each-state: {}: {e}", d.display())))
        .collect()
}

// The directories of `dirs` that read closed by the state rule, in order.
fn closed_of(dirs: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    Ok(dirs
        .iter()
        .zip(states(dirs)?)
        .filter(|(_, s)| s == "closed")
        .map(|(d, _)| d.clone())
        .collect())
}

// Every touched feature that reads closed by the state rule and may not close.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks
fn push_reasons(tools: &Tools, root: &Path, range: &str) -> Result<Closing, String> {
    let dirs: Vec<PathBuf> = crate::plan::touched_features(root, range)
        .into_iter()
        .map(|name| root.join(name))
        .filter(|d| d.is_dir())
        .collect();
    reasons(tools, &root.join("specs"), &closed_of(&dirs)?)
}

// What each of `dirs` (feature directories of the tree at `root`) owes its closing where it reads closed: each directory that owes,
// with its reasons, in order. The features exempt from the check are those `root`'s own list names.
//
// It asks what the push's closing row asks, so that a filing that would put an owing feature on `staging` is refused itself, and
// not the batch whose push would be the first to ask.
//
// # Errors
// A directory whose state cannot be read, or what the check raised.
pub fn closing_owed(
    root: &Path,
    dirs: &[PathBuf],
    impl_check: ImplCheck,
) -> Result<Vec<(PathBuf, Vec<String>)>, String> {
    let closed = closed_of(dirs)?;
    let tools = Tools {
        tree: root,
        impl_check,
    };
    let found = reasons(&tools, &root.join("specs"), &closed)?;
    Ok(closed
        .into_iter()
        .zip(found.each)
        .filter(|(_, r)| !r.is_empty())
        .collect())
}

// Writes the list of the features the check skips: those closed as it runs. It is meant for the commit that brought the
// check in, since a later run would exempt every feature closed after it too.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.earlier_closed_exempt
fn write_grandfathered(tools: &Tools, specs: &Path) -> Result<usize, String> {
    // the features of either folder layout; a spec root that cannot be read is an error, not an empty list
    if specs.is_dir() {
        std::fs::read_dir(specs).map_err(|e| format!("OSError: {e}: {}", specs.display()))?;
    }
    let mut dirs: Vec<PathBuf> = l7r_records::features::feature_dirs(specs);
    dirs.sort_by_key(|d| l7r_gate_core::spec_dir::name(d));
    let names: Vec<String> = dirs
        .iter()
        .zip(states(&dirs)?)
        .filter(|(_, s)| s == "closed")
        .map(|(d, _)| {
            d.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let path = tools.tree.join(GRANDFATHERED);
    std::fs::write(&path, names.join("\n") + "\n")
        .map_err(|e| format!("OSError: {e}: {}", path.display()))?;
    Ok(names.len())
}

// The range `--push` asks: the one named; else at a hand-in the base it names (`l7r_gate_core::delta_base`), whose diff is the
// working tree's, since the work applied on that base is not committed yet; else the branch work is compared with, to HEAD.
fn push_range(args: &[String], root: &Path) -> String {
    args.get(1)
        .cloned()
        .or_else(|| l7r_gate_core::delta_base::named(root))
        .unwrap_or_else(|| l7r_gate_core::delta_base::range(root))
}

// What the command prints and its exit, or the error it ended in.
fn main(args: &[String], tools: &Tools, cwd: &Path) -> Result<Reply, String> {
    let root = resolve(".", cwd);
    let found = match args.first().map(String::as_str) {
        Some("--push") => push_reasons(tools, &root, &push_range(args, &root))?,
        Some("--carries") => {
            let mut listed = String::new();
            for (decl, sc, n, key) in carries(&root.join("specs"))? {
                let _ = writeln!(listed, "{decl} {sc} -> {n} `{key}`");
            }
            return Ok(reply(listed, String::new(), 0));
        }
        Some("--write-grandfathered") => {
            let n = write_grandfathered(tools, &root.join("specs"))?;
            return Ok(reply(
                format!("close-check: {n} feature(s) closed before the check\n"),
                String::new(),
                0,
            ));
        }
        Some(one) if args.len() == 1 => {
            let d = resolve(one, cwd);
            // its spec root, in either folder layout
            let specs = l7r_gate_core::spec_dir::tree_of(&d).1;
            reasons(tools, &specs, &[d])?
        }
        _ => return Ok(reply(String::new(), USAGE.to_owned(), 2)),
    };
    let found_all = found.each.concat();
    let code = i32::from(!found_all.is_empty());
    Ok(reply(
        found_all.iter().flat_map(|f| [f.as_str(), "\n"]).collect(),
        String::new(),
        code,
    ))
}

// The reply to an error, in the form of a Python traceback: what the implementation check said comes first, and the last line of
// `why` closes the command's own trace.
fn raised(why: &str) -> Reply {
    let (said, last) = why.rsplit_once('\n').map_or(("", why), |(s, l)| (s, l));
    let said = if said.is_empty() {
        String::new()
    } else {
        format!("{said}\n")
    };
    reply(
        String::new(),
        format!("{said}Traceback (most recent call last):\n  l7r-gate close-check\n{last}\n"),
        1,
    )
}

// `l7r-gate close-check ...` in `cwd`, with the tools of `tools`.
#[must_use]
pub fn cli_in(args: &[String], tools: &Tools, cwd: &Path) -> Reply {
    if args.len() == 3 && args[0] == "--reasons-json" {
        let d = py_path(&args[1]);
        return match reasons(tools, &py_path(&args[2]), &[d]) {
            Ok(mut found) => {
                let list = found.each.pop().unwrap_or_default();
                let value = Value::from(list);
                reply(format!("{}\n", dumps(&value, None, true)), String::new(), 0)
            }
            Err(why) => raised(&why),
        };
    }
    match main(args, tools, cwd) {
        Ok(r) => {
            crate::stamp::record_for(
                cwd,
                USAGE_LOG_TOOL,
                if r.code == 0 { "passed" } else { "refused" },
            );
            r
        }
        Err(why) => raised(&why),
    }
}

// What feature `d` owes its close check: the reasons `close-check <d>` prints, the exempt features those that the gate's own tree
// lists (`L7R_GATE_TREE`), else the tree holding `d`. The gate hands this to the state rule (`features::ask_close_check`), which
// asks it of a feature whose only open box is the GM review, so that such a feature reads closed only where the push would let it
// close.
//
// # Errors
// What the check raised.
pub fn owed(d: &Path, impl_check: ImplCheck) -> Result<Vec<String>, String> {
    // its tree and spec root, in either folder layout
    let (home, specs) = l7r_gate_core::spec_dir::tree_of(d);
    let tree = std::env::var_os("L7R_GATE_TREE").map_or(home, PathBuf::from);
    let tools = Tools {
        tree: &tree,
        impl_check,
    };
    Ok(reasons(&tools, &specs, &[d.to_path_buf()])?.each.concat())
}

// `l7r-gate close-check ...` in the working directory, the exempt features those that the gate's own tree lists (`L7R_GATE_TREE`).
// The binary hands in `impl_check`, the implementation check, because it lives in the `claims` crate, which this one does not build
// on.
#[must_use]
pub fn cli(args: &[String], impl_check: ImplCheck) -> Reply {
    let cwd = std::env::current_dir().unwrap_or_default();
    let tree = std::env::var_os("L7R_GATE_TREE").map_or_else(|| cwd.clone(), PathBuf::from);
    let tools = Tools {
        tree: &tree,
        impl_check,
    };
    cli_in(args, &tools, &cwd)
}

#[cfg(test)]
mod tests;
