// `karo-gate close-check`: the closing check's command line. The reasons are `reviews::closing`'s, which `gm_review` asks in
// process; the command is in this crate because the push here runs its `--push` row.
//
// ```text
// close-check <feature dir>              the reasons it may not close, one a line (none: it may)
// close-check --push [<range>]           the same, for every touched feature that reads closed (origin/main...HEAD by default; at
//                                        a hand-in the working tree against the base it names)
// close-check --carries                  every carry
// close-check --reasons-json DIR SPECS   the reasons of DIR as JSON, its carries read under SPECS (the feature-approval guard's form)
// ```
//
// A run is recorded in the `usage_log` of the working directory's repository: `passed`, or `refused` on a non-zero exit, a usage
// error's among them. A run that ends in an error, and `--reasons-json`, record nothing. An error is exit 1 after a `Traceback`
// line, by which the feature-approval guard tells it from a refusal.

use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

use karo_gate_reviews::reviews::closing::{carries, reasons, Closing, ImplCheck};
use karo_records::features::{py_path, state};
use karo_text::pyjson::dumps;
use serde_json::Value;

use crate::Reply;

// The name the usage log records a run under (`rust/gate/crates/checks/tool-registry.json`).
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
fn push_reasons(impl_check: ImplCheck, root: &Path, range: &str) -> Result<Closing, String> {
    let dirs: Vec<PathBuf> = crate::plan::touched_features(root, range)
        .into_iter()
        .map(|name| root.join(name))
        .filter(|d| d.is_dir())
        .collect();
    reasons(impl_check, &root.join("specs"), &closed_of(&dirs)?)
}

// What each of `dirs` (feature directories of the tree at `root`) owes its closing where it reads closed: each directory that owes,
// with its reasons, in order.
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
    let found = reasons(impl_check, &root.join("specs"), &closed)?;
    Ok(closed
        .into_iter()
        .zip(found.each)
        .filter(|(_, r)| !r.is_empty())
        .collect())
}

// The range `--push` asks: the one named; else at a hand-in the base it names (`karo_gate_core::delta_base`), whose diff is the
// working tree's, since the work applied on that base is not committed yet; else the branch work is compared with, to HEAD.
fn push_range(args: &[String], root: &Path) -> String {
    args.get(1)
        .cloned()
        .or_else(|| karo_gate_core::delta_base::named(root))
        .unwrap_or_else(|| karo_gate_core::delta_base::range(root))
}

// What the command prints and its exit, or the error it ended in.
fn main(args: &[String], impl_check: ImplCheck, cwd: &Path) -> Result<Reply, String> {
    let root = resolve(".", cwd);
    let found = match args.first().map(String::as_str) {
        Some("--push") => push_reasons(impl_check, &root, &push_range(args, &root))?,
        Some("--carries") => {
            let mut listed = String::new();
            for (decl, sc, n, key) in carries(&root.join("specs"))? {
                let _ = writeln!(listed, "{decl} {sc} -> {n} `{key}`");
            }
            return Ok(reply(listed, String::new(), 0));
        }
        Some(one) if args.len() == 1 => {
            let d = resolve(one, cwd);
            // its spec root, open or closed
            let specs = karo_gate_core::spec_dir::tree_of(&d).1;
            reasons(impl_check, &specs, &[d])?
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
        format!("{said}Traceback (most recent call last):\n  karo-gate close-check\n{last}\n"),
        1,
    )
}

// `karo-gate close-check ...` in `cwd`, with the implementation check `impl_check`.
#[must_use]
pub fn cli_in(args: &[String], impl_check: ImplCheck, cwd: &Path) -> Reply {
    if args.len() == 3 && args[0] == "--reasons-json" {
        let d = py_path(&args[1]);
        return match reasons(impl_check, &py_path(&args[2]), &[d]) {
            Ok(mut found) => {
                let list = found.each.pop().unwrap_or_default();
                let value = Value::from(list);
                reply(format!("{}\n", dumps(&value, None, true)), String::new(), 0)
            }
            Err(why) => raised(&why),
        };
    }
    match main(args, impl_check, cwd) {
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

// What feature `d` owes its close check: the reasons `close-check <d>` prints. The gate hands this to the state rule (`features::ask_close_check`), which
// asks it of a feature whose only open box is the GM review, so that such a feature reads closed only where the push would let it
// close.
//
// # Errors
// What the check raised.
pub fn owed(d: &Path, impl_check: ImplCheck) -> Result<Vec<String>, String> {
    // its spec root, open or closed
    let specs = karo_gate_core::spec_dir::tree_of(d).1;
    Ok(reasons(impl_check, &specs, &[d.to_path_buf()])?
        .each
        .concat())
}

// `karo-gate close-check ...` in the working directory.
// The binary hands in `impl_check`, the implementation check, because it lives in the `claims` crate, which this one does not build
// on.
#[must_use]
pub fn cli(args: &[String], impl_check: ImplCheck) -> Reply {
    let cwd = std::env::current_dir().unwrap_or_default();
    cli_in(args, impl_check, &cwd)
}

#[cfg(test)]
mod tests;
