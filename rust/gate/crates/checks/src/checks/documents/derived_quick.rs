//! The derived files are checked by `make quick` (feature 451 T198; the GM 2026-11-23, "check whether there are any other gaps like
//! this"; the gap audit's item 10). `make done`'s preflight (`measure/src/preflight.rs`, `DERIVED`) regenerates each derived file and
//! names it to commit, but `make quick` and the closing checks did not look at two of them, so a stale `docs/guidance/maps/building-programs.md` or
//! glossary passed every check a builder runs and cost a red `make done`, about an hour each time (372's wave 106 met
//! `building-programs.md` stale twice). So each derived target preflight regenerates has its `--check` line in `make quick`'s recipe,
//! which the closing checks run, and a new derived file added to preflight is red here until quick checks it.
//!
//! A stale file through each check fails naming its regenerate command, pinned in its own crate: `mode_a`'s
//! `programs/tests.rs` ("is STALE - run `make building-programs`"), `research`'s `tools/glossary/tests.rs` ("STALE against its
//! per-term files - run `make glossary`") and `cohort`'s `make_docs` tests ("run `make docs`").

use super::{re, read, root};

/// PROCESS: `GATE_PREFLIGHT_FIRST.derived_in_quick` - The gate begins with the checks that cost seconds, and gives no green on a tree that moved while it ran
/// Each derived target preflight regenerates, and the line of `make quick` that checks it (each 0.05 to 0.11 s, measured 2026-11-23;
/// `building-programs` 0.7 s warm but 342 s where it builds a stale `l7r-mode-a` first, measured 2026-12-12 - so it runs last).
const CHECKED: [(&str, &str); 3] = [
    ("docs", "make-docs . --check"),
    ("building-programs", "mode-a building-programs --check"),
    ("glossary", "record check glossary"),
];

/// The recipe of `target:` in `makefile`: its tab-indented lines after the rule line, up to the first line that is not one.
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

/// The names in preflight's `const DERIVED: [&str; N] = [...]`.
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

/// Each problem with its fix: a derived target quick does not check, and one this table does not know.
fn problems(makefile: &str, preflight: &str) -> Vec<String> {
    let quick = recipe(makefile, "_quick");
    let mut out = Vec::new();
    for name in derived(preflight) {
        match CHECKED.iter().find(|(t, _)| *t == name) {
            None => out.push(format!(
                "preflight regenerates `make {name}` and make quick checks no such file - add its check line to `_quick:` in the Makefile and to CHECKED here"
            )),
            Some((_, line)) if !quick.contains(line) => out.push(format!(
                "make quick does not check `make {name}`'s file - add `\"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\" {line}` to `_quick:` in the Makefile"
            )),
            Some(_) => {}
        }
    }
    if derived(preflight).is_empty() {
        out.push("no `const DERIVED` in measure/src/preflight.rs - update this test to where preflight lists its derived files".to_owned());
    }
    out
}

/// PROCESS: `GATE_PREFLIGHT_FIRST.quick_engine_last` - The gate begins with the checks that cost seconds, and gives no green on a tree that moved while it ran
/// THE ENGINE CHECK LAST (477 T409; the checks that cost seconds first): `mode-a ...` builds
/// `l7r-mode-a` from the tree's own sources where it is stale (342 s cold in pool tree b4, 0.7 s warm, measured 2026-12-12), and
/// every other line of `_quick` took 0.07 to 3.4 s, so a cheap check after it (`process-idents`' `escapes_backticked`, `md-size`)
/// went red only after the build - about 100 s, twice in 483 T33's conversion. Each cheap check line after an engine line is named.
fn order_problems(makefile: &str) -> Vec<String> {
    let quick = recipe(makefile, "_quick");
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

#[test]
fn make_quick_runs_its_cheap_checks_before_the_engine_build() {
    assert_eq!(
        order_problems(&read(&root().join("Makefile"))).join("\n"),
        ""
    );
}

#[test]
fn a_cheap_check_after_the_engine_line_is_named() {
    let g = "\t@\"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\"";
    let late = format!("_quick:\n{g} check md-size\n{g} mode-a building-programs --check\n{g} check process-idents .\n");
    let said = order_problems(&late);
    assert_eq!(said.len(), 1);
    assert!(said[0].contains("the cheap `check process-idents .` after an engine build"));
    let last = format!("_quick:\n{g} check md-size\n{g} mode-a building-programs --check\n");
    assert!(order_problems(&last).is_empty());
    assert!(order_problems(&format!("_quick:\n{g} check md-size\n")).is_empty());
}

#[test]
fn make_quick_checks_every_derived_file_preflight_regenerates() {
    let r = root();
    let said = problems(
        &read(&r.join("Makefile")),
        &read(&r.join("rust/gate/crates/measure/src/preflight.rs")),
    );
    assert_eq!(said.join("\n"), "");
}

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
