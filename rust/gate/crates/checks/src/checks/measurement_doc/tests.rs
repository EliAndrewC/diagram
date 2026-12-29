use std::path::Path;

use super::{cli, judge, Entry, NAMED};
use crate::checks::tests::put;

const MOD: &str = "rust/gate/crates/measure/src/measure";

// A fixture Makefile: `measure-a` and `map` by rule 1's gate pattern, `measure-b` by it too, `review-census` by rule 2's
// `reviews census`, `hand-count` running no subcommand or script, `tidy` and `maps-moved` acting only, `x-var` with an `export` line.
const MAKEFILE: &str = "\
FOO := 1
measure-a: ## [m] a figure
\t@\"$$root/scripts/gates/karo-gate.sh\" measure a
measure-b: ## [m] b
\t@\"$$root/scripts/gates/karo-gate.sh\" measure b
map: ## [m] the map, its time beside it
\t@\"$$root/scripts/gates/karo-gate.sh\" measure map-time
review-census: ## [m] the census
\t@\"$$r/scripts/gates/karo-gate.sh\" reviews census --all
reviewer-census-old: ## [m] a longer subcommand is not the entry's
\t@\"$$r/scripts/gates/karo-gate.sh\" reviews census-old
hand-count: ## [m] a count by hand
\t@echo 3
tidy: ## [project] acts
\t@echo tidy
maps-moved: ## [project] acts
\t@echo moved
x-var: export X = 1
x-var: ## [project] acts
\t@echo $$X
";

const LIST: &str = "\
{\"target\": \"tidy\", \"reason\": \"its help line names no figure\"}
{\"target\": \"maps-moved\", \"reason\": \"it acts\"}
{\"target\": \"x-var\", \"reason\": \"it acts\"}
{\"target\": \"reviewer-census-old\", \"reason\": \"a list\"}
{\"target\": \"hand-count\", \"reason\": \"not yet judged\"}
";

const DOC: &str = "\
`make measure-a`, `make measure-b` and `make map` by rule 1; `make review-census` by rule 2; `make maps-moved` beside them.
`rust/gate/crates/measure/src/measure/one.rs` and `rust/gate/crates/measure/src/measure/two.rs`.
";

const SIX: [Entry; 1] = [Entry::Subcommand("reviews census")];

fn fixture(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = crate::checks::scratch(&format!("measurement-doc-{tag}"));
    // the targets stand in a file the Makefile includes (S1813)
    put(&dir, "Makefile", "include $(MAKE_PARTS)x.mk\n");
    put(&dir, "scripts/make/x.mk", MAKEFILE);
    put(&dir, ".tooling/logs/measurement-ruled-out.jsonl", LIST);
    put(&dir, "docs/process/measurement.md", DOC);
    for m in ["one.rs", "two.rs", "one/sub.rs", "notes.txt"] {
        put(&dir, &format!("{MOD}/{m}"), "");
    }
    dir
}

fn problems(dir: &Path, named: &[Entry]) -> Vec<String> {
    judge(dir, named).problems
}

fn doc_without(dir: &Path, gone: &str) {
    put(dir, "docs/process/measurement.md", &DOC.replace(gone, "x"));
}

// Asserts MEASURING_DESCRIBED_ONCE.report_named and MEASURING_DESCRIBED_ONCE.module_named.
#[test]
fn naming_every_target_and_module_passes() {
    let dir = fixture("pass");
    let v = judge(&dir, &SIX);
    assert_eq!(v.problems, Vec::<String>::new());
    assert_eq!(v.summary, "4 measurement targets named (3 by rule 1, 1 by rule 2), 2 modules named, 5 targets ruled out");
}

// Asserts MEASURING_DESCRIBED_ONCE.report_named.
#[test]
fn a_rule_one_target_missing_from_the_document_fails() {
    let dir = fixture("rule1");
    doc_without(&dir, "`make measure-a`");
    assert_eq!(problems(&dir, &SIX), ["`make measure-a` (rule 1: its recipe runs the gate's measure subcommand) is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - add its line to section 6"]);
}

// Asserts MEASURING_DESCRIBED_ONCE.report_named.
#[test]
fn make_review_census_missing_from_the_document_fails() {
    let dir = fixture("census");
    doc_without(&dir, "`make review-census`");
    assert_eq!(problems(&dir, &SIX), ["`make review-census` (rule 2: its recipe runs the gate subcommand `reviews census`) is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - add its line to section 6"]);
}

// Asserts MEASURING_DESCRIBED_ONCE.module_named.
#[test]
fn a_module_missing_from_the_document_fails_and_a_submodule_is_not_asked() {
    let dir = fixture("module");
    doc_without(&dir, "rust/gate/crates/measure/src/measure/two.rs");
    assert_eq!(problems(&dir, &SIX), ["rust/gate/crates/measure/src/measure/two.rs is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - name it by that path in the reference table, or in its report's line"]);
}

// A measurement module may stand in any crate of the gate, whatever its name (`core`, `tree` and `trials` hold some), so one the
// document misses fails wherever it is. A `measure` directory elsewhere in a crate holds none.
// Asserts MEASURING_DESCRIBED_ONCE.module_named.
#[test]
fn a_module_of_any_crate_missing_from_the_document_fails() {
    let dir = fixture("any-crate");
    put(
        &dir,
        "rust/gate/crates/semantic/src/search/measure/tests.rs",
        "",
    );
    for krate in ["measure_time", "core", "unheard_of"] {
        let module = format!("rust/gate/crates/{krate}/src/measure/three.rs");
        put(&dir, &module, "");
        assert_eq!(problems(&dir, &SIX), [format!("{module} is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - name it by that path in the reference table, or in its report's line")]);
        put(
            &dir,
            "docs/process/measurement.md",
            &format!("{DOC}`{module}`\n"),
        );
        assert_eq!(problems(&dir, &SIX), Vec::<String>::new());
        std::fs::remove_file(dir.join(&module)).unwrap();
        put(&dir, "docs/process/measurement.md", DOC);
    }
}

// The document is split into a head and its parts (`docs/process/measurement/part-N.md`), so a target or a module named in a part alone is
// named, as one in the head is; a file there that is not `.md` names nothing.
// Asserts MEASURING_DESCRIBED_ONCE.one_document.
#[test]
fn a_target_or_module_named_in_a_part_of_the_document_is_named() {
    let dir = fixture("parts");
    put(
        &dir,
        "docs/process/measurement.md",
        &DOC.replace("`make measure-a`", "x")
            .replace("rust/gate/crates/measure/src/measure/two.rs", "x"),
    );
    put(
        &dir,
        "docs/process/measurement/part-2.md",
        "## 6. The reports\n\n- `make measure-a`: a figure\n",
    );
    put(
        &dir,
        "docs/process/measurement/part-3.md",
        "| two | `rust/gate/crates/measure/src/measure/two.rs` |\n",
    );
    assert_eq!(problems(&dir, &SIX), Vec::<String>::new());
    put(&dir, "docs/process/measurement/part-3.md", "");
    put(
        &dir,
        "docs/process/measurement/notes.txt",
        "rust/gate/crates/measure/src/measure/two.rs\n",
    );
    assert_eq!(problems(&dir, &SIX), ["rust/gate/crates/measure/src/measure/two.rs is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - name it by that path in the reference table, or in its report's line"]);
}

// Asserts MEASURING_DESCRIBED_ONCE.report_named.
#[test]
fn naming_only_a_longer_target_does_not_name_the_shorter() {
    let dir = fixture("longer");
    doc_without(&dir, "`make map`");
    assert_eq!(problems(&dir, &SIX), ["`make map` (rule 1: its recipe runs the gate's measure subcommand) is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - add its line to section 6"]);
    put(
        &dir,
        "docs/process/measurement.md",
        &format!("{DOC}\nremake map\n"),
    );
    assert_eq!(problems(&dir, &SIX).len(), 0);
    put(
        &dir,
        "docs/process/measurement.md",
        &DOC.replace("`make map`", "`make map_x`"),
    );
    assert_eq!(problems(&dir, &SIX).len(), 1);
}

// Asserts MEASURING_DESCRIBED_ONCE.lists_kept_true.
#[test]
fn a_listed_entry_no_recipe_or_target_answers_is_stale() {
    let dir = fixture("stale");
    let named = [
        Entry::Subcommand("reviews census"),
        Entry::Subcommand("reviews calibration"),
        Entry::Script("scripts/gates/review-cost.sh"),
        Entry::Name("gone-count"),
    ];
    assert_eq!(problems(&dir, &named), [
        "rule 2's entry `reviews calibration` (a gate subcommand) is stale: no Makefile recipe runs the gate with it - drop or re-key it in NAMED, rust/gate/crates/checks/src/checks/measurement_doc.rs",
        "rule 2's entry `scripts/gates/review-cost.sh` (a script path) is stale: no Makefile recipe runs it - drop or re-key it in NAMED, rust/gate/crates/checks/src/checks/measurement_doc.rs",
        "rule 2's entry `gone-count` (a target name) is stale: no Makefile target has that name - drop or re-key it in NAMED, rust/gate/crates/checks/src/checks/measurement_doc.rs",
    ]);
}

// Asserts MEASURING_DESCRIBED_ONCE.report_named.
#[test]
fn a_target_entered_by_name_passes_named_and_fails_dropped() {
    let dir = fixture("name");
    put(
        &dir,
        ".tooling/logs/measurement-ruled-out.jsonl",
        &LIST.replace(
            "{\"target\": \"hand-count\", \"reason\": \"not yet judged\"}\n",
            "",
        ),
    );
    put(
        &dir,
        "docs/process/measurement.md",
        &format!("{DOC}Section 6: `make hand-count`.\n"),
    );
    let named = [
        Entry::Subcommand("reviews census"),
        Entry::Name("hand-count"),
    ];
    let v = judge(&dir, &named);
    assert_eq!(v.problems, Vec::<String>::new());
    assert!(
        v.summary
            .starts_with("5 measurement targets named (3 by rule 1, 2 by rule 2)"),
        "{}",
        v.summary
    );
    put(&dir, "docs/process/measurement.md", DOC);
    assert_eq!(problems(&dir, &named), ["`make hand-count` (rule 2: a target entered by its name) is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - add its line to section 6"]);
}

// Asserts MEASURING_DESCRIBED_ONCE.report_named.
#[test]
fn a_script_entry_finds_the_targets_running_it() {
    let dir = fixture("script");
    put(
        &dir,
        "Makefile",
        &format!("{MAKEFILE}cost: ## [m] the cost\n\t@scripts/gates/review-cost.sh --all\n"),
    );
    let named = [
        Entry::Subcommand("reviews census"),
        Entry::Script("scripts/gates/review-cost.sh"),
    ];
    assert_eq!(problems(&dir, &named), ["`make cost` (rule 2: its recipe runs the script `scripts/gates/review-cost.sh`) is not named in docs/process/measurement.md or its parts under docs/process/measurement/ - add its line to section 6"]);
}

// Asserts MEASURING_DESCRIBED_ONCE.others_ruled_out.
#[test]
fn a_new_target_neither_placed_nor_ruled_out_fails_named_or_not() {
    let dir = fixture("new");
    put(
        &dir,
        "Makefile",
        &format!("{MAKEFILE}fresh: ## [project] new\n\t@echo new\n"),
    );
    let said = ["Makefile target `fresh` is neither a measurement target nor ruled out - if its help line says it reports a figure of the project's or the engine's work, enter it in NAMED (rust/gate/crates/checks/src/checks/measurement_doc.rs, by the gate subcommand or script its recipe runs, else by its name) and give it a line in docs/process/measurement.md's section 6 (its part is listed there); else add {\"target\": \"fresh\", \"reason\": \"<why it reports no figure>\"} to .tooling/logs/measurement-ruled-out.jsonl"];
    assert_eq!(problems(&dir, &SIX), said);
    put(
        &dir,
        "docs/process/measurement.md",
        &format!("{DOC}`make fresh`\n"),
    );
    assert_eq!(problems(&dir, &SIX), said);
}

// Asserts MEASURING_DESCRIBED_ONCE.lists_kept_true.
#[test]
fn a_bad_ruled_out_entry_fails() {
    let dir = fixture("list");
    let list = LIST.replace(
        "\"x-var\", \"reason\": \"it acts\"",
        "\"x-var\", \"reason\": \" \"",
    );
    put(&dir, ".tooling/logs/measurement-ruled-out.jsonl", &format!("{list}{{\"target\": \"tidy\", \"reason\": \"again\"}}\n{{\"target\": \"tidy\", \"reason\": \"\"}}\n{{\"target\": \"map\", \"reason\": \"a figure beside its work\"}}\n{{\"target\": \"review-census\", \"reason\": \"a list\"}}\n{{\"target\": \"nowhere\", \"reason\": \"gone\"}}\n\n[1]\n{{\"target\": \"tidy\"}}\n"));
    assert_eq!(problems(&dir, &SIX), [
        ".tooling/logs/measurement-ruled-out.jsonl:3: `x-var` has an empty reason - say why it reports no figure of the project's or the engine's work",
        ".tooling/logs/measurement-ruled-out.jsonl:6: `tidy` is listed twice - drop this line",
        ".tooling/logs/measurement-ruled-out.jsonl:7: `tidy` is listed twice - drop this line",
        ".tooling/logs/measurement-ruled-out.jsonl:8: `map` is a measurement target (rule 1: its recipe runs the gate's measure subcommand), so it cannot be ruled out - drop this line",
        ".tooling/logs/measurement-ruled-out.jsonl:9: `review-census` is a measurement target (rule 2: its recipe runs the gate subcommand `reviews census`), so it cannot be ruled out - drop this line",
        ".tooling/logs/measurement-ruled-out.jsonl:10: `nowhere` names no Makefile target - drop this line",
        ".tooling/logs/measurement-ruled-out.jsonl:12: not a JSON object with a string `target` and `reason` - write {\"target\": \"<name>\", \"reason\": \"<why>\"}",
        ".tooling/logs/measurement-ruled-out.jsonl:13: not a JSON object with a string `target` and `reason` - write {\"target\": \"<name>\", \"reason\": \"<why>\"}",
    ]);
}

// The measured tree (the measure crate there) with no Makefile, no document and no module: each named, the document's loss never
// passed quietly.
// Asserts MEASURING_DESCRIBED_ONCE.measured_tree_only.
#[test]
fn a_missing_file_or_directory_is_named() {
    let dir = crate::checks::scratch("measurement-doc-missing");
    put(&dir, "rust/gate/crates/measure/Cargo.toml", "");
    assert_eq!(problems(&dir, &[]), [
        "Makefile cannot be read - the check reads its targets there",
        "docs/process/measurement.md cannot be read - the measurement document the check holds the targets and modules to",
        "no crate under rust/gate/crates holds a module in its src/measure - re-point MODULES in rust/gate/crates/checks/src/checks/measurement_doc.rs",
    ]);
}

// The fixture with its document gone fails on that and on every target and module the document named.
// Asserts MEASURING_DESCRIBED_ONCE.measured_tree_only.
#[test]
fn the_measured_tree_without_its_document_fails() {
    let dir = fixture("no-doc");
    std::fs::remove_file(dir.join("docs/process/measurement.md")).unwrap();
    let p = problems(&dir, &SIX);
    assert_eq!(p.len(), 7, "{p:?}");
    assert_eq!(p[0], "docs/process/measurement.md cannot be read - the measurement document the check holds the targets and modules to");
    let out = cli(&[dir.display().to_string()], &SIX);
    assert_eq!(out.code, 1);
}

// A tree with no measure crate is not this project's measured tree - a hook suite's fixture repository
// (`tests/hooks/test-sync-with-main.sh`: no Makefile, or one of two targets, and no document) - and the whole check stands down
// there, a stale rule 2 entry, a missing module and an unplaced target included.
// Asserts MEASURING_DESCRIBED_ONCE.measured_tree_only.
#[test]
fn a_tree_without_the_measure_crate_is_nothing_to_check() {
    let dir = crate::checks::scratch("measurement-doc-foreign");
    let said = "no rust/gate/crates/measure: not the measured tree, nothing to check";
    let quiet = |dir: &Path| {
        let v = judge(dir, NAMED);
        assert_eq!(
            (v.problems, v.summary.as_str()),
            (Vec::<String>::new(), said)
        );
        let out = cli(&[dir.display().to_string()], NAMED);
        assert_eq!(
            (out.code, out.stdout),
            (0, format!("check-measurement-doc: clean - {said}\n"))
        );
    };
    quiet(&dir);
    put(
        &dir,
        "Makefile",
        "ci-status:\n\t@echo GATED-LOCAL\nwork-budget-review:\n\t@true\n",
    );
    quiet(&dir);
    put(&dir, "docs/process/measurement.md", "nothing named\n");
    quiet(&dir);
}

#[test]
fn the_command_line_says_clean_or_each_problem() {
    let dir = fixture("cli");
    let root = dir.display().to_string();
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    assert_eq!(cli(&args(&["--x"]), NAMED).code, 2);
    assert_eq!(cli(&args(&[&root, "more"]), NAMED).code, 2);
    let ok = cli(&args(&[&root]), &SIX);
    assert_eq!((ok.code, ok.stdout.as_str()), (0, "check-measurement-doc: clean - 4 measurement targets named (3 by rule 1, 1 by rule 2), 2 modules named, 5 targets ruled out\n"));
    doc_without(&dir, "`make map`");
    let bad = cli(&args(&[&root]), &SIX);
    assert_eq!(bad.code, 1);
    assert!(
        bad.stderr
            .starts_with("check-measurement-doc: `make map` (rule 1"),
        "{}",
        bad.stderr
    );
    assert!(bad.stderr.ends_with("check-measurement-doc: 1 problem; 4 measurement targets named (3 by rule 1, 1 by rule 2), 2 modules named, 5 targets ruled out\n"), "{}", bad.stderr);
    put(
        &dir,
        "docs/process/measurement.md",
        &DOC.replace("`make map`", "x")
            .replace("`make measure-a`", "x"),
    );
    assert!(cli(&args(&[&root]), &SIX).stderr.contains("2 problems; "));
}
