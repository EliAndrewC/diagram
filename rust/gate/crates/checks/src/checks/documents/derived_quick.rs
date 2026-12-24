// Every derived file is checked by `make quick`. `make done`'s preflight (`rust/gate/crates/measure/src/preflight.rs`, `DERIVED`)
// regenerates each one and names it to commit. If `make quick`, which the closing checks run, did not look at one of them, a stale copy
// would pass every check a builder runs and turn the whole gate red much later. So each target that preflight regenerates has a line in
// `make quick`'s recipe that checks it, and a derived file newly added to preflight fails here until quick checks it.
//
// That each check fails on a stale file is tested in its own crate: `mode_a`'s `programs/tests.rs`, `research`'s `tools/glossary/tests.rs`
// and `cohort`'s `make_docs` tests. The first two also hold the command that regenerates the file.

use super::{re, read, root};

// PROCESS: `GATE_PREFLIGHT_FIRST.derived_in_quick`
// Each derived target preflight regenerates, and the line of `make quick` that checks it.
const CHECKED: [(&str, &str); 3] = [
    ("docs", "make-docs . --check"),
    ("building-programs", "mode-a building-programs --check"),
    ("glossary", "record check glossary"),
];

// The recipe of `target:` in `makefile`: its tab-indented lines after the rule line, up to the first line that is not one.
fn recipe(makefile: &str, target: &str) -> String {
    let head = format!("{target}:");
    makefile
        .lines()
        .skip_while(|l| !l.starts_with(&head))
        .skip(1)
        .take_while(|l| l.starts_with('\t'))
        .collect::<Vec<_>>()
        .join("\n")
}

// The lines `make quick` runs, in order: `_quick`'s recipe, with `_doc-checks`' (what a light tree runs of it) where it calls that.
fn quick_lines(makefile: &str) -> String {
    let own = recipe(makefile, "_quick");
    let lines = own.lines().map(|l| match l {
        l if l.ends_with(" _doc-checks") => recipe(makefile, "_doc-checks"),
        l => l.to_owned(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

// The names in preflight's `const DERIVED: [&str; N] = [...]`.
fn derived(preflight: &str) -> Vec<String> {
    let Ok(Some(c)) = re(r"const DERIVED: \[&str; \d+\] = \[([^\]]*)\]").captures(preflight) else {
        return Vec::new();
    };
    re(r#""([^"]+)""#)
        .captures_iter(&c[1])
        .map_while(Result::ok)
        .map(|n| n[1].to_owned())
        .collect()
}

// Each problem with its fix: a derived target quick does not check, and one this table does not know.
fn problems(makefile: &str, preflight: &str) -> Vec<String> {
    let quick = quick_lines(makefile);
    let mut out = Vec::new();
    for name in derived(preflight) {
        match CHECKED.iter().find(|(t, _)| *t == name) {
            None => out.push(format!(
                "preflight regenerates `make {name}` and make quick checks no such file - add its check line to `_doc-checks:` in the Makefile and to CHECKED here"
            )),
            Some((_, line)) if !quick.contains(line) => out.push(format!(
                "make quick does not check `make {name}`'s file - add `\"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\" {line}` to `_doc-checks:` in the Makefile"
            )),
            Some(_) => {}
        }
    }
    if derived(preflight).is_empty() {
        out.push("no `const DERIVED` in measure/src/preflight.rs - update this test to where preflight lists its derived files".to_owned());
    }
    out
}

// PROCESS: `GATE_PREFLIGHT_FIRST.quick_engine_last`
// The engine check runs last. `mode-a ...` first builds `l7r-mode-a` where it is stale, which took 342 s from nothing, and every other line
// of `_quick` takes seconds at most, so a cheap check placed after it would report its fault only once the build was done. Each cheap check
// line after an engine line is named.
fn order_problems(makefile: &str) -> Vec<String> {
    let quick = quick_lines(makefile);
    let checks: Vec<&str> = quick
        .lines()
        .filter(|l| l.contains("l7r-gate.sh\" "))
        .collect();
    let Some(first_engine) = checks
        .iter()
        .position(|l| l.contains("l7r-gate.sh\" mode-a "))
    else {
        return Vec::new();
    };
    checks[first_engine..]
        .iter()
        .filter(|l| !l.contains("l7r-gate.sh\" mode-a "))
        .map(|l| {
            let what = l.rsplit("l7r-gate.sh\" ").next().unwrap_or(l);
            format!("make quick runs the cheap `{what}` after an engine build (`mode-a`, 342 s cold) - move the `mode-a` line below it, last in `_quick:` in the Makefile")
        })
        .collect()
}

// Asserts GATE_PREFLIGHT_FIRST.quick_engine_last.
#[test]
fn make_quick_runs_its_cheap_checks_before_the_engine_build() {
    assert_eq!(
        order_problems(&read(&root().join("Makefile"))).join("\n"),
        ""
    );
}

// Asserts GATE_PREFLIGHT_FIRST.quick_engine_last.
#[test]
fn a_cheap_check_after_the_engine_line_is_named() {
    let g = "\t@\"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\"";
    let late = format!("_quick:\n{g} check md-size\n{g} mode-a building-programs --check\n{g} check process-idents .\n");
    let said = order_problems(&late);
    assert_eq!(said.len(), 1);
    assert!(said[0].contains("the cheap `check process-idents .` after an engine build"));
    let apart = format!("_quick:\n{g} mode-a building-programs --check\n\t@$(MAKE) --no-print-directory _doc-checks\n\n_doc-checks:\n{g} check md-size\n");
    assert!(order_problems(&apart)[0].contains("the cheap `check md-size` after"));
    let last = format!("_quick:\n{g} check md-size\n{g} mode-a building-programs --check\n");
    assert!(order_problems(&last).is_empty());
    assert!(order_problems(&format!("_quick:\n{g} check md-size\n")).is_empty());
}

// Asserts GATE_PREFLIGHT_FIRST.derived_in_quick.
#[test]
fn make_quick_checks_every_derived_file_preflight_regenerates() {
    let r = root();
    let said = problems(
        &read(&r.join("Makefile")),
        &read(&r.join("rust/gate/crates/measure/src/preflight.rs")),
    );
    assert_eq!(said.join("\n"), "");
}

// Would catch a check added to `make quick` past what a light tree runs of it, which no light hand-in would then meet.
// Asserts GATE_PREFLIGHT_FIRST.quick_engine_last.
#[test]
fn quick_is_the_doc_checks_and_the_engine_build_alone() {
    let makefile = read(&root().join("Makefile"));
    let own = recipe(&makefile, "_quick");
    let checks: Vec<&str> = own.lines().filter(|l| l.contains("l7r-gate.sh")).collect();
    let build = " mode-a building-programs --check";
    let alone = checks.len() == 1 && checks[0].contains(build);
    assert!(alone, "{checks:?}");
    assert!(own.contains(" _doc-checks") && !recipe(&makefile, "_doc-checks").contains("mode-a"));
}

// Asserts GATE_PREFLIGHT_FIRST.derived_in_quick.
#[test]
fn a_missing_check_line_and_an_unknown_derived_target_are_named() {
    let pre = r#"const DERIVED: [&str; 2] = ["glossary", "footnote-census"];"#;
    let make =
        "_quick:\n\t@x record check glossary\n\nother:\n\t@x mode-a building-programs --check\n";
    assert_eq!(problems(make, pre).len(), 1);
    assert!(problems(make, pre)[0]
        .contains("`make footnote-census` and make quick checks no such file"));
    let make = "_quick:\n\t@x check file-scale .\n";
    let said = problems(make, pre).join("\n");
    assert!(said.contains("does not check `make glossary`'s file"));
    assert!(problems(make, "nothing")[0].contains("no `const DERIVED`"));
}
