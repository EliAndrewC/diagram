// The audit register's check: a delta that adds a mechanism without an entry, for each kind, then the entry's form, the list and the
// replay.

use std::path::Path;

use super::super::tests::{commit, git, put, repo};
use super::{cli, delta, list, parse, problems, Outcome};

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_owned()).collect()
}

const MAKE: &str = "# the chain\n.PHONY: done\nX := 1\ninclude other.mk\n\ndone: export X := 1\ndone: static ## the gate\n\t$(MAKE) --no-print-directory _quick || exit 1\n_quick:\n\t@true\nstatic:\n\t@x\nother:\n\t@y\n";

const ENTRY: &str = "---\nkind: adopted\ntitle: the x guard\nfor: x\nmeasured: 2026-11-25\nmeasurement: m\ncommand: make x\nfalsifier: f\nthreshold: t\ncost: c\nlast-audited: 2026-11-25\ncadence-days: 30\ncovers: rust/guard/src/guards/new_hooks.rs\n---\nwhy\n";

// A repository at its base: a Makefile, a guard, a constant, an agent.
fn base(tag: &str) -> l7r_base::tempdir::TempDir {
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
        "rust/mode_a/src/a.rs",
        "const ENGINE_MAX_FT: u64 = 9;\n",
    );
    assert_eq!(judged(&dir).code, 0, "{:?}", judged(&dir));
    put(
        &dir,
        "rust/gate/crates/checks/src/checks/y.rs",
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
    let dir = base("make");
    put(&dir, "Makefile", &format!("{MAKE}lonely:\n\t@z\n"));
    assert_eq!(judged(&dir).code, 0, "{:?}", judged(&dir));
    put(
        &dir,
        "Makefile",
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
    let saved = "docs/records/measurements/2026-12-01/levers/";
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
    let _ = l7r_base::untracked::scans();
    assert_eq!(cli(&owned(&["--delta", &root]), &dir).code, 0);
    // the delta asks for the untracked files several times, and one scan answers them all
    assert_eq!(l7r_base::untracked::scans(), 1);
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
    let git = |args: &[&str]| l7r_gate_core::record::repo::git(&dir, args);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(&dir, "rust/guard/src/guards/staged_hooks.rs", "// staged\n");
    commit(&dir);
    let at_base = git(&["rev-parse", "HEAD"]);
    let at = || l7r_gate_core::delta_base::with(at_base.trim(), || judged(&dir));
    assert_eq!(judged(&dir).code, 1);
    assert_eq!(at().code, 0);
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    let said = at();
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("new_hooks.rs") && !said.stderr.contains("staged_hooks.rs"));
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_step_newly_named_is_refused() {
    let dir = base("steps");
    put(
        &dir,
        "rust/gate/crates/cohort/src/push.rs",
        "// the table\n    Row(\"old\", Tool::Gate),\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_run/src/cheap.rs",
        "const GATES: [&str; 2] = [\n    \"a-gate.sh\",\n    \"c-gate.sh\",\n];\nconst CLAIMS: &str = \"c-gate.sh\";\n",
    );
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(
        &dir,
        "rust/gate/crates/cohort/src/push.rs",
        "    Row(\"old\", Tool::Gate),\n    Row(\"new-row\", Tool::Gate),\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_run/src/lib.rs",
        "        self.phase(\"after\", || {\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_run/src/cheap.rs",
        "const GATES: [&str; 3] = [\n    \"a-gate.sh\",\n    // not \"d-gate.sh\"\n    \"b-gate.sh\",\n    \"c-gate.sh\",\n];\nconst CLAIMS: &str = \"e-gate.sh\";\n",
    );
    let said = judged(&dir);
    for name in [
        "push check new-row",
        "landing phase after",
        "landing gate b-gate.sh",
    ] {
        assert!(said.stderr.contains(&format!("`{name}`")), "{name}");
    }
    for name in ["push check old", "gate a-", "gate c-", "gate d-", "gate e-"] {
        assert!(!said.stderr.contains(name), "{name}: {}", said.stderr);
    }
}

// A phase written in any file of a landing crate is read, on one line or with its name on the next, by `phase` or `phase_line`; one that
// moves between those files, one in a comment, a test's own and another crate's are not new.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_phase_written_outside_the_crates_lib_is_refused() {
    let dir = base("phases");
    let run = "rust/gate/crates/land_run/src";
    put(
        &dir,
        &format!("{run}/lib.rs"),
        "        self.phase(\"old\", || {\n",
    );
    commit(&dir);
    put(&dir, &format!("{run}/lib.rs"), "mod long_runs;\n");
    put(
        &dir,
        &format!("{run}/long_runs.rs"),
        "        self.phase(\"old\", || {\n        // self.phase(\"said\", || {\n        self.phase(step, go);\n",
    );
    put(
        &dir,
        &format!("{run}/long_runs/tests.rs"),
        "    land.phase(\"tested\", || Ok(0));\n",
    );
    put(
        &dir,
        "rust/gate/crates/pool/src/draw.rs",
        "    self.phase(\"drawn\", 0);\n",
    );
    let moved = judged(&dir);
    assert_eq!(moved.code, 0, "{}", moved.stderr);
    put(
        &dir,
        &format!("{run}/carry_done.rs"),
        "        self.phase(\"one-line\", || {\n        land.phase(\n            \"next-line\",\n            || Ok(0),\n        );\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_carry/src/lib.rs",
        "        self.phase_line(\"by-line\", began, code);\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    for (name, file) in [
        ("one-line", "land_run/src/carry_done.rs"),
        ("next-line", "land_run/src/carry_done.rs"),
        ("by-line", "land_carry/src/lib.rs"),
    ] {
        let line = said
            .stderr
            .lines()
            .find(|l| l.contains(&format!("`landing phase {name}`")));
        assert!(line.is_some_and(|l| l.contains(file)), "{}", said.stderr);
    }
    for name in ["old", "said", "tested", "drawn"] {
        assert!(!said.stderr.contains(&format!("landing phase {name}")));
    }
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_refusal_added_is_refused_by_its_number() {
    let dir = base("refusals");
    let cheap = "rust/gate/crates/land_run/src/cheap.rs";
    put(&dir, cheap, "stops.push(a);\n");
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(&dir, cheap, "stops.push(a);\nstops.push(b);\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("`landing refusal land/cheap.rs #2`"),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("#1"), "{}", said.stderr);
    assert!(super::detect::refusal_items("land/cheap.rs", "stops.push(a);", "").is_empty());
}

// A base from before the landing's files moved out of the one `land` crate is read at the old paths, so the steps and refusals it already
// held are not new, and one added after the move still is.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.delta_alone.
#[test]
fn a_landing_file_moved_out_of_the_one_land_crate_is_read_at_its_old_path_in_the_base() {
    let dir = base("refusals-moved");
    let (was, now) = (
        "rust/gate/crates/land_run/src/cheap.rs",
        "rust/gate/crates/land_run/src/cheap.rs",
    );
    let (lib_was, lib_now) = (
        "rust/gate/crates/land_run/src/lib.rs",
        "rust/gate/crates/land_run/src/lib.rs",
    );
    put(&dir, was, "stops.push(a);\n");
    put(&dir, lib_was, "        self.phase(\"first\", || {\n");
    commit(&dir);
    std::fs::remove_file(dir.join(was)).unwrap();
    std::fs::remove_file(dir.join(lib_was)).unwrap();
    put(&dir, now, "stops.push(a);\n");
    put(&dir, lib_now, "        self.phase(\"first\", || {\n");
    let moved = judged(&dir);
    assert_eq!(moved.code, 0, "{}", moved.stderr);
    put(&dir, now, "stops.push(a);\nstops.push(b);\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("`landing refusal land/cheap.rs #2`"),
        "{}",
        said.stderr
    );
    assert!(
        !said.stderr.contains("#1`") && !said.stderr.contains("landing phase first"),
        "{}",
        said.stderr
    );
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_refusal_before_the_first_pass_is_a_landing_refusal_too() {
    // the refusal of an unfinished carry-over stands in a file of its own, before the first pass, so reading `cheap.rs` alone misses it
    let dir = base("refusals-unfinished");
    let unfinished = "rust/gate/crates/land_base/src/unfinished.rs";
    put(
        &dir,
        "rust/gate/crates/land_run/src/cheap.rs",
        "stops.push(a);\n",
    );
    commit(&dir);
    put(&dir, unfinished, "stops.push(a);\nstops.push(b);\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{}", said.stderr);
    for k in [1, 2] {
        assert!(
            said.stderr
                .contains(&format!("`landing refusal land/unfinished.rs #{k}`")),
            "{}",
            said.stderr
        );
    }
    assert!(!said.stderr.contains("land/cheap.rs"), "{}", said.stderr);
}

// A landing's rule in the Makefile, and one recipe line, `T258`, that newly calls a script no entry names.
const LAND: &str = "LAND_RUN = \"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\" land\nland: export LAND_NOTE = $(NOTE)\nland:           ## [project] land one task\n\t@$(LAND_RUN) \"$(F)\" \"$(T)\"; rc=$$?; \\\n";
const LAND_END: &str = "\t  $(SCRATCH_TREES); exit $$rc\n";
const T258: &str = "\t  if [ $$rc = 0 ] || [ $$rc = 3 ]; then \"$$(git rev-parse --show-toplevel)/scripts/state-sync.sh\" push --detach || :; fi; \\\n";

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_script_newly_called_from_make_lands_recipe_is_refused_until_an_entry_covers_it() {
    let dir = base("callee");
    put(&dir, "Makefile", &format!("{MAKE}{LAND}{LAND_END}"));
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(&dir, "Makefile", &format!("{MAKE}{LAND}{T258}{LAND_END}"));
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stderr
            .contains("adds a landing script `landing script scripts/state-sync.sh`"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr
            .contains("covers: landing script scripts/state-sync.sh"),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("l7r-gate.sh"), "{}", said.stderr);
    put(
        &dir,
        "docs/process/audits/x.md",
        &ENTRY.replace(
            "rust/guard/src/guards/new_hooks.rs",
            "landing script scripts/state-sync.sh",
        ),
    );
    assert_eq!(judged(&dir).code, 0);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_script_is_read_through_a_variable_and_the_push_scripts_by_name_over_them_all() {
    let dir = base("callee-forms");
    // another target's roster names a script no landing calls, and no landing recipe expands UNUSED
    let other =
        "roster:\n\t@for h in scripts/roster-only.sh; do :; done\n\nUNUSED := scripts/unused.sh\n";
    put(
        &dir,
        "Makefile",
        &format!("{MAKE}{LAND}{LAND_END}{other}land-tooling:\n\t@scripts/moved.sh\n"),
    );
    put(
        &dir,
        "scripts/land-tooling.sh",
        "# calls scripts/commented.sh\n",
    );
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    // a call moved from a recipe into the push's script adds nothing; a variable's value held over two lines, a variable that one
    // expands, a recipe after a blank line and the push scripts' own lines are each read; a recipe after a comment, a glob, a
    // directory, a path with a variable in it and a comment name no script
    let vars = "SCRATCH_TREES = \"$$root/scripts/sweep.sh\" \\\n  $(DEEP) $(DEEP) $(NONE)\nDEEP ?= scripts/deep.sh.\n";
    put(
        &dir,
        "Makefile",
        &format!("{MAKE}{LAND}{LAND_END}{other}{vars}land-tooling:\n\n\t@scripts/land-tooling.sh\n# after\n\t@scripts/after-a-comment.sh\n"),
    );
    put(
        &dir,
        "scripts/land-tooling.sh",
        "# calls scripts/commented.sh\nscripts/moved.sh\ncase x in scripts/*|scripts/gates/) \"$ROOT/scripts/gates/$g.sh\";; esac\n",
    );
    put(
        &dir,
        "scripts/sync-with-main.sh",
        "\"$ROOT/scripts/hooks/new-push.sh\" --go\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    let named: Vec<&str> = said
        .stderr
        .lines()
        .filter_map(|l| l.strip_prefix("covers: landing script "))
        .collect();
    let want = "scripts/deep.sh scripts/hooks/new-push.sh scripts/land-tooling.sh scripts/sweep.sh";
    assert_eq!(named.join(" "), want, "{}", said.stderr);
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

// What the landing's first pass shows of a long refusal (`cohort/src/push.rs`, `bounded`): its first three lines and its last, each cut to
// its first 240 characters. The lane finds the change to blame by a path there.
fn shown(said: &Outcome) -> Vec<String> {
    let lines: Vec<&str> = said.stderr.lines().filter(|l| !l.is_empty()).collect();
    let (last, body) = lines.split_last().unwrap();
    let kept = body.iter().take(3).chain([last]);
    kept.map(|l| l.chars().take(240).collect()).collect()
}

// Would catch a refusal whose findings stand where the landing cuts them away, behind the skeleton or the advice.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last.
#[test]
fn what_the_landing_shows_of_a_refusal_names_each_file_at_fault() {
    let dir = base("tries");
    let knob = "rust/gate/crates/lane_batch/src/fixup_carry.rs";
    let saved = "docs/records/measurements/2026-12-01/levers/";
    put(&dir, knob, "// a knob\nconst TRIES: usize = 3;\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    let named = format!("numeric constant `TRIES` ({knob})");
    assert!(shown(&said)[3].contains(&named), "{}", said.stderr);
    // a measurement beside it: both are shown, the advice on neither's place
    put(&dir, &format!("{saved}results.md"), "x\n");
    let said = judged(&dir);
    assert!(shown(&said)[0].contains(&named), "{}", said.stderr);
    assert!(shown(&said)[3].contains(saved), "{}", said.stderr);
    // four findings of three kinds: each is shown, and nothing else
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    put(
        &dir,
        "docs/process/audits/bad.md",
        &ENTRY
            .replace("kind: adopted", "kind: maybe")
            .replace("new_hooks.rs", "gone_hooks.rs"),
    );
    let said = judged(&dir);
    let seen = shown(&said);
    for want in ["audits/bad.md", knob, "guards/new_hooks.rs", saved] {
        let times = seen.iter().filter(|l| l.contains(want)).count();
        assert_eq!(times, 1, "{want}: {seen:?}");
    }
    // an escape whose reason is too short does not push the one finding off the end
    let short = delta(&dir, Some("no"), &dir.join(".git/log"));
    assert!(short
        .stderr
        .starts_with("audit-register: AUDIT_ENTRY_OK needs a reason"));
    assert!(short.stderr.ends_with(&said.stderr));
}

// The landing scripts a refusal asks an entry for, in its order.
fn scripts_asked(said: &Outcome) -> String {
    said.stderr
        .lines()
        .filter_map(|l| l.strip_prefix("covers: landing script "))
        .collect::<Vec<_>>()
        .join(" ")
}

const GATES: &str = "  local gates=(entry-gate claims-gate) gdir g failed=()\n  [ \"$route\" = GATED ] && gates+=(cohort-gate)\n  for g in \"${gates[@]}\"; do ( \"$ROOT/scripts/gates/$g.sh\" > \"$gdir/$g.log\" ) & done\n";

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_gate_added_to_the_pushs_gates_array_is_a_landing_script() {
    // `scripts/gates/$g.sh` names no one script: the gates are the words of `gates=(...)` and `gates+=(...)`
    let dir = base("gates-array");
    put(&dir, "scripts/sync-with-main.sh", GATES);
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(
        &dir,
        "scripts/sync-with-main.sh",
        &GATES
            .replace("claims-gate)", "claims-gate \"new-gate\")")
            .replace("gates+=(cohort-gate)", "gates+=(cohort-gate later-gate)"),
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    let (got, why) = (scripts_asked(&said), said.stderr);
    let want = "scripts/gates/later-gate.sh scripts/gates/new-gate.sh";
    assert_eq!(got, want, "{why}");
    // a loop over plain words binds them too; a loop over `$@` binds nothing
    put(
        &dir,
        "scripts/sync-with-main.sh",
        &format!("{GATES}for s in one \"two\"; do scripts/each/$s.sh; done\nfor f in \"$@\"; do scripts/x/${{f}}.sh; done\n"),
    );
    assert_eq!(
        scripts_asked(&judged(&dir)),
        "scripts/each/one.sh scripts/each/two.sh",
    );
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_script_called_by_its_callers_own_directory_is_a_landing_script() {
    // `"$(dirname "${BASH_SOURCE[0]}")/state-sync.sh"` is no path written `scripts/...`
    let dir = base("own-dir");
    put(&dir, "scripts/sync-with-main.sh", "true\n");
    commit(&dir);
    put(
        &dir,
        "scripts/sync-with-main.sh",
        concat!(
            "\"$(dirname \"${BASH_SOURCE[0]}\")/state-sync.sh\" restore\n",
            "\"$(dirname \"$0\")/gates/review-gate.sh\" || exit 1\n",
            "G=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")\" && pwd)/gates/l7r-gate.sh\"\n",
            "R=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")/..\" && pwd)/scripts/up.sh\"\n",
        ),
    );
    assert_eq!(
        scripts_asked(&judged(&dir)),
        "scripts/gates/l7r-gate.sh scripts/gates/review-gate.sh scripts/state-sync.sh scripts/up.sh",
    );
    // in the Makefile's recipes `$0` is no script's: nothing resolves
    put(&dir, "scripts/sync-with-main.sh", "true\n");
    put(
        &dir,
        "Makefile",
        &format!("{MAKE}{LAND}\t  \"$$(dirname \"$$0\")/nowhere.sh\"; \\\n{LAND_END}"),
    );
    assert_eq!(scripts_asked(&judged(&dir)), "scripts/gates/l7r-gate.sh");
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_script_a_called_script_calls_is_a_landing_script() {
    // what a landing script calls in its turn, to any depth, a cycle read once
    let dir = base("transitive");
    put(
        &dir,
        "scripts/sync-with-main.sh",
        "\"$ROOT/scripts/helper.sh\" go\n",
    );
    put(&dir, "scripts/helper.sh", "scripts/sync-with-main.sh\n");
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(
        &dir,
        "scripts/helper.sh",
        "scripts/sync-with-main.sh\n\"$(dirname \"$0\")/lib/deeper.sh\"\n",
    );
    // a data file a script names is no landing script
    put(
        &dir,
        "scripts/lib/deeper.sh",
        "scripts/deepest.sh\nSOURCES=(\"$TREE\"/scripts/container/x.pin)\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    let (got, why) = (scripts_asked(&said), said.stderr);
    assert_eq!(got, "scripts/deepest.sh scripts/lib/deeper.sh", "{why}");
    // the replay reads the callees at the commit, not the tree
    commit(&dir);
    let out = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--empty-register"]),
        &dir,
    );
    let read = out.stdout.contains("landing script scripts/deepest.sh");
    assert!(read, "{out:?}");
}

// A measurement this delta saves under `docs/records/measurements/` is refused until an entry of `docs/process/process-decisions.md` or
// `docs/process/audits/` names it - its directory, a file in it, or a loose file.
#[test]
fn a_measurement_saved_without_its_decision_is_refused_until_an_entry_names_it() {
    let dir = base("measured");
    put(
        &dir,
        "docs/records/measurements/2026-12-01/old/results.md",
        "old\n",
    );
    commit(&dir);
    // a measurement already in the base owes nothing here; a new one is refused with both places an entry goes
    put(
        &dir,
        "docs/records/measurements/2026-12-01/levers/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/records/measurements/2026-12-01/levers/run.py",
        "p\n",
    );
    put(
        &dir,
        "docs/records/measurements/2026-12-01/loose-run.md",
        "l\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    for want in [
        "measurement `docs/records/measurements/2026-12-01/levers/`",
        "measurement `docs/records/measurements/2026-12-01/loose-run.md`",
        "docs/process/process-decisions.md",
        "docs/process/audits/<slug>.md",
    ] {
        assert!(said.stderr.contains(want), "{want}: {}", said.stderr);
    }
    assert!(!said.stderr.contains("/old/"), "{}", said.stderr);
    // a name that only starts like it is not its name; the directory named, and a file in the other, pass
    put(
        &dir,
        "docs/process/process-decisions.md",
        "## x\n\nmeasured: docs/records/measurements/2026-12-01/levers-two/ and docs/records/measurements/2026-12-01/loose-run.md.\n",
    );
    let said = judged(&dir);
    assert!(
        said.stderr.contains("2026-12-01/levers/`") && !said.stderr.contains("loose-run"),
        "{}",
        said.stderr
    );
    put(
        &dir,
        "docs/process/audits/m.md",
        &ENTRY.replace(
            "why\n",
            "why: docs/records/measurements/2026-12-01/levers/run.py\n",
        ),
    );
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    assert!(said.stdout.contains("2 measurement(s)"), "{}", said.stdout);
}

// A results file saved into a measurement directory the base already holds is judged too: refused while no entry names that directory,
// passed once one does.
#[test]
fn a_file_added_to_an_unnamed_existing_measurement_is_refused() {
    let dir = base("measured-later");
    put(
        &dir,
        "docs/records/measurements/2026-12-01/old/results.md",
        "old\n",
    );
    commit(&dir);
    put(
        &dir,
        "docs/records/measurements/2026-12-01/old/later.txt",
        "later\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stderr
            .contains("measurement `docs/records/measurements/2026-12-01/old/`"),
        "{}",
        said.stderr
    );
    put(
        &dir,
        "docs/process/process-decisions.md",
        "declined: docs/records/measurements/2026-12-01/old/\n",
    );
    assert_eq!(judged(&dir).code, 0);
}

// The replay over a past delta reads the decisions record and the register at its head, and with no register refuses every measurement it
// saves.
#[test]
fn the_replay_reads_a_measurements_entry_at_its_head() {
    let dir = base("measured-replay");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/records/measurements/2026-12-01/a/results.md",
        "a\n",
    );
    put(&dir, "docs/records/measurements/2026-12-01/b.md", "b\n");
    put(
        &dir,
        "docs/process/process-decisions.md",
        "declined: docs/records/measurements/2026-12-01/a/results.md\n",
    );
    commit(&dir);
    let replay = |extra: &[&str]| {
        let mut args = vec!["--range", "HEAD~1", "HEAD", "--root", &root];
        args.extend(extra);
        cli(&owned(&args), Path::new("/"))
    };
    let said = replay(&[]);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stdout
            .contains("measurement: docs/records/measurements/2026-12-01/b.md")
            && !said.stdout.contains("2026-12-01/a/"),
        "{}",
        said.stdout
    );
    let raw = replay(&["--empty-register"]);
    assert!(
        raw.stdout.contains("2026-12-01/a/") && raw.stdout.contains("b.md"),
        "{}",
        raw.stdout
    );
    put(
        &dir,
        "docs/process/audits/b.md",
        &ENTRY.replace("why\n", "docs/records/measurements/2026-12-01/b.md\n"),
    );
    put(&dir, "docs/process/audits/x.md", ENTRY);
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    commit(&dir);
    assert_eq!(
        cli(
            &owned(&["--range", "HEAD~2", "HEAD", "--root", &root]),
            Path::new("/")
        )
        .code,
        0
    );
}

// The decisions record is a head and its parts (`docs/process/process-decisions/part-N.md`): an entry written in a part names its
// measurement - in the tree and in the replay at a commit - as one in the head does.
#[test]
fn an_entry_in_a_part_of_the_decisions_record_names_its_measurement() {
    let dir = base("measured-part");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/process/process-decisions.md",
        "# head\n\n- [part-1.md](process-decisions/part-1.md): x\n",
    );
    put(
        &dir,
        "docs/records/measurements/2026-12-08/split/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/process/process-decisions/part-1.md",
        "## x\n\nadopted: docs/records/measurements/2026-12-08/split/\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    commit(&dir);
    let replay = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--root", &root]),
        Path::new("/"),
    );
    assert_eq!(replay.code, 0, "{replay:?}");
}

// A register entry split into parts (`docs/process/audits/<stem>/part-N.md`) names its measurement in the tree as it does at a commit: a
// flat reading of the register's directory would miss the parts.
#[test]
fn an_entry_in_a_part_of_a_register_entry_names_its_measurement() {
    let dir = base("measured-audit-part");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/records/measurements/2026-12-08/slot/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/process/audits/x/part-1.md",
        "## x\n\nmeasured: docs/records/measurements/2026-12-08/slot/\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    commit(&dir);
    let replay = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--root", &root]),
        Path::new("/"),
    );
    assert_eq!(replay.code, 0, "{replay:?}");
}
