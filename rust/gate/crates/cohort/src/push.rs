// The push's checks. [`judges`] says what each push gate judges, so that a push whose delta holds none of it skips the gate; run in
// full, the gates cost a push of records alone about ten seconds. [`CHECKS`] are the push's own checks in order, where the first
// refusal prints its line and ends the run. A self-test that passed is kept, and not run again until `scripts/` or the gate binary
// changes.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_base::log::{write as log_write, Entry};
use l7r_base::sha256;
use serde_json::{json, Value};

use crate::plan::{git_line, pretty};
use crate::Reply;

// The name each `push-gate` run is recorded under in the `usage_log`, which `make tool-yield` reads.
const USAGE_LOG_TOOL: &str = "push_gates";

// What each gate judges: the paths its own code reads, pinned by this file's tests.
#[must_use]
pub fn judges(gate: &str) -> Option<(&'static [&'static str], &'static str)> {
    match gate {
        "claims" => Some((
            &[
                "l7r/",
                // the Rust engine and the program sections, whose claims the claims tools read; without `rust/`, a delta of the
                // engine alone would say "nothing to judge" and be pushed with its owed claims unrefused
                "rust/",
                "docs/guidance/maps/buildings.md",
                "docs/guidance/maps/building-programs.md",
                // each one's parts, which it is read whole from
                "docs/guidance/maps/buildings/",
                "docs/guidance/maps/building-programs/",
                "docs/buildings/",
                "research/questions/",
                "docs/generated/claims-index.json",
                "docs/settings/claims-deferred.json",
                "docs/generated/claims-pages.json",
                // a procedure section's kept words, which the triage reads
                "docs/records/claims-section-words.jsonl",
                // the port map, which carries a claim from its old file to the Rust that replaced it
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

// (the merge base, every path the delta holds, a moved file's old one too, the uncommitted ones), or None with no merge base to read a delta from. At a hand-in
// the base is the one it names (`l7r_gate_core::delta_base`), so that the work applied on it is judged and not every batch staged
// below it.
fn delta(root: &Path) -> Option<(String, Vec<String>, Vec<String>)> {
    let base = l7r_gate_core::delta_base::of(root);
    if base.is_empty() {
        return None;
    }
    let mut dirty: Vec<String> = split(&git_line(
        root,
        &["diff", "--no-renames", "--name-only", "HEAD"],
    ))
    .collect();
    dirty.extend(l7r_base::untracked::under(root, &[]));
    let mut paths: Vec<String> = split(&git_line(
        root,
        &["diff", "--no-renames", "--name-only", &base, "HEAD"],
    ))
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
    // git's listing ends in a newline that `git_line` trims; it is put back because the stored passes are keyed with it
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
    // A check asked in process, given the clone. The row's arguments are its command form, which the push's timing runs.
    InProcess(fn(&Path) -> Reply),
}

// A row of the push: its name, what runs it, its arguments (`{root}` is the clone), the refusal, whether it is a self-test, and
// what must hold for it to run: a path the clone has, `delta:<check>` for a change that holds a file that check reads, or empty for
// always.
struct Row(
    &'static str,
    Tool,
    &'static [&'static str],
    &'static str,
    bool,
    &'static str,
);

const CHECKS: [Row; 31] = [
    Row("file-scale selftest", Tool::Gate, &["check", "file-scale", "--selftest"], "check-file-scale selftest failed - the guard itself is broken; fix rust/gate/crates/checks/src/checks/ before pushing", true, ""),
    // PROCESS: FILE_LINE_CAP.over_bar_refused
    Row("file-scale", Tool::Gate, &["check", "file-scale", "{root}"], "a source file is past the ~1,000-line bar (above) - docs/process/FILE_LINE_CAP/, gated since feature 173", false, ""),
    Row("make-docs", Tool::InProcess(crate::make_docs::check), &["make-docs", "{root}", "--check"], "docs/generated/make-targets.html is stale against the Makefile (above) - run `make docs` and commit the page; feature 385 FR-017", false, "docs/generated/make-targets.html"),
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
    Row("ledger-owed", Tool::Gate, &["reviews", "ledger-owed", "--ledger", "{root}/docs/records/review-ledger", "--refuse"], "a check's pass has no row in the review ledger, docs/records/review-ledger/ (above) - write each from its reply: make ledger-owed WRITE=\"<where you recorded what you did>\" (or add the row printed, its ?s filled); features 371, 385 FR-019", false, ""),
    // PROCESS: MODAL_ENTRY_DRIFT_CHECKED.selftest_first
    Row("entry-headings selftest", Tool::Gate, &["check", "entry-headings", "--selftest"], "check-entry-headings selftest failed - the guard itself is broken; fix rust/gate/crates/registry/src/headings.rs before pushing", true, "delta:entry-headings"),
    // PROCESS: MODAL_ENTRY_DRIFT_CHECKED.entry_resolves
    Row("entry-headings", Tool::Gate, &["check", "entry-headings", "{root}"], "a class entry names a research heading that no longer resolves (above) - a rename owes its inbound links, feature 234", false, "delta:entry-headings"),
    // PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main
    Row("research-pointers selftest", Tool::Gate, &["check", "research-pointers", "--selftest"], "check-research-pointers selftest failed - the guard itself is broken; fix rust/gate/crates/checks/src/checks/ before pushing", true, ""),
    Row("research-pointers", Tool::Gate, &["check", "research-pointers", "{root}"], "a pointer to the research does not resolve, or names a built page (above) - feature 301; `make fragment-move` moves a fragment with its pointers", false, ""),
    Row("partial-citations", Tool::Gate, &["check", "partial-citations", "{root}"], "a footnote cites a source no one can wholly read with no confirmed passage (above) - feature 312 FR-020; confirm the passage (quote-check) and record it in research/partial-confirmations.jsonl, or make the note an absence note", false, "delta:partial-citations"),
    Row("gm-attributions", Tool::Gate, &["check", "gm-attributions", "{root}"], "a research page's comment or a CANON claim names a ruling of the GM's with no pointer to his recorded words, or the baseline grew or lists a fixed one (above) - feature 451 T233; each line above says the fix", false, ""),
    // PROCESS: REVIEWER_NOTE_NEVER_LOST.every_item_ledgered
    // PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_lost_with_reason
    Row("process-coverage", Tool::Gate, &["check", "process-coverage", "{root}"], "the process reviewer notes or their coverage ledger are not whole, or an item lost its coverage with no reason on record (above) - feature 479 T03; each line above says the fix", false, ""),
    Row("process-idents", Tool::Gate, &["check", "process-idents", "{root}"], "a process ident's directory is incomplete or its ident.json malformed, or a PROCESS: citation or a COVERED row names no ident (above) - feature 479 T05, docs/process/process-idents.md; each line above says the fix", false, ""),
    Row("measurement-doc", Tool::Gate, &["check", "measurement-doc", "{root}"], "a measurement make target or module is not named in docs/process/measurement.md, a rule 2 entry is stale, or a Makefile target is neither placed nor in docs/records/measurement-ruled-out.jsonl with its reason (above) - feature 479 T33; each line above says the fix", false, ""),
    Row("downloads selftest", Tool::Gate, &["record", "downloads", "selftest"], "the download-list check's selftest failed - the guard itself is broken; fix rust/gate/crates/downloads/src/record/downloads/check.rs before pushing", true, ""),
    // PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.list_appended
    Row("downloads", Tool::Gate, &["record", "downloads", "check"], "the canonical download list is not append-only against main (above) - feature 313; `make download-add FILE=<draft.md>` appends an entry", false, ""),
    Row("spec-lint selftest", Tool::Gate, &["check", "spec-lint", "--selftest"], "spec-lint selftest failed - the guard itself is broken; fix rust/gate/crates/checks/src/checks/spec_lint.rs before pushing", true, ""),
    // PROCESS: SPEC_LINTED_BEFORE_REVIEW.run_before_round
    Row("spec-lint", Tool::Gate, &["check", "spec-lint", "--delta", "{root}"], "spec-lint found something a review round would otherwise spend itself on (above) - feature 236, the GM: mistakes caught early and cheaply", false, ""),
    Row("spec-paths", Tool::Gate, &["check", "spec-paths", "--delta", "{root}"], "spec-paths found a new reference to a feature or a task by its path (above) - 498 FR-007; write each by its number, as its line says", false, ""),
    Row("audit-register selftest", Tool::Gate, &["check", "audit-register", "--selftest"], "audit-register selftest failed - the check itself is broken; fix rust/gate/crates/checks/src/checks/audit_register.rs before pushing", true, "docs/process/audits"),
    // PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing
    Row("audit-register", Tool::Gate, &["check", "audit-register", "--delta", "{root}"], "a guard module, threshold, gate-chain make target or agent file this push adds has no audit entry, or an entry is malformed (above) - 451 T259; write the entry the lines above give (docs/process/audits/<slug>.md), or AUDIT_ENTRY_OK=\"<reason>\" (recorded)", false, "docs/process/audits"),
    // an eject keeps the review ledger's rows, harmless while no reader takes one for a task's state
    Row("ledger-readers", Tool::Gate, &["check", "ledger-readers", "{root}"], "a reader of the review ledger is not listed, or a listed one reads it no longer (above) - each line above says the fix", false, "docs/settings/ledger-readers.jsonl"),
    Row("open-features check", Tool::Gate, &["open-features", "--root", "{root}", "--check"], "an open feature does not say what it affects, or a feature or task stands in the wrong folder for its state (above): do what its lines say - make open-features CHECK=1 re-checks", false, ""),
    // PROCESS: CONFLICT_MARKERS_NEVER_STAGED.tracked_scanned
    Row("conflict selftest", Tool::Gate, &["check", "conflict", "--selftest"], "conflict-marker selftest failed - the guard itself is broken; fix rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs before pushing", true, ""),
    Row("conflict", Tool::Gate, &["check", "conflict", "--tracked", "{root}"], "a tracked file still carries an unresolved merge conflict (above) - the history here is never rewritten, so resolve it before it lands, feature 241", false, ""),
    Row("record", Tool::InProcess(record_check), &["record", "check", "record"], "the record does not build cleanly (above; `make record CHECK=1` at the repository root names each refusal) - features 258 and 301", false, "research/sources"),
    Row("money-candidates", Tool::Gate, &["record", "money-candidates", "--check"], "an amount of money in the record is neither marked for the tooltip nor passed over (above) - mark it, or add `- <stem> | <amount> | <reason>` to specs/413-money-tooltip-on-the-record/backfill.md; feature 413", false, "research/sources"),
    Row("glossary", Tool::InProcess(glossary_check), &["record", "check", "glossary"], "the committed glossary differs from its per-term files (run `make glossary` at the repository root, then commit) - feature 259, spec FR-006", false, "research/sources"),
    // PROCESS: PUSH_NEEDS_GREEN_GATE.hash_tested_first
    Row("gate-stamp selftest", Tool::Gate, &["stamp", "--selftest"], "gate-stamp selftest failed - the guard itself is broken; fix rust/gate/crates/tree/src/stamp.rs before pushing", true, ""),
    // PROCESS: PUSH_NEEDS_GREEN_GATE.unstamped_refused
    Row("gate-stamp", Tool::Gate, &["stamp", "--check", "origin/main"], "push refused by the green-gate guard (above)", false, ""),
    // PROCESS: GM_REVIEW_AFTER_LANDING.owed_question_holds
    Row("gm-questions", Tool::Gate, &["gm-review", "owed-check"], "a question for the GM in this push is still owed escalation-check (above) - the one door to him (feature 432, FR-002)", false, "specs"),
    // PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks
    // PROCESS: FEATURE_CLOSES_WITH_REPORT.push_escape
    Row("closing", Tool::Gate, &["close-check", "--push"], "REFUSED: a feature this push closes owes what closing owes (feature 375) - the reasons above; a case that is genuinely exempt: CLOSE_OK=\"<reason>\" (recorded)", false, ""),
];

// The record's build check and the glossary's, asked of the research crate in process, each run recorded in the usage log under
// `memo_check`'s name.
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

// A version of `scripts/`, which a kept self-test is kept against: its files as the index holds them, and any change not yet
// staged.
fn scripts_version(tree: &Path) -> String {
    let listed = git_line(tree, &["ls-files", "-s", "--", "scripts"]);
    let changed = git_line(tree, &["diff", "--name-only", "--", "scripts"]);
    let mut text = listed;
    for path in changed.lines() {
        text += &sha256::hex(&std::fs::read(tree.join(path)).unwrap_or_default());
    }
    sha256::hex(text.as_bytes())
}

// The gate binary as a file: its path, inode, size and time, which a rebuild writes anew. A Rust self-test that passed is kept
// against this and the version of `scripts/`, because the self-tests cost every push about 0.3 s whether or not the binary has
// changed. `scripts/` makes the key wider than most of them need, which only runs one more often.
//
// The binary is not hashed: that takes about a ninth of the time that keeping the self-tests saves. One whose file cannot be read
// keeps nothing.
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

// What a row asked in process holds while it runs, by its command form: one of the machine's places where that command is one of the
// record's heavy ones (`record::places::held_in_push`, which the caller hands in, since this crate builds on no `record`).
pub type Hold = fn(&[&str]) -> Option<std::fs::File>;

// Where the tools are, for this run.
struct Tools {
    tree: PathBuf,
    off: bool,
    hold: Hold,
    // The gate binary the Rust self-tests run, this process's own: what a passed one is kept against.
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
    let mut command = Command::new(tools.tree.join("scripts/gates/l7r-gate.sh"));
    command.args(&args).current_dir(root);
    command
}

// The push's rows as the push's timing measures them: the whole run in one process, then each row as a process of its own. A row
// the clone cannot run is named with no command. One the push would skip on this delta is timed all the same, since what is
// measured is what the checks cost.
#[must_use]
pub fn timing_rows(tree: &Path, root: &Path) -> Vec<(String, Option<Command>)> {
    let tools = Tools {
        tree: tree.to_owned(),
        off: false,
        hold: |_| None,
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

// Runs one row in the clone, its output kept to be shown in the table's order (a self-test's stdout dropped); None where it cannot
// start.
fn run_row(tools: &Tools, row: &Row, root: &Path) -> Option<std::process::Output> {
    if let Tool::InProcess(check) = row.1 {
        let _place = (tools.hold)(row.2);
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

// The landing's word for every refusal in one run (`push-checks <root> --every`).
const EVERY: &str = "--every";

// The run of the push's rows. It ends at its first refusal; with `every` it goes on, and each refusing row's line, in the table's
// order, carries that row's own lines ([`own_lines`]).
//
// `make land`'s first pass asks the push's own table with `every`, before its gate, so that a landing hears every refusal together
// and none for the first time at the push.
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
    // the rows only read the clone and none waits on another, so all start at once: one after another they were more than half of a
    // small push's time. Then, in the table's order, each row's output is shown and, without `every`, the first refusal ends the
    // run: a row after it shows nothing and keeps nothing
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

// The characters of each of a refusing row's own lines that are kept: its head, where a finding names its file and line first (a
// GUESS knob: a path is far shorter).
const OWN_LINE: usize = 240;
// The first lines of a refusing row's own output kept before its last (summary) line; the rest counted (a GUESS knob).
const OWN_FIRST: usize = 3;

// A refusing row's own lines as the landing shows a refusal ([`heads`]). They are cut here because only here is each row's output
// still its own: in one cut over every row's output, a later row's lines would push out the line that names the file at fault, and
// the lane would read the row as naming no change.
fn own_lines(out: &std::process::Output) -> String {
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    heads(&text)
}

// A refusal's text as the landing shows it, a push row's or a refusing gate script's: each line trimmed, the empty and the
// "pre-existing" ones dropped, then [`bounded`].
//
// The owed notices ([`NOTICE`]) come after every other line but the closing summary. A notice refuses nothing, and ahead of the
// rest a few of them would take the [`OWN_FIRST`] places and cut away the one line that names the file at fault.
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

// The mark of an owed notice (`check-process-idents: owed: <what>`), which is listed and never refuses. The lane's attribution
// skips the same lines (`rust/gate/crates/lane_base/src/attribute/words.rs`).
const NOTICE: &str = ": owed: ";

// A row's lines bounded by their heads, never a blind tail: its first [`OWN_FIRST`] lines, a count of the rest, and its last line,
// each cut to its first [`OWN_LINE`] characters, joined by " | ". A check's findings come first and its summary last, and a finding
// names its file first and may explain at length, so a tail could cut the path away and the lane would read the row as naming no
// change.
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
pub fn checks_cli(args: &[String], tree: &Path, off: bool, hold: Hold) -> Reply {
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
                            hold,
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
