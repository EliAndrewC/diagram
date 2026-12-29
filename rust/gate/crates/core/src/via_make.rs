// The refusal of a command that does not run under this project's make.

use std::path::{Path, PathBuf};

use crate::Reply;

const MAKE_COMMS: [&str; 3] = ["make", "gmake", "remake"];
const FLAGS: [&str; 3] = ["-f", "--file", "--makefile"];

// What this check reads of the process table, so that a test can give it any tree.
pub trait Procs {
    // Every pid from this process up to the top, nearest first.
    fn ancestry(&self) -> Vec<u32>;
    fn comm(&self, pid: u32) -> String;
    fn cwd(&self, pid: u32) -> String;
    fn cmdline(&self, pid: u32) -> Vec<String>;
}

pub struct Live;

// The parent named by a `/proc/<pid>/stat`: after the last `)`, since a process's name may itself hold spaces or parentheses.
fn parent_of(stat: &str) -> Option<u32> {
    stat.rsplit_once(") ")?
        .1
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

impl Procs for Live {
    fn ancestry(&self) -> Vec<u32> {
        let mut out = Vec::new();
        let mut pid = std::process::id();
        while let Some(parent) = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .as_deref()
            .and_then(parent_of)
            .filter(|_| pid > 1)
        {
            out.push(pid);
            pid = parent;
        }
        out
    }

    fn comm(&self, pid: u32) -> String {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        stat.split_once('(')
            .and_then(|(_, r)| r.rsplit_once(')'))
            .map_or_else(String::new, |(c, _)| c.to_owned())
    }

    fn cwd(&self, pid: u32) -> String {
        std::fs::read_link(format!("/proc/{pid}/cwd"))
            .map_or_else(|_| String::new(), |p| p.to_string_lossy().into_owned())
    }

    fn cmdline(&self, pid: u32) -> Vec<String> {
        let raw = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        raw.split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect()
    }
}

fn inside(path: &str, repo: &Path) -> bool {
    !path.is_empty() && lexical(Path::new(path)).starts_with(repo)
}

// A path with `.` and `..` resolved without touching the disk.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

// Is this make driven by a makefile outside the repository? A check of the ancestors alone accepts `make -f /tmp/evil.mk`: that make
// really is the parent, but it is not this project's.
fn foreign_makefile(argv: &[String], make_cwd: &str, repo: &Path) -> bool {
    let outside = |value: &str| {
        !value.is_empty() && !inside(&Path::new(make_cwd).join(value).to_string_lossy(), repo)
    };
    for (at, arg) in argv.iter().enumerate() {
        if FLAGS.contains(&arg.as_str()) {
            return outside(argv.get(at + 1).map_or("", String::as_str));
        }
        if let Some(value) = FLAGS
            .iter()
            .find_map(|f| arg.strip_prefix(&format!("{f}=")))
        {
            return outside(value);
        }
        if arg.starts_with("-f") && !arg.starts_with("--") && arg.len() > 2 {
            return outside(&arg[2..]);
        }
    }
    false
}

// (is this process under this project's make, why not).
pub fn compute(procs: &dyn Procs, repo: &Path) -> (bool, &'static str) {
    let mut saw_make = false;
    for pid in procs.ancestry() {
        if !MAKE_COMMS.contains(&procs.comm(pid).as_str()) {
            continue;
        }
        saw_make = true;
        let cwd = procs.cwd(pid);
        if inside(&cwd, repo) && !foreign_makefile(&procs.cmdline(pid), &cwd, repo) {
            return (true, "");
        }
    }
    if saw_make {
        (
            false,
            "a make was found in the process tree, but it does not belong to this repository",
        )
    } else {
        (false, "not invoked through make")
    }
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
// The refusal for `operation`, or None under this project's make; a refusal that does not say what to run instead is a bug.
pub fn refusal(procs: &dyn Procs, repo: &Path, operation: &str, target: &str) -> Option<String> {
    let (ok, why) = compute(procs, repo);
    (!ok).then(|| format!("\n\x1b[1mREFUSED: {operation} was not run through make.\x1b[0m\n\n  {why}.\n\n  Run this instead:  \x1b[1mmake {target}\x1b[0m\n\n    Every operation in this project goes through a make target, so the expensive ones can ask\n    whether the cheap one would do first:\n\n        make quick        lint, types, and every test that does not roll a map\n        make help         every operation, with what it does\n        make done         the full gate, NOT the quick check\n\n    "))
}

// THE OPERATIONS THAT ASK BEFORE THEY RUN: the first words of a gate command, or a verb and the flag that has it write, and the make
// target that runs it. Each compiles or
// tests the tree, or writes the project's own state, and only make recipes start it. A command that the hooks, the scripts, the
// lane's runner or an agent's contract starts with no make above it is not here (`docs/process/EVERYTHING_RUNS_THROUGH_MAKE/why.md`);
// `rust/gate/src/tests/operations.rs` names each verb left out, and `make-forms.json` of this crate each form of a verb that is here in
// part, so that a new one is put on one side or the other; `rustc/tests/operations.rs` does so for the Rust checks' commands.
pub const OPERATIONS: &[(&str, &str)] = &[
    ("rust test", "rust-test"),
    ("rust test-counters", "counters-inert"),
    ("rust lint", "lint-fix"),
    ("rust cover", "crate-checks"),
    ("rust format", "format"),
    ("tick", "tick"),
    ("task-start", "task-start"),
    ("task-unstart", "task-unstart"),
    ("task-withdraw", "task-withdraw"),
    ("task-move", "task-move"),
    ("task-tag", "task-tag"),
    ("set-down", "set-down"),
    ("phase-read allow", "phase-read"),
    ("pool-hold", "pool-hold"),
    ("pool-pause", "pool-pause"),
    ("pool-resume", "pool-resume"),
    ("pool-run", "pool-run"),
    ("designate", "designate"),
    ("feature-rank", "feature-rank"),
    ("prioritize", "prioritize"),
    ("paperwork-tree make", "paperwork-tree"),
    ("paperwork-tree drop", "paperwork-tree-drop"),
    ("project-add", "project-add"),
    ("checks-close", "check-closed"),
    ("gm-review question", "gm-question"),
    ("gm-review escalated", "gm-escalated"),
    ("gm-review answered", "gm-answered"),
    ("gm-review seen", "gm-seen"),
    ("gm-review overtaken", "gm-overtaken"),
    ("gm-review reviewed", "gm-reviewed"),
    ("gm-review reviewed-row", "gm-reviewed"),
    ("gm-review accept", "accept"),
    ("research-claims claim", "research-claim"),
    ("research-claims move", "research-claims-move"),
    ("budget-change set", "budget-set"),
    ("budget-change sheets", "budget-sheets"),
    ("budget-change change", "budget-change"),
    ("budget-change accept", "budget-accept"),
    ("budget-change program", "budget-program"),
    ("coord append", "append"),
    ("rust test-no-counters", "counters-inert"),
    ("rust test-times", "test-times"),
    ("rust under-load", "under-load"),
    ("rust check", "builder-checks"),
    ("rust dead", "static"),
    ("pool map", "map"),
    ("pool maps", "maps"),
    ("cohort seeds", "cohort-seeds"),
    ("diff-run", "diff-run"),
    ("claim", "claim"),
    ("research-backlog --file", "research-backlog"),
    ("impl-check --file", "impl-check"),
    ("builder-tree take", "builder-tree"),
    ("builder-tree release", "builder-tree-release"),
    ("builder-tree adopt", "builder-tree-adopt"),
    ("builder-tree drop", "builder-tree-drop"),
    ("builder-tree pause", "layout-pause"),
    ("builder-tree unpause", "layout-unpause"),
    ("arbiter ruled", "arbiter-ruled"),
    ("arbiter nit", "arbiter-nit"),
    ("arbiter ask", "arbiter-ask"),
    ("arbiter fix", "arbiter-fix-done"),
    ("plan decide", "decide"),
    ("plan archive", "plan-archive"),
    ("plan split", "archive-split"),
    ("plan plan-split", "plan-split"),
    ("plan request-split", "request-split"),
    ("plan approach", "approach-withdraw"),
    ("plan hand-fix", "hand-fix"),
    ("plan procedure-take", "procedure-take"),
    ("plan procedure-sort", "procedure-sort"),
    ("plan procedure-apply", "procedure-apply"),
    ("plan procedure-close", "procedure-close"),
    ("plan speed-aims keep", "speed-aims"),
    ("lane hold", "lane-hold"),
    ("lane release", "lane-release"),
    ("lane eject", "lane-eject"),
    ("lane moot", "repair-moot"),
    ("lane tier-carry", "tier-carry"),
    ("lane develop-fix", "develop-fix"),
    ("lane promotion-mend", "promotion-mend"),
    ("record apply-edits", "apply-edits"),
    ("record fragment-move", "fragment-move"),
    ("record reserve", "reserve"),
    ("record found close", "found-close"),
    ("record access-tags set", "access-tags"),
    ("record sources outcome", "source-outcome"),
    ("record sources import", "sources-import"),
    ("record downloads ingest", "downloads-ingest"),
    ("record downloads sync", "downloads-sync"),
    ("record downloads tag", "downloads-tag"),
    ("record downloads add", "download-add"),
    ("record uncited set", "uncited"),
    ("record uncited cite", "cite-uncited"),
    ("reviews checkpoint switch off", "step-back-off"),
    ("reviews checkpoint switch on", "step-back-on"),
    ("reviews coverage-checked", "coverage-checked"),
    ("reviews note-mark", "note-mark"),
    ("reviews discharge", "review-discharge"),
    ("lane start", "lane-start"),
    ("lane stop", "lane-stop"),
    ("lane end", "lane-end"),
    ("lane run-stop", "run-stop"),
    ("lane builders-start", "builders-start"),
    ("lane restart-override", "restart-override"),
    ("lane setting-filed", "tiers"),
    ("lane tiers set", "tiers"),
    ("lane review record", "tier-review"),
    ("lane review fixed", "tier-review"),
    ("lane desk", "desk"),
    ("lane quiet-job", "quiet-job"),
    ("lane spec-cycle", "spec-cycle"),
    ("lane watchdog stop", "watchdog-stop"),
    ("lane watchdog restart", "watchdog-restart"),
    ("builder-tree landed", "builder-tree-release"),
    ("builder-tree close-out", "procedure-hold"),
    ("builder-tree close-out-free", "procedure-free"),
    ("builder-tree layout move", "layout-move"),
    ("builder-tree layout restore", "layout-restore"),
    ("plan record", "plan-verdict"),
    ("plan record-task", "plan-verdict"),
    ("plan record-task-second", "plan-verdict"),
    ("plan record-rule", "plan-verdict"),
    ("plan record-blocks", "plan-verdict"),
    ("plan arbiter-accept", "plan-verdict"),
    ("claims record", "claims-checked"),
    ("claims triaged", "claims-triaged"),
    ("claims carry", "claims-carry"),
    ("claims known", "claims-known"),
    ("claims backfill", "claims-backfill"),
    ("claims backfill-sections", "claims-backfill-sections"),
    ("claims rekey", "claims-rekey"),
    ("claims refingerprint", "claims-refingerprint"),
    ("claims accept", "arbiter-ruled"),
    ("record record-owed --answer", "record-checked"),
    ("record modal-triage record", "modal-triaged"),
    ("record archive url", "archive"),
    ("record archive inbox", "archive-inbox"),
    ("record archive consulted", "archive-sources"),
    ("record archive backfill", "archive-sources"),
    ("record archive gm-copies", "archive-sources"),
    ("record sources mark-filled", "record"),
    ("record attempts add", "source-outcome"),
    ("record semantic build", "semantic-index"),
    ("record site", "record"),
    ("record site-stale", "record"),
    ("record glossary", "glossary"),
    ("record money-conversions", "money-conversions"),
    ("record source-tags-contract", "source-tags-contract"),
    ("record uncited fetch", "uncited"),
    ("record uncited apply", "uncited"),
    ("record uncited install", "uncited"),
    ("record uncited merge", "uncited"),
    ("record uncited dedupe", "uncited"),
    ("record uncited unkeep", "uncited"),
    ("record uncited requeue", "uncited"),
    ("record uncited copy-verdicts", "uncited"),
    ("record uncited stands", "uncited"),
    ("record uncited retire-cited", "uncited"),
    ("reviews prereq accept", "review-accept"),
    ("reviews prereq fixed", "review-fixed"),
    ("reviews prereq verdict", "review-verdict"),
    ("reviews checkpoint open", "step-back"),
    ("reviews agent-sync", "agent-sync"),
    ("pool index", "pool-index"),
];

// The forms of an operation that write nothing, each read as a row of [`OPERATIONS`] is.
const ASKS: [&str; 7] = [
    "tick --land-check",
    "tick --resolve",
    "record site --check",
    "record glossary --check",
    "record money-conversions --check",
    "record source-tags-contract --check",
    "reviews agent-sync --check",
];

// The words of `args` that say which command it is: the repository it is asked for left out (`--root <dir>`, shortened as `claims` takes
// it, or `--root=<dir>`), which some recipes give before the form.
fn said(args: &[String]) -> Vec<&str> {
    let mut words = Vec::new();
    let mut rest = args.iter().map(String::as_str);
    while let Some(word) = rest.next() {
        if word.len() > 2 && "--root".starts_with(word) {
            rest.next();
        } else if !word.starts_with("--root=") && !word.starts_with("--delta-base=") {
            words.push(word);
        }
    }
    words
}

// Whether the words `said` start with `form`: a flag may stand anywhere among them, any other word stands in its place.
fn starts(said: &[&str], form: &str) -> bool {
    form.split(' ').enumerate().all(|(at, word)| {
        if word.starts_with("--") {
            said.contains(&word)
        } else {
            said.get(at) == Some(&word)
        }
    })
}

// The row of [`OPERATIONS`] that the command line `args` starts, None for any other command.
fn operation(args: &[String]) -> Option<&'static (&'static str, &'static str)> {
    let said = said(args);
    if ASKS.iter().any(|form| starts(&said, form)) {
        return None;
    }
    OPERATIONS.iter().find(|(form, _)| starts(&said, form))
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
// The reply that refuses the command line `args` where it starts an operation outside this project's make; None lets it run. The
// process table is read for an operation alone.
pub fn refused(args: &[String], procs: &dyn Procs, repo: &Path) -> Option<Reply> {
    let (words, target) = operation(args)?;
    refusal(procs, repo, &format!("l7r-gate {words}"), target).map(|stderr| Reply {
        stdout: String::new(),
        stderr,
        code: 2,
    })
}

// [`refused`] for this process, in the gate's own tree or, started without the launcher, the repository `root` names, which is asked
// for an operation alone.
pub fn refused_here(args: &[String], root: impl FnOnce() -> PathBuf) -> Option<Reply> {
    operation(args)?;
    refused(args, &Live, &crate::codeid::gate_tree(&root()))
}

#[cfg(test)]
mod tests;
