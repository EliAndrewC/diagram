// `make quick`'s checks over what `make task-add` wrote. Each check line is read from `make -n quick`, so that the recipe stays the one
// list, and run as its own process to its own end, side by side.
//
// A task line that breaks a check is best refused as it is filed and not at the landing. `make quick` itself would not do: it stops at
// its first red, so a check already red would hide the line's own failure in a later one, and `make -i quick` would still stamp quick
// green.
//
// A FAILURE is a check's exit (`failed (exit N)`) and each non-blank line it prints, its line and column numbers masked ([`mask`]), since
// the box shifts every later finding of the file it is put in. The failures are compared as a multiset: one that the run with the filing
// has and the run without it lacks is the filing's, whatever else is red.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::delta_base;
use karo_os::spawn;

use crate::re;

// The line that would stamp quick green, set aside by a text of its own. Every line of the recipe but this one, the closing `printf`,
// [`UNREAD`] and a [`RECURSION`] is run, so that a check added to quick is run here with nothing to update. A list of the checks that
// cannot read what task-add writes would save time but go stale in silence as a check's inputs change.
const STAMP: &str = "state write green-local";

// A line that runs make itself. `make -n` runs such a line to list its sub-make's lines after it, so it is no check but the wrapper of
// checks that are listed in their own right (`quick` is `$(MAKE) _quick`, timed). Run as a check, it would run every check a second time,
// one after another, and with them the [`STAMP`] and the [`UNREAD`] check.
static RECURSION: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|[;&|]\s*)(?:\S*/)?make\s"));

// The one CHECK set aside, by a text of its own line: the building programs page's staleness check. It reads nothing a filing writes, and
// a filing runs it on the tree's own `l7r-building-maps`, which may be older than the page and so red for no fault of the tree. The landing's
// `make quick` builds the tool and runs the check afresh.
const UNREAD: &str = "building-maps building-programs";

// A location's numbers: `:12`, `:12:3`, `line 12`, `lines 12`.
static LOCATION: LazyLock<Regex> = LazyLock::new(|| re(r"(?::[0-9]+)+|\blines? [0-9]+"));

// A recipe line's continuation: the backslash, the newline and the next line's indent.
static CONTINUED: LazyLock<Regex> = LazyLock::new(|| re(r"[ \t]*\\\n[ \t]*"));

// The gate launcher's prefix of a check line, which a failure's name shortens.
const LAUNCHER: &str = "\"$(git rev-parse --show-toplevel)/scripts/gates/karo-gate.sh\" ";

// One failure: the check's line as [`shown`] gives it, and one line it printed, or its exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Failure {
    check: String,
    finding: String,
}

impl Failure {
    fn key(&self) -> String {
        format!("{}\0{}", self.check, mask(&self.finding))
    }

    pub(super) fn shown(&self) -> String {
        format!("  {}: {}\n", self.check, self.finding)
    }
}

pub(super) fn mask(finding: &str) -> String {
    LOCATION
        .replace_all(finding, |c: &fancy_regex::Captures<'_>| {
            if c[0].starts_with(':') {
                ":#".to_owned()
            } else {
                format!("{} #", c[0].split(' ').next().unwrap_or("line"))
            }
        })
        .into_owned()
}

// The check lines of `make -n quick` in `root`, a line continued by a backslash read as one; the error when make cannot list them. The
// parent make's flags are not handed down, since they would change what is listed.
pub(super) fn lines(root: &Path) -> Result<Vec<String>, String> {
    // `TIMED` is given as the bare command: `make -n` runs a recursive line for real, so the timing around `$(MAKE) _quick` would log a
    // `quick` Phase line for every listing; `FROM_PREFLIGHT` leaves out the judgment of quick's own time, which is no check of what is written
    let mut listing = Command::new("make");
    listing
        .args([
            "-n",
            "--no-print-directory",
            "quick",
            "TIMED=$(3)",
            "FROM_PREFLIGHT=1",
        ])
        .current_dir(root)
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL");
    let out = spawn::output(&mut listing).map_err(|e| format!("make -n quick: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "make -n quick: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = CONTINUED
        .replace_all(&String::from_utf8_lossy(&out.stdout), " ")
        .into_owned();
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| {
            !l.is_empty()
                && !l.starts_with("printf ")
                && !l.contains(STAMP)
                && !l.contains(UNREAD)
                && !RECURSION.is_match(l).unwrap_or(false)
        })
        .map(str::to_owned)
        .collect())
}

// PROCESS: WORK_COMPARED_WITH_DEVELOP.handed_in_from_staging
// The failures of the lines run in `root`, side by side, each to its own end. A check that reads a delta is told to judge only what
// `staging` lacks (`delta_base::unchecked`): what stands there was checked as it was handed in or filed, and to judge everything
// since `develop` again would cost a small filing minutes of CPU time.
pub fn run(root: &Path, lines: &[String]) -> Vec<Failure> {
    let base = delta_base::unchecked(root).map(|b| (delta_base::VAR, b));
    let started: Vec<_> = lines
        .iter()
        .map(|line| {
            let mut check = Command::new("sh");
            check
                .args(["-c", line])
                .envs(base.clone())
                .current_dir(root);
            (shown(line), spawn::started(&mut check))
        })
        .collect();
    let mut failures = Vec::new();
    for (check, child) in started {
        let out = child.and_then(spawn::Started::ended);
        failures.extend(failed(&check, out));
    }
    failures
}

fn shown(line: &str) -> String {
    line.replace(LAUNCHER, "karo-gate ")
}

// The run without what was filed, after `with`, the run with it. It asks only the lines red in `with`, since a check that was green with
// the filing has no failure for [`introduced`] to compare.
pub(super) fn again(root: &Path, lines: &[String], with: &[Failure]) -> Vec<Failure> {
    let red: Vec<String> = lines
        .iter()
        .filter(|l| with.iter().any(|f| f.check == shown(l)))
        .cloned()
        .collect();
    run(root, &red)
}

// A finished check's failures: none when it passed.
fn failed(check: &str, out: std::io::Result<Output>) -> Vec<Failure> {
    let one = |finding: String| Failure {
        check: check.to_owned(),
        finding,
    };
    let out = match out {
        Ok(out) if out.status.success() => return Vec::new(),
        Ok(out) => out,
        Err(e) => return vec![one(format!("could not run: {e}"))],
    };
    let exit = out
        .status
        .code()
        .map_or_else(|| "killed by a signal".to_owned(), |c| format!("exit {c}"));
    let mut all = vec![one(format!("failed ({exit})"))];
    for stream in [&out.stdout, &out.stderr] {
        all.extend(
            String::from_utf8_lossy(stream)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| one(l.to_owned())),
        );
    }
    all
}

// The failures of `with` that `without` does not account for, as a multiset of masked findings.
pub(super) fn introduced(with: &[Failure], without: &[Failure]) -> Vec<Failure> {
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for f in without {
        *left.entry(f.key()).or_default() += 1;
    }
    with.iter()
        .filter(|f| {
            let count = left.entry(f.key()).or_default();
            let added = *count == 0;
            *count = count.saturating_sub(1);
            added
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests;
