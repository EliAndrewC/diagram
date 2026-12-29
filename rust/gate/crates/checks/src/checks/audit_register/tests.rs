// The audit register's check: a delta that adds a mechanism without an entry, for each kind, then the entry's form, the list and the
// replay.

use std::path::Path;

use super::super::tests::{commit, git, put, repo};
use super::{cli, delta, list, parse, problems, Outcome};

mod landing;
mod measurement;

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_owned()).collect()
}

const MAKE: &str = "# the chain\n.PHONY: done\nX := 1\ninclude other.mk\n\ndone: export X := 1\ndone: static ## the gate\n\t$(MAKE) --no-print-directory _quick || exit 1\n_quick:\n\t@true\nstatic:\n\t@x\nother:\n\t@y\n";

const ENTRY: &str = "---\nkind: adopted\ntitle: the x guard\nfor: x\nmeasured: 2026-11-25\nmeasurement: m\ncommand: make x\nfalsifier: f\nthreshold: t\ncost: c\nlast-audited: 2026-11-25\ncadence-days: 30\ncovers: rust/guard/src/guards/new_hooks.rs\n---\nwhy\n";

// A repository at its base: a Makefile, a guard, a constant, an agent.
fn base(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = repo(tag);
    put(&dir, "Makefile", MAKE);
    put(
        &dir,
        "rust/guard/src/guards/old_hooks.rs",
        "pub const OLD_CAP: u64 = 3;\n",
    );
    put(&dir, ".claude/agents/a.md", "a\n");
    commit(&dir);
    dir
}

fn judged(dir: &Path) -> Outcome {
    delta(dir, None, &dir.join(".git/log"))
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.guard_module.
#[test]
fn a_guard_added_without_its_entry_is_refused_and_with_it_passes() {
    let dir = base("guard");
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stderr
            .contains("guard module `rust/guard/src/guards/new_hooks.rs`"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr
            .contains("covers: rust/guard/src/guards/new_hooks.rs"),
        "{}",
        said.stderr
    );
    put(&dir, "docs/process/audits/x.md", ENTRY);
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    assert!(said.stdout.contains("1 mechanism"), "{}", said.stdout);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.delta_alone.
#[test]
fn a_renamed_guard_and_a_guards_own_part_add_nothing() {
    let dir = base("rename");
    git(
        &dir,
        &[
            "mv",
            "rust/guard/src/guards/old_hooks.rs",
            "rust/guard/src/guards/renamed_hooks.rs",
        ],
    );
    put(&dir, "rust/guard/src/guards/old_hooks/part.rs", "// part\n");
    assert_eq!(judged(&dir).code, 0, "{:?}", judged(&dir));
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.threshold_constant.
#[test]
fn a_new_constant_name_is_refused_a_moved_or_local_one_is_not() {
    let dir = base("consts");
    // moved to another file of the scope; a local and a string constant; a test file's
    put(
        &dir,
        "rust/guard/src/guards/old_hooks.rs",
        "fn f() {\n    const LOCAL_CAP: u64 = 1;\n}\nconst NAME: &str = \"x\";\n",
    );
    put(
        &dir,
        "rust/guard/src/split.rs",
        "pub(crate) const OLD_CAP: u64 = 3;\n",
    );
    put(
        &dir,
        "rust/guard/src/x/tests.rs",
        "const TEST_CAP: u64 = 9;\n",
    );
    put(
        &dir,
        "rust/building_maps/src/a.rs",
        "const ENGINE_MAX_FT: u64 = 9;\n",
    );
    assert_eq!(judged(&dir).code, 0, "{:?}", judged(&dir));
    put(
        &dir,
        ".settings/project/names.toml",
        "[lists]\ntools = [\"rust/shop\"]\n",
    );
    put(
        &dir,
        "rust/shop/stock/src/y.rs",
        "pub(super) const NEW_LIMIT: f64 = 2.5;\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("numeric constant `NEW_LIMIT`"),
        "{}",
        said.stderr
    );
    assert!(
        !said.stderr.contains("OLD_CAP")
            && !said.stderr.contains("TEST_CAP")
            && !said.stderr.contains("ENGINE_MAX_FT"),
        "{}",
        said.stderr
    );
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.chain_target.
#[test]
fn a_target_wired_into_the_chain_is_refused_one_beside_it_is_not() {
    wired_in("Makefile");
}

// The same with the wired target in a file the Makefile includes (S1813), at the base and in the tree alike.
#[test]
fn a_target_wired_into_the_chain_in_a_file_the_makefile_includes_is_refused() {
    wired_in("scripts/make/x.mk");
}

// The case above, the targets in `file`.
fn wired_in(file: &str) {
    let dir = base("make");
    if file != "Makefile" {
        put(&dir, "Makefile", "include $(MAKE_PARTS)x.mk\n");
        put(&dir, file, MAKE);
        commit(&dir);
    }
    put(&dir, file, &format!("{MAKE}lonely:\n\t@z\n"));
    assert_eq!(judged(&dir).code, 0, "{:?}", judged(&dir));
    put(
        &dir,
        file,
        &MAKE.replace("\t@x\n", "\t@x\n\t$(MAKE) other\n"),
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("`make other`"), "{}", said.stderr);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.agent_file.
#[test]
fn an_agent_file_added_is_refused() {
    let dir = base("agent");
    put(&dir, ".claude/agents/new-check.md", "x\n");
    let said = judged(&dir);
    assert!(
        said.stderr
            .contains("agent file `.claude/agents/new-check.md`"),
        "{}",
        said.stderr
    );
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.entry_whole.
#[test]
fn an_entry_must_be_whole_and_its_dates_and_cadence_read() {
    assert!(problems(&parse("e.md", ENTRY)).is_empty());
    let stub = parse("e.md", "---\ntitle: t\ncovers: X\n---\n");
    assert_eq!(problems(&stub).len(), 10, "{:?}", problems(&stub));
    assert_eq!(problems(&parse("e.md", "no front matter\n")).len(), 11);
    let bad = ENTRY
        .replace("measured: 2026-11-25", "measured: unmeasured")
        .replace("last-audited: 2026-11-25", "last-audited: soon")
        .replace("cadence-days: 30", "cadence-days: 0");
    let found = problems(&parse("e.md", &bad));
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].contains("first-audit"));
    let wrong = ENTRY.replace("measured: 2026-11-25", "measured: 2026-13-01");
    assert!(problems(&parse("e.md", &wrong))[0].contains("YYYY-MM-DD"));
    // a malformed entry refuses the delta even with nothing added
    let dir = base("stub");
    put(&dir, "docs/process/audits/stub.md", "---\ntitle: t\n---\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr
            .contains("docs/process/audits/stub.md: `for:` is missing"),
        "{}",
        said.stderr
    );
}

// The one firing in a log of its own: what it fired on is read from its row.
fn fired(dir: &Path, name: &str, escape: Option<&str>) -> serde_json::Value {
    let log = dir.join(".git").join(name);
    delta(dir, escape, &log);
    let mut rows = std::fs::read_dir(&log).unwrap().map_while(Result::ok);
    let row = std::fs::read_to_string(rows.next().unwrap().path()).unwrap();
    assert!(rows.next().is_none());
    serde_json::from_str(&row).unwrap()
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last.
// A refusal whose row names nothing cannot be judged false or true afterwards (524 T67).
#[test]
fn the_guard_log_names_what_was_refused() {
    let dir = base("logged");
    let agent = ".claude/agents/new-check.md";
    let saved = "docs/process/NO_POLLING/measurements/2026-12-01/levers/";
    put(&dir, agent, "x\n");
    let row = fired(&dir, "one", None);
    let detail = row["detail"].as_str().unwrap();
    assert_eq!(detail, format!("1 refused: agent file `{agent}`"));
    assert_eq!(row["cwd"], dir.to_string_lossy().as_ref());
    // three kinds of finding: the count stands in the detail, each whole in the context
    put(&dir, &format!("{saved}results.md"), "x\n");
    let bad = ENTRY.replace("kind: adopted", "kind: maybe");
    put(&dir, "docs/process/audits/bad.md", &bad);
    let row = fired(&dir, "three", None);
    let detail = row["detail"].as_str().unwrap();
    assert!(detail.starts_with("3 refused: "), "{detail}");
    let what = row["context"]["refused"].as_array().unwrap();
    assert_eq!(what.len(), 3);
    for (line, want) in what.iter().zip([
        agent,
        saved,
        "malformed docs/process/audits/bad.md: `kind:`",
    ]) {
        assert!(line.as_str().unwrap().contains(want), "{line}");
    }
    // a reason too short to open it is a refusal like another, the reason beside it
    let short = fired(&dir, "short", Some("no"));
    assert_eq!(short["event"], "blocked");
    assert_eq!(short["detail"], row["detail"]);
    assert_eq!(short["context"]["reason"], "no");
    // an escape says its reason, and what it let by
    let reason = "a fixture agent, not a mechanism";
    let escaped = fired(&dir, "escaped", Some(reason));
    assert_eq!(escaped["event"], "escaped");
    assert_eq!(escaped["detail"], reason);
    assert_eq!(escaped["context"]["refused"], row["context"]["refused"]);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.agent_file.
#[test]
fn the_escape_passes_with_a_reason_and_is_recorded() {
    let dir = base("escape");
    put(&dir, ".claude/agents/new-check.md", "x\n");
    let log = dir.join("log");
    let said = delta(&dir, Some("a fixture agent, not a mechanism"), &log);
    assert_eq!(said.code, 0);
    assert!(said.stdout.contains("ESCAPED"), "{}", said.stdout);
    let short = delta(&dir, Some("x"), &log);
    assert_eq!(short.code, 1);
    assert!(short.stderr.contains("needs a reason"), "{}", short.stderr);
    let mut text = String::new();
    for e in std::fs::read_dir(&log).unwrap().map_while(Result::ok) {
        text.push_str(&std::fs::read_to_string(e.path()).unwrap_or_default());
    }
    assert!(text.contains("escaped") && text.contains("blocked"));
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.overdue_listed.
#[test]
fn the_list_puts_the_overdue_first() {
    let late = parse(
        "docs/process/audits/late.md",
        &ENTRY
            .replace("the x guard", "late one")
            .replace("last-audited: 2026-11-25", "last-audited: 2026-10-01"),
    );
    let soon = parse("docs/process/audits/soon.md", ENTRY);
    let never = parse(
        "docs/process/audits/never.md",
        &ENTRY
            .replace("the x guard", "never one")
            .replace("last-audited: 2026-11-25", "last-audited: never"),
    );
    let bad = parse("docs/process/audits/bad.md", "---\ntitle: bad one\n---\n");
    let out = list(&[soon, late, never, bad], "2026-11-26", &[]);
    let at = |s: &str| out.find(s).expect("listed");
    assert!(
        out.starts_with("audits: 4 entries in docs/process/audits/, 3 overdue (today 2026-11-26)")
    );
    assert!(at("NEVER AUDITED  [adopted] never one") < at("OVERDUE by 26 d  [adopted] late one"));
    assert!(at("late one") < at("due in 29 d  [adopted] the x guard"));
    assert!(out.contains("falsifier: f") && out.contains("MALFORMED"));
}

#[test]
fn the_command_line_and_the_replay() {
    let dir = base("cli");
    let root = dir.display().to_string();
    assert_eq!(cli(&owned(&["--selftest"]), &dir).code, 0);
    assert_eq!(cli(&owned(&["--delta"]), &dir).code, 2);
    assert_eq!(cli(&owned(&["--range", "HEAD"]), &dir).code, 2);
    assert_eq!(cli(&owned(&[]), &dir).code, 2);
    put(&dir, "docs/process/audits/x.md", ENTRY);
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    commit(&dir);
    let listed = cli(
        &owned(&["--list", "--root", &root, "--today", "2026-11-26"]),
        Path::new("/"),
    );
    assert!(listed.stdout.contains("the x guard"), "{listed:?}");
    assert!(
        listed.stdout.contains("BACKFILL")
            && listed
                .stdout
                .contains("guard module: rust/guard/src/guards/old_hooks.rs")
    );
    assert!(cli(&owned(&["--list", "--root", &root]), &dir)
        .stdout
        .starts_with("audits: 1 entries"));
    // a root that is not there is refused, and not listed as a register with no entry
    let gone = cli(&owned(&["--list", "--root", "/nonexistent/at/all"]), &dir);
    assert_eq!((gone.code, gone.stdout.as_str()), (1, ""));
    assert!(gone.stderr.contains("PosixPath('/nonexistent/at/all')"));
    let replay = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--root", &root]),
        Path::new("/"),
    );
    assert_eq!(replay.code, 0, "{replay:?}");
    assert!(
        replay
            .stdout
            .contains("guard module: rust/guard/src/guards/new_hooks.rs"),
        "{}",
        replay.stdout
    );
    let raw = cli(
        &owned(&[
            "--range",
            "HEAD~1",
            "HEAD",
            "--root",
            &root,
            "--empty-register",
        ]),
        Path::new("/"),
    );
    assert_eq!(raw.code, 1, "{raw:?}");
    // the delta's form through the command line: committed, nothing past the base (no origin/main: the base is HEAD)
    let _ = karo_base::untracked::scans();
    assert_eq!(cli(&owned(&["--delta", &root]), &dir).code, 0);
    // the delta asks for the untracked files several times, and one scan answers them all
    assert_eq!(karo_base::untracked::scans(), 1);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.threshold_constant.
#[test]
fn a_threshold_is_read_by_its_names_words_a_unit_or_a_display_size_is_not() {
    for name in [
        "CAP_TOKENS",
        "POLL_CHECK_S",
        "STATIC_RUNS_A_TASK",
        "SNAPSHOT_DAYS",
        "FREE_PCT",
        "PLAN_ROUND_CAP",
    ] {
        assert!(super::detect::is_threshold(name), "{name}");
    }
    for name in [
        "GB",
        "DAY_MICROS",
        "SECONDS_A_DAY",
        "LARGEST",
        "SHOWN",
        "SIGTERM",
    ] {
        assert!(!super::detect::is_threshold(name), "{name}");
    }
    assert_eq!(super::detect::const_name("const LARGEST: usize = 4;"), None);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.delta_alone.
#[test]
fn the_base_is_origin_mains_and_an_empty_scope_holds_no_constant() {
    let dir = repo("origin");
    put(&dir, "Makefile", MAKE);
    put(
        &dir,
        "docs/process/audits/x.md",
        "---\ntitle: t\nno colon here\ncovers:\n---\n",
    );
    commit(&dir);
    let head = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["update-ref", "refs/remotes/origin/main", &head]);
    assert_eq!(super::base(&dir), head);
    put(
        &dir,
        "docs/process/audits/x.md",
        "---\ntitle: t\nno colon there\ncovers:\n---\n",
    );
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    let said = judged(&dir);
    assert!(said
        .stderr
        .contains("docs/process/audits/x.md: `for:` is missing"));
    assert!(said.stderr.contains("new_hooks.rs"));
}

// At a hand-in the delta is read from the base it names: a staged batch's guard below that base is not the work's, and the work's own,
// uncommitted on the base, is.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.delta_alone.
#[test]
fn at_a_hand_in_the_delta_is_read_from_the_base_it_names() {
    let dir = base("hand-in");
    let git = |args: &[&str]| karo_gate_core::record::repo::git(&dir, args);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(&dir, "rust/guard/src/guards/staged_hooks.rs", "// staged\n");
    commit(&dir);
    let at_base = git(&["rev-parse", "HEAD"]);
    let at = || karo_gate_core::delta_base::with(at_base.trim(), || judged(&dir));
    assert_eq!(judged(&dir).code, 1);
    assert_eq!(at().code, 0);
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    let said = at();
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("new_hooks.rs") && !said.stderr.contains("staged_hooks.rs"));
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.threshold_constant.
#[test]
fn a_tooling_crates_threshold_is_read() {
    let dir = base("tooling-const");
    put(
        &dir,
        "rust/gate/crates/pages/src/x.rs",
        "const BUNDLE_TOKENS: usize = 9;\n",
    );
    assert!(judged(&dir).stderr.contains("`BUNDLE_TOKENS`"));
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.threshold_constant.
#[test]
fn a_duration_threshold_in_the_landing_crates_is_read() {
    assert_eq!(
        super::detect::const_name("const CLAIMS_WAIT: Duration = Duration::from_secs(5);"),
        Some("CLAIMS_WAIT")
    );
    let dir = base("land-const");
    put(
        &dir,
        "rust/gate/crates/land/src/land/x.rs",
        "pub(super) const COMMIT_TRIES: u32 = 3;\n",
    );
    assert!(judged(&dir).stderr.contains("`COMMIT_TRIES`"));
}

// Would catch one malformed entry refusing every work after it, a work that edits that entry or leans on it passing, or a base git cannot
// read taken as nothing changed.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.entry_whole.
#[test]
fn an_older_entrys_fault_is_told_and_refuses_only_work_that_changes_or_needs_it() {
    let dir = base("older");
    let stub = "docs/process/audits/stub.md";
    put(&dir, stub, &ENTRY.replace("threshold: t\n", ""));
    commit(&dir);
    let fault = format!("{stub}: `threshold:` is missing or empty");
    let line = format!("{}{fault} - an older entry", super::TOLD);
    put(&dir, "docs/x.md", "x\n");
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    assert!(said.stdout.starts_with(&line), "{}", said.stdout);
    // told beside a refusal of the work's own, and no part of it
    put(&dir, ".claude/agents/new-check.md", "x\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(said.stdout.starts_with(&line), "{}", said.stdout);
    assert!(!said.stderr.contains(stub), "{}", said.stderr);
    std::fs::remove_file(dir.join(".claude/agents/new-check.md")).unwrap();
    // the replay over commits reads the same
    commit(&dir);
    let replay = |from: &str| super::range(&dir, from, "HEAD", false);
    let said = replay("HEAD^");
    assert_eq!(said.code, 0, "{said:?}");
    assert!(said.stdout.contains(&line), "{}", said.stdout);
    for from in ["HEAD^^", "no-such-base"] {
        let said = replay(from);
        assert_eq!(said.code, 1, "{from}: {said:?}");
        assert!(said.stderr.contains(&fault), "{}", said.stderr);
    }
    // the guard its `covers:` line names is added: a stub silences nothing
    let guard = "rust/guard/src/guards/new_hooks.rs";
    put(&dir, guard, "// new\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains(&fault), "{}", said.stderr);
    std::fs::remove_file(dir.join(guard)).unwrap();
    // edited and left malformed, it is the work's
    put(&dir, stub, &ENTRY.replace("threshold: t\n", "threshold:\n"));
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains(&fault), "{}", said.stderr);
    assert!(!said.stdout.contains(super::TOLD), "{}", said.stdout);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.entry_whole.
#[test]
fn a_declined_option_is_an_entry_and_a_third_kind_is_malformed() {
    let declined = parse(
        "docs/process/audits/no.md",
        &ENTRY.replace("kind: adopted", "kind: declined"),
    );
    assert!(problems(&declined).is_empty());
    assert!(list(&[declined], "2026-11-26", &[]).contains("[declined] the x guard"));
    let odd = problems(&parse(
        "e.md",
        &ENTRY.replace("kind: adopted", "kind: maybe"),
    ));
    assert_eq!(odd.len(), 1);
    assert!(odd[0].contains("`kind:` is `adopted`"));
}
