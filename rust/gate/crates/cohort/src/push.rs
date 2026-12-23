// The push's checks (feature 383, 430; feature 449 T067, from `push_checks.py` and `push_gates.py`): what each push gate judges, so a push
// whose delta holds none of it skips the gate (a push of records alone took 10.9 s, observed 2026-10-26, method: the push timed gate by
// gate), and the push's own checks in order, the first refusal printing the shell's line and ending the run. The rows still in Python
// run as their own processes until their tasks port them (`ask:449-T067-scope`); a passing self-test is kept per version of `scripts/`, and a
// Rust one per gate binary too (T109).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_base::log::{write as log_write, Entry};
use l7r_base::sha256;
use serde_json::{json, Value};

use crate::plan::{git_line, pretty};
use crate::Reply;

// Each run of a gate's skip is recorded for `make tool-yield`, as `usage_log` records a Python tool's.
const USAGE_LOG_TOOL: &str = "push_gates";

// What each gate judges, read off the gate's own constants and pinned by `test_push_gates.py`.
#[must_use]
pub fn judges(gate: &str) -> Option<(&'static [&'static str], &'static str)> {
    match gate {
        "claims" => Some((
            &[
                "l7r/",
                // the Rust engine and the program sections, whose claims the claims tools read (feature 449 T165): a delta of
                // `rust/phases` alone said "nothing to judge" and pushed with its owed claims unrefused
                "rust/",
                "docs/guidance/maps/buildings.md",
                "docs/guidance/maps/building-programs.md",
                // each one's parts, which it is read whole from (484 T36)
                "docs/guidance/maps/buildings/",
                "docs/guidance/maps/building-programs/",
                "docs/buildings/",
                "research/questions/",
                "docs/generated/claims-index.json",
                "docs/settings/claims-deferred.json",
                "docs/generated/claims-pages.json",
                // a procedure section's kept words, which the triage reads (451 T215)
                "docs/records/claims-section-words.jsonl",
                // the port map a slice's cut declares, which carries its claims to the Rust (feature 449 T166)
                "docs/settings/claims-ports.json",
                "specs/",
            ],
            "engine code, Mode A procedure, cited page, claims record or task row",
        )),
        "entry" => Some((
            &["research/", "l7r/diagram/interactive/"],
            "research record or pop-up",
        )),
        "cohort" => Some((
            &["l7r/", "pool/", "legacy-hand-authored-pool/"],
            "engine code",
        )),
        _ => None,
    }
}

fn split(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split_whitespace().map(str::to_owned)
}

// (the merge base, every path the delta holds, the uncommitted ones), or None with no merge base to read a delta from. At a hand-in
// the base is the one it names (`l7r_gate_core::delta_base`, 461 T34), so the work applied on it is judged, not every staged batch.
fn delta(root: &Path) -> Option<(String, Vec<String>, Vec<String>)> {
    let base = l7r_gate_core::delta_base::named(root)
        .unwrap_or_else(|| git_line(root, &["merge-base", "HEAD", "origin/main"]));
    if base.is_empty() {
        return None;
    }
    let mut dirty: Vec<String> = split(&git_line(root, &["diff", "--name-only", "HEAD"])).collect();
    dirty.extend(split(&git_line(
        root,
        &["ls-files", "--others", "--exclude-standard"],
    )));
    let mut paths: Vec<String> = split(&git_line(root, &["diff", "--name-only", &base, "HEAD"]))
        .chain(dirty.iter().cloned())
        .collect();
    paths.sort();
    paths.dedup();
    Some((base, paths, dirty))
}

// The paths of `paths` under one of `prefixes`.
#[must_use]
pub fn judged(prefixes: &[&str], paths: &[String]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| {
            prefixes.iter().any(|x| {
                if x.ends_with('/') {
                    p.starts_with(x)
                } else {
                    p == x
                }
            })
        })
        .cloned()
        .collect()
}

fn store_key(root: &Path, gate: &str, base: &str, paths: &[String]) -> String {
    let scripts = git_line(root, &["rev-parse", "HEAD:scripts"]);
    let mut args = vec!["ls-tree", "-r", "HEAD", "--"];
    args.extend(paths.iter().map(String::as_str));
    let tree = git_line(root, &args);
    // git's listing ends in a newline that `git_line` trims: the key stays the Python's, so a pass stored before the switch holds.
    let end = if tree.is_empty() { "" } else { "\n" };
    sha256::hex(format!("{gate}\n{base}\n{scripts}\n{tree}{end}").as_bytes())
}

fn store(root: &Path) -> PathBuf {
    let common = git_line(root, &["rev-parse", "--git-common-dir"]);
    root.join(common).join("push-gates")
}

// Why the gate need not run, or "".
fn skip(root: &Path, gate: &str, prefixes: &[&str], what: &str) -> String {
    let Some((base, paths, dirty)) = delta(root) else {
        return String::new();
    };
    let mine = judged(prefixes, &paths);
    if mine.is_empty() {
        return format!(
            "{gate}-gate: nothing to judge - the delta holds no {what} (feature 430 T04)"
        );
    }
    if !mine.iter().any(|p| dirty.contains(p))
        && store(root)
            .join(gate)
            .join(store_key(root, gate, &base, &mine))
            .is_file()
    {
        return format!("{gate}-gate: passed already on this delta's content ({} path(s) it judges, unchanged) (feature 430 T04)", mine.len());
    }
    String::new()
}

fn record_pass(root: &Path, gate: &str, prefixes: &[&str]) {
    let Some((base, paths, dirty)) = delta(root) else {
        return;
    };
    let mine = judged(prefixes, &paths);
    if !mine.is_empty() && !mine.iter().any(|p| dirty.contains(p)) {
        let dir = store(root).join(gate);
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(store_key(root, gate, &base, &mine)), "pass\n");
    }
}

// `l7r-gate push-gate skip|pass <gate>`.
pub fn gate_cli(args: &[String], root: &Path) -> Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let usage = || {
        Reply { stdout: String::new(), stderr: "push-gate skip <gate>    exit 0, saying why, when the delta holds nothing the gate judges or a pass is stored for it\npush-gate pass <gate>    store the gate's pass for the delta as it stands\n".to_owned(), code: 2 }
    };
    let [verb, gate] = words.as_slice() else {
        return usage();
    };
    let Some((prefixes, what)) = judges(gate) else {
        return usage();
    };
    let reply = match *verb {
        "pass" => {
            record_pass(root, gate, prefixes);
            Reply {
                stdout: String::new(),
                stderr: String::new(),
                code: 0,
            }
        }
        "skip" => {
            let why = skip(root, gate, prefixes, what);
            if why.is_empty() {
                Reply {
                    stdout: String::new(),
                    stderr: String::new(),
                    code: 1,
                }
            } else {
                Reply {
                    stdout: why + "\n",
                    stderr: String::new(),
                    code: 0,
                }
            }
        }
        _ => return usage(),
    };
    crate::stamp::record_for(
        root,
        USAGE_LOG_TOOL,
        if reply.code == 0 { "passed" } else { "refused" },
    );
    reply
}

// What runs a row.
#[derive(Clone, Copy)]
enum Tool {
    // `l7r-gate <args>`.
    Gate,
    // A check asked in process, given the clone (`make-docs`, feature 449 T135, where it ran `scripts/make-docs.py`); its arguments
    // are its command form, which make's timing runs.
    InProcess(fn(&Path) -> Reply),
}

// A row of the push: its name, what runs it, its arguments (`{root}` is the clone), the refusal, is it a self-test, what it needs.
struct Row(
    &'static str,
    Tool,
    &'static [&'static str],
    &'static str,
    bool,
    &'static str,
);

const CHECKS: [Row; 29] = [
    Row("file-scale selftest", Tool::Gate, &["check", "file-scale", "--selftest"], "check-file-scale selftest failed - the guard itself is broken; fix rust/gate/crates/checks/src/checks/ before pushing", true, ""),
    Row("file-scale", Tool::Gate, &["check", "file-scale", "{root}"], "a source file is past the ~1,000-line bar (above) - docs/process/FILE_LINE_CAP/, gated since feature 173", false, ""),
    Row("make-docs", Tool::InProcess(crate::make_docs::check), &["make-docs", "{root}", "--check"], "docs/generated/make-targets.html is stale against the Makefile (above) - run `make docs` and commit the page; feature 385 FR-017", false, "docs/generated/make-targets.html"),
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
    Row("ledger-owed", Tool::Gate, &["reviews", "ledger-owed", "--ledger", "{root}/docs/records/review-ledger", "--refuse"], "a check's pass has no row in the review ledger, docs/records/review-ledger/ (above) - write each from its reply: make ledger-owed WRITE=\"<where you recorded what you did>\" (or add the row printed, its ?s filled); features 371, 385 FR-019", false, ""),
    Row("entry-headings selftest", Tool::Gate, &["check", "entry-headings", "--selftest"], "check-entry-headings selftest failed - the guard itself is broken; fix rust/gate/crates/registry/src/headings.rs before pushing", true, "delta:entry-headings"),
    Row("entry-headings", Tool::Gate, &["check", "entry-headings", "{root}"], "a class entry names a research heading that no longer resolves (above) - a rename owes its inbound links, feature 234", false, "delta:entry-headings"),
    Row("research-pointers selftest", Tool::Gate, &["check", "research-pointers", "--selftest"], "check-research-pointers selftest failed - the guard itself is broken; fix rust/gate/crates/checks/src/checks/ before pushing", true, ""),
    Row("research-pointers", Tool::Gate, &["check", "research-pointers", "{root}"], "a pointer to the research does not resolve, or names a built page (above) - feature 301; `make fragment-move` moves a fragment with its pointers", false, ""),
    Row("partial-citations", Tool::Gate, &["check", "partial-citations", "{root}"], "a footnote cites a source no one can wholly read with no confirmed passage (above) - feature 312 FR-020; confirm the passage (quote-check) and record it in research/partial-confirmations.jsonl, or make the note an absence note", false, "delta:partial-citations"),
    Row("gm-attributions", Tool::Gate, &["check", "gm-attributions", "{root}"], "a research page's comment or a CANON claim names a ruling of the GM's with no pointer to his recorded words, or the baseline grew or lists a fixed one (above) - feature 451 T233; each line above says the fix", false, ""),
    Row("process-coverage", Tool::Gate, &["check", "process-coverage", "{root}"], "the process reviewer notes or their coverage ledger are not whole, or an item lost its coverage with no reason on record (above) - feature 479 T03; each line above says the fix", false, ""),
    Row("process-idents", Tool::Gate, &["check", "process-idents", "{root}"], "a process ident's directory is incomplete or its ident.json malformed, or a PROCESS: citation or a COVERED row names no ident (above) - feature 479 T05, docs/process/process-idents.md; each line above says the fix", false, ""),
    Row("measurement-doc", Tool::Gate, &["check", "measurement-doc", "{root}"], "a measurement make target or module is not named in docs/process/measurement.md, a rule 2 entry is stale, or a Makefile target is neither placed nor in docs/records/measurement-ruled-out.jsonl with its reason (above) - feature 479 T33; each line above says the fix", false, ""),
    Row("downloads selftest", Tool::Gate, &["record", "downloads", "selftest"], "the download-list check's selftest failed - the guard itself is broken; fix rust/gate/crates/downloads/src/record/downloads/check.rs before pushing", true, ""),
    Row("downloads", Tool::Gate, &["record", "downloads", "check"], "the canonical download list is not append-only against main (above) - feature 313; `make download-add FILE=<draft.md>` appends an entry", false, ""),
    Row("spec-lint selftest", Tool::Gate, &["check", "spec-lint", "--selftest"], "spec-lint selftest failed - the guard itself is broken; fix rust/gate/crates/checks/src/checks/spec_lint.rs before pushing", true, ""),
    // PROCESS: SPEC_LINTED_BEFORE_REVIEW.run_before_round
    Row("spec-lint", Tool::Gate, &["check", "spec-lint", "--delta", "{root}"], "spec-lint found something a review round would otherwise spend itself on (above) - feature 236, the GM: mistakes caught early and cheaply", false, ""),
    Row("audit-register selftest", Tool::Gate, &["check", "audit-register", "--selftest"], "audit-register selftest failed - the check itself is broken; fix rust/gate/crates/checks/src/checks/audit_register.rs before pushing", true, "docs/process/audits"),
    Row("audit-register", Tool::Gate, &["check", "audit-register", "--delta", "{root}"], "a guard module, threshold, gate-chain make target or agent file this push adds has no audit entry, or an entry is malformed (above) - 451 T259; write the entry the lines above give (docs/process/audits/<slug>.md), or AUDIT_ENTRY_OK=\"<reason>\" (recorded)", false, "docs/process/audits"),
    Row("open-features check", Tool::Gate, &["open-features", "--root", "{root}", "--check"], "an open feature does not say what it affects (above): add its **Affects** line - make open-features CHECK=1 re-checks", false, ""),
    // PROCESS: CONFLICT_MARKERS_NEVER_STAGED.tracked_scanned
    Row("conflict selftest", Tool::Gate, &["check", "conflict", "--selftest"], "conflict-marker selftest failed - the guard itself is broken; fix rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs before pushing", true, ""),
    Row("conflict", Tool::Gate, &["check", "conflict", "--tracked", "{root}"], "a tracked file still carries an unresolved merge conflict (above) - the history here is never rewritten, so resolve it before it lands, feature 241", false, ""),
    Row("record", Tool::InProcess(record_check), &["record", "check", "record"], "the record does not build cleanly (above; `make record CHECK=1` at the repository root names each refusal) - features 258 and 301", false, "research/sources"),
    Row("money-candidates", Tool::Gate, &["record", "money-candidates", "--check"], "an amount of money in the record is neither marked for the tooltip nor passed over (above) - mark it, or add `- <stem> | <amount> | <reason>` to specs/413-money-tooltip-on-the-record/backfill.md; feature 413", false, "research/sources"),
    Row("glossary", Tool::InProcess(glossary_check), &["record", "check", "glossary"], "the committed glossary differs from its per-term files (run `make glossary` at the repository root, then commit) - feature 259, spec FR-006", false, "research/sources"),
    Row("gate-stamp selftest", Tool::Gate, &["stamp", "--selftest"], "gate-stamp selftest failed - the guard itself is broken; fix rust/gate/crates/tree/src/stamp.rs before pushing", true, ""),
    Row("gate-stamp", Tool::Gate, &["stamp", "--check", "origin/main"], "push refused by the green-gate guard (above)", false, ""),
    Row("gm-questions", Tool::Gate, &["gm-review", "owed-check"], "a question for the GM in this push is still owed escalation-check (above) - the one door to him (feature 432, FR-002)", false, "specs"),
    Row("closing", Tool::Gate, &["close-check", "--push"], "REFUSED: a feature this push closes owes what closing owes (feature 375) - the reasons above; a case that is genuinely exempt: CLOSE_OK=\"<reason>\" (recorded)", false, ""),
];

// The record's build check and the glossary's, in process (feature 449 T148, phase 4's S5): `memo_check.py record|glossary` ran each as a
// Python process; the research crate's checks now, each run recorded in the usage log under `memo_check`'s name as before.
fn record_check(root: &Path) -> Reply {
    l7r_gate_research::tools::reply(l7r_gate_research::tools::memo::cli(
        &["record".to_owned()],
        root,
        &l7r_gate_research::tools::program_id(),
        &l7r_gate_research::record::archive::today_utc(),
    ))
}

fn glossary_check(root: &Path) -> Reply {
    l7r_gate_research::tools::reply(l7r_gate_research::tools::memo::cli(
        &["glossary".to_owned()],
        root,
        &l7r_gate_research::tools::program_id(),
        &l7r_gate_research::record::archive::today_utc(),
    ))
}

const STAMPS: &str = "l7r-cache/selftests.json";

// A version of `scripts/`: what a kept self-test is kept against, so any change to the Python it could import runs it again.
fn scripts_version(tree: &Path) -> String {
    let listed = git_line(tree, &["ls-files", "-s", "--", "scripts"]);
    let changed = git_line(tree, &["diff", "--name-only", "--", "scripts"]);
    let mut text = listed;
    for path in changed.lines() {
        text += &sha256::hex(&std::fs::read(tree.join(path)).unwrap_or_default());
    }
    sha256::hex(text.as_bytes())
}

// THE RUST SELF-TESTS KEPT PER BINARY (feature 449 T109; the GM 2026-11-11): the six ran on every push whether or not the binary had
// changed, 0.28 s of a 3.7 s push at load 0.5 and about 0.4 s under the sync-with-main suite's load (2026-11-11). Each tests the binary
// on fixtures of its own, but gate-stamp's, which hashed `.py` files through the tree's `codeid.py` until feature 449 T247 (the key
// on `scripts/` kept since: a wider key only runs a self-test more often): so a Rust self-test is kept
// against the version of `scripts/` and the binary as a file - its path, inode, size and time, which a rebuild writes anew. Hashing
// its 15.6 MB took 33 ms, a ninth of what keeping it saves; a binary whose file cannot be read keeps nothing.
fn binary_id(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let at = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some(format!(
        "{}:{}:{}:{at}",
        path.display(),
        std::os::unix::fs::MetadataExt::ino(&meta),
        meta.len()
    ))
}

fn stamps_file(root: &Path, off: bool) -> Option<PathBuf> {
    if off {
        None
    } else {
        crate::codeid::common_git_dir(root).map(|c| c.join(STAMPS))
    }
}

fn holds(root: &Path, needs: &str) -> bool {
    match needs.strip_prefix("delta:") {
        Some(check) => crate::checks::needs_run(check, root),
        None => needs.is_empty() || root.join(needs).exists(),
    }
}

// Where the tools are, for this run.
struct Tools {
    tree: PathBuf,
    off: bool,
    // The gate binary the Rust self-tests run, this process's own: what a passed one is kept against (T109).
    binary: Option<PathBuf>,
}

// A row's command, in the clone.
fn row_command(tools: &Tools, row: &Row, root: &Path) -> Command {
    let root_text = root.display().to_string();
    let args: Vec<String> = row
        .2
        .iter()
        .map(|a| a.replace("{root}", &root_text))
        .collect();
    // every row is the gate's since the last Python row, `check-entry-headings.py`, ported (feature 449 T149)
    let mut command = Command::new(tools.tree.join("scripts/gates/l7r-gate.sh"));
    command.args(&args).current_dir(root);
    command
}

// The push's rows as `make`'s timing reads them: the one-process run, then each row its own process, a row the clone cannot run named with no command; a row the push would skip on this delta is timed all the same, the measure being what the checks cost.
#[must_use]
pub fn timing_rows(tree: &Path, root: &Path) -> Vec<(String, Option<Command>)> {
    let tools = Tools {
        tree: tree.to_owned(),
        off: false,
        binary: None,
    };
    let mut whole = Command::new(tree.join("scripts/gates/l7r-gate.sh"));
    whole.arg("push-checks").arg(root).current_dir(root);
    let mut rows = vec![("push checks (one process)".to_owned(), Some(whole))];
    rows.extend(CHECKS.iter().map(|row| {
        (
            row.0.to_owned(),
            (row.5.starts_with("delta:") || holds(root, row.5))
                .then(|| row_command(&tools, row, root)),
        )
    }));
    rows
}

// Run one row in the clone: its output passes through, but for a self-test's stdout.
// Run one row in the clone, its output kept to be shown in the table's order (a self-test's stdout dropped); none where it cannot start.
fn run_row(tools: &Tools, row: &Row, root: &Path) -> Option<std::process::Output> {
    if let Tool::InProcess(check) = row.1 {
        let said = check(root);
        return Some(std::process::Output {
            status: std::os::unix::process::ExitStatusExt::from_raw((said.code & 0xff) << 8),
            // no self-test is asked in process, so its stdout is shown as a command's is
            stdout: said.stdout.into_bytes(),
            stderr: said.stderr.into_bytes(),
        });
    }
    let mut command = row_command(tools, row, root);
    if row.4 {
        command.stdout(Stdio::null());
    }
    command.output().ok()
}

// The push's run, which ends at its first refusal (the tests' form; the command asks [`run_every`]).
#[cfg(test)]
fn run_checks(tools: &Tools, rows: &[Row], root: &Path, skips: &[String]) -> Reply {
    run_every(tools, rows, root, skips, false)
}

// The landing's word for every refusal in one run (`push-checks <root> --every`, feature 451 T307 part 2).
const EVERY: &str = "--every";

// [`run_checks`], and with `every` the run that does not end at its first refusal: each refusing row's line, in the table's order,
// its own last lines on it ([`own_lines`], 464 T152).
// WHY: `make land`'s first pass asks the push's own table before its gate, so no row is met only at the push, and a landing is told
// every refusal together (451 T307: the ledger rows of 2026-11-26 refused a landing once up front and once at the push, after its gate).
fn run_every(tools: &Tools, rows: &[Row], root: &Path, skips: &[String], every: bool) -> Reply {
    let at = stamps_file(root, tools.off);
    let mut stamps: Value = at
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(json!({}));
    let mut changed = false;
    let version = scripts_version(&tools.tree);
    let gate = tools
        .binary
        .as_deref()
        .and_then(binary_id)
        .map(|b| sha256::hex(format!("{version}\n{b}").as_bytes()));
    let mut failed = String::new();
    let owed: Vec<(&Row, Option<&String>)> = rows
        .iter()
        .filter(|r| !skips.iter().any(|s| s == r.0) && holds(root, r.5))
        .map(|row| (row, gate.as_ref().filter(|_| row.4)))
        .filter(|(row, key)| !key.is_some_and(|k| stamps[row.0] == k.as_str()))
        .collect();
    // THE ROWS SIDE BY SIDE (feature 449 T115; the GM 2026-11-11): one after another they were 0.82 s of a fixture push's 1.33 s and
    // 2.28 s of a real one (2026-11-12), each its own read-only process. All start at once; then, in the table's order, each row's output
    // is shown and the first refusal ends the run as before - a row after it shows nothing and keeps nothing.
    let ran: Vec<Option<std::process::Output>> = std::thread::scope(|s| {
        let runs: Vec<_> = owed
            .iter()
            .map(|(row, _)| s.spawn(move || run_row(tools, row, root)))
            .collect();
        runs.into_iter().map(|r| r.join().ok().flatten()).collect()
    });
    for ((row, key), out) in owed.into_iter().zip(ran) {
        let passed = out.as_ref().is_some_and(|o| {
            let _ = std::io::Write::write_all(&mut std::io::stdout(), &o.stdout);
            let _ = std::io::Write::write_all(&mut std::io::stderr(), &o.stderr);
            o.status.success()
        });
        if !passed {
            let own = out
                .as_ref()
                .filter(|_| every)
                .map(own_lines)
                .unwrap_or_default();
            if own.is_empty() {
                let _ = writeln!(failed, "sync-with-main: {}", row.3);
            } else {
                let _ = writeln!(failed, "sync-with-main: {} - it said: {own}", row.3);
            }
            if row.0 == "closing" {
                let _ = log_write(&Entry {
                    guard: "sync-with-main",
                    event: "blocked",
                    detail: "closing",
                    rule: "closing-owes",
                    context: None,
                    input: &Value::Null,
                    session_name: "",
                });
            }
            if every {
                continue;
            }
            break;
        }
        if let Some(k) = key {
            stamps[row.0] = Value::from(k.as_str());
            changed = true;
        }
    }
    if let Some(path) = at.filter(|_| changed) {
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(root));
        let _ = std::fs::write(path, pretty(&stamps));
    }
    Reply {
        stdout: String::new(),
        code: i32::from(!failed.is_empty()),
        stderr: failed,
    }
}

// The characters of each line of a refusing row's own output kept beside its line under `--every`: its head, where a finding names its
// file and line first (a GUESS knob: lane-63's spec-lint path was 41 characters of a 330-character line).
const OWN_LINE: usize = 240;
// The first lines of a refusing row's own output kept before its last (summary) line; the rest counted (a GUESS knob).
const OWN_FIRST: usize = 3;

// A refusing row's own lines, as the landing shows a refusal (`land/cheap.rs`, `kept_lines`): each stripped, the empty and the
// "pre-existing" ones dropped, then [`bounded`]. WHY (464 T152): the landing kept ONE 600-character tail over every row's output, so a
// later row's lines cut a refusing row's own - lane-43 lost audit-register's item line, which names its file, and read the row as naming
// no change; only here is each row's output still its own.
fn own_lines(out: &std::process::Output) -> String {
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    heads(&text)
}

// A refusal's text as the landing shows it: each line trimmed, the empty and the "pre-existing" ones dropped, then [`bounded`] - a
// push-checks row's own lines and, since 468 T08 (462 T644), a refusing gate script's output (`land/cheap.rs`, `claims_wait.rs`),
// whose 600-character tail cut lane-63's plan-gate.sh line away from its path.
//
// THE OWED NOTICES LAST (494 T74), after every other line but the closing summary: a notice ([`NOTICE`]) refuses nothing, and on
// lane-606 (2026-12-19) two of them and a count took the [`OWN_FIRST`] places, the one line naming the file at fault cut away.
pub fn heads(text: &str) -> String {
    let (notices, mut kept): (Vec<&str>, Vec<&str>) = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.contains("pre-existing"))
        .partition(|l| l.contains(NOTICE));
    let summary = kept.pop();
    kept.extend(notices);
    kept.extend(summary);
    bounded(&kept)
}

// An owed notice's mark (`check-process-idents: owed: <what>`): listed, never refused. The lane's attribution skips the same
// (`lane_base/src/attribute.rs`'s `NOTICE`).
const NOTICE: &str = ": owed: ";

// A row's lines bounded by their HEADS, never a blind tail: its first [`OWN_FIRST`] lines, a count of the rest, and its last line, each
// cut to its first [`OWN_LINE`] characters, joined by " | ". WHY (462 T631): the row's last 300 characters were kept, so where a
// finding's line names its file first and its explanation runs on - spec-lint's, lane-63 on 2026-12-01 - the path was cut away and the
// lane read the row as naming no change; a check's findings come first and its summary last.
fn bounded(lines: &[&str]) -> String {
    let head = |l: &str| {
        if l.chars().count() > OWN_LINE {
            l.chars().take(OWN_LINE).collect::<String>() + "..."
        } else {
            l.to_owned()
        }
    };
    let Some((last, body)) = lines.split_last() else {
        return String::new();
    };
    let mut said: Vec<String> = body.iter().take(OWN_FIRST).map(|l| head(l)).collect();
    if body.len() > OWN_FIRST {
        said.push(format!("(+{} more line(s))", body.len() - OWN_FIRST));
    }
    said.push(head(last));
    said.join(" | ")
}

fn parse_skips(rest: &[String]) -> Result<Vec<String>, String> {
    let mut skips = Vec::new();
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        match (word.as_str(), words.next()) {
            ("--skip", Some(name)) => skips.push(name.clone()),
            _ => return Err(format!("push_checks: unknown argument '{word}'\n")),
        }
    }
    let unknown: Vec<&str> = skips
        .iter()
        .map(String::as_str)
        .filter(|s| !CHECKS.iter().any(|r| r.0 == *s))
        .collect();
    if unknown.is_empty() {
        Ok(skips)
    } else {
        Err(format!(
            "push_checks: no check named {} (--list names them)\n",
            unknown.join(", ")
        ))
    }
}

// `l7r-gate push-checks <root> [--skip <name> ...] [--every] [--list]`.
pub fn checks_cli(args: &[String], tree: &Path, off: bool) -> Reply {
    let usage = |text: String| Reply {
        stdout: String::new(),
        stderr: text,
        code: 2,
    };
    match args.first().map(String::as_str) {
        Some("--list") => Reply {
            stdout: CHECKS.iter().flat_map(|r| [r.0, "\n"]).collect(),
            stderr: String::new(),
            code: 0,
        },
        None => {
            usage("usage: push-checks <root> [--skip <name> ...] [--every] [--list]\n".to_owned())
        }
        Some(root) => {
            let every = args[1..].iter().any(|a| a == EVERY);
            let rest: Vec<String> = args[1..].iter().filter(|a| *a != EVERY).cloned().collect();
            match parse_skips(&rest) {
                Err(why) => usage(why),
                Ok(skips) => {
                    let top = std::fs::canonicalize(root).unwrap_or_default();
                    run_every(
                        &Tools {
                            tree: tree.to_owned(),
                            off,
                            binary: std::env::current_exe().ok(),
                        },
                        &CHECKS,
                        &top,
                        &skips,
                        every,
                    )
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
