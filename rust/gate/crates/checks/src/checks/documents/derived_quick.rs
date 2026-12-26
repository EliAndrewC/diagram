// Every derived file is checked by `make quick`. `make done`'s preflight (`rust/gate/crates/measure/src/preflight.rs`, `DERIVED`)
// regenerates each one and names it to commit. If `make quick`, which the closing checks run, did not look at one of them, a stale copy
// would pass every check a builder runs and turn the whole gate red much later. So each target that preflight regenerates has a line in
// `make quick`'s recipe that checks it, and a derived file newly added to preflight fails here until quick checks it.
//
// That each check fails on a stale file is tested in its own crate: `building_maps`'s `programs/tests.rs`, `research`'s `tools/glossary/tests.rs`
// and `cohort`'s `make_docs` tests. The first two also hold the command that regenerates the file.

use std::path::Path;

use super::{makefile, re, read};

// PROCESS: `GATE_PREFLIGHT_FIRST.derived_in_quick`
// Each derived target preflight regenerates, and the line of `make quick` that checks it.
const CHECKED: [(&str, &str); 3] = [
    ("docs", "make-docs . --check"),
    (
        "building-programs",
        "building-maps building-programs --check",
    ),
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

// How a line of the recipe calls the gate's binary, up to the words it is given.
const GATE_CALL: &str = "l7r-gate.sh\" ";

// PROCESS: `GATE_PREFLIGHT_FIRST.quick_engine_last`
// The engine check runs last. `building-maps ...` first builds `l7r-building-maps` where it is stale, which took 342 s from nothing, and every other line
// of `_quick` takes seconds at most, so a cheap check placed after it would report its fault only once the build was done. Each cheap check
// line after an engine line is named. A recipe with no engine line this can read is named too: a call written in a form it does not know
// would otherwise leave the order unchecked in silence.
fn order_problems(makefile: &str) -> Vec<String> {
    // a line may keep the gate's path in `g` and call it as `"$$g"`: the same call
    let quick = quick_lines(makefile).replace("\"$$g\" ", GATE_CALL);
    let engine = format!("{GATE_CALL}building-maps ");
    let checks: Vec<&str> = quick.lines().filter(|l| l.contains(GATE_CALL)).collect();
    let Some(first_engine) = checks.iter().position(|l| l.contains(&engine)) else {
        return vec!["no line of `_quick:` in the Makefile reads as the engine build, so its order is not checked - call it as `l7r-gate.sh\" building-maps ...` or `\"$$g\" building-maps ...`, or teach `order_problems` in derived_quick.rs the new form".to_owned()];
    };
    checks[first_engine..]
        .iter()
        .filter(|l| !l.contains(&engine))
        .map(|l| {
            let what = l.rsplit(GATE_CALL).next().unwrap_or(l);
            format!("make quick runs the cheap `{what}` after an engine build (`building-maps`, the longest step from a cold cache) - move the `building-maps` line below it, last in `_quick:` in the Makefile")
        })
        .collect()
}

// `make quick` is the document checks and the engine build alone, so that a light tree, which runs the first of the two before its hand-in,
// meets every other check quick has; else the fix.
// PROCESS: `GATE_PREFLIGHT_FIRST.quick_engine_last`
fn past_doc_checks(makefile: &str) -> Option<String> {
    let own = recipe(makefile, "_quick");
    let checks: Vec<&str> = own.lines().filter(|l| l.contains("l7r-gate.sh")).collect();
    let alone = checks.len() == 1 && checks[0].contains(" building-maps building-programs --check");
    let split =
        own.contains(" _doc-checks") && !recipe(makefile, "_doc-checks").contains("building-maps");
    (!alone || !split).then(|| "`_quick:` in the Makefile must run `_doc-checks` and the one `building-maps building-programs --check` line, nothing else - move any other check into `_doc-checks:`, so that a light tree runs it too".to_owned())
}

// The scan over the Makefile and preflight's list.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let makefile = makefile(root);
    let preflight = read(&root.join("rust/gate/crates/measure/src/preflight.rs"));
    let mut bad = problems(&makefile, &preflight);
    bad.extend(order_problems(&makefile));
    bad.extend(past_doc_checks(&makefile));
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts GATE_PREFLIGHT_FIRST.quick_engine_last.
    #[test]
    fn a_cheap_check_after_the_engine_line_is_named() {
        let g = "\t@\"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\"";
        let late = format!("_quick:\n{g} check md-size\n{g} building-maps building-programs --check\n{g} check process-idents .\n");
        let said = order_problems(&late);
        assert_eq!(said.len(), 1);
        assert!(said[0].contains("the cheap `check process-idents .` after an engine build"));
        let apart = format!("_quick:\n{g} building-maps building-programs --check\n\t@$(MAKE) --no-print-directory _doc-checks\n\n_doc-checks:\n{g} check md-size\n");
        assert!(order_problems(&apart)[0].contains("the cheap `check md-size` after"));
        let last =
            format!("_quick:\n{g} check md-size\n{g} building-maps building-programs --check\n");
        assert!(order_problems(&last).is_empty());
        // the engine line as the Makefile writes it: the gate's path held in `g`, its skip switch before it
        let held = "\t@g=\"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\"; \"$$g\" switches map-skip \"make quick's building-maps building-programs --check\" || \"$$g\" building-maps building-programs --check";
        let docs = "\t@$(MAKE) --no-print-directory _doc-checks";
        let after = format!("\n_doc-checks:\n{g} check md-size\n");
        let said = order_problems(&format!("_quick:\n{held}\n{docs}\n{after}"));
        assert_eq!(said.len(), 1);
        assert!(said[0].contains("the cheap `check md-size` after"));
        assert!(order_problems(&format!("_quick:\n{docs}\n{held}\n{after}")).is_empty());
        // an engine line in a form this does not read is said, never passed
        let unread = order_problems(&format!(
            "_quick:\n{g} check md-size\n\t@$(GATE) building-maps x\n"
        ));
        assert!(unread[0].contains("reads as the engine build"));
    }

    // Asserts GATE_PREFLIGHT_FIRST.derived_in_quick.
    #[test]
    fn a_missing_check_line_and_an_unknown_derived_target_are_named() {
        let pre = r#"const DERIVED: [&str; 2] = ["glossary", "footnote-census"];"#;
        let make =
        "_quick:\n\t@x record check glossary\n\nother:\n\t@x building-maps building-programs --check\n";
        assert_eq!(problems(make, pre).len(), 1);
        assert!(problems(make, pre)[0]
            .contains("`make footnote-census` and make quick checks no such file"));
        let make = "_quick:\n\t@x check file-scale .\n";
        let said = problems(make, pre).join("\n");
        assert!(said.contains("does not check `make glossary`'s file"));
        assert!(problems(make, "nothing")[0].contains("no `const DERIVED`"));
    }

    // Would catch a check added to `make quick` past what a light tree runs of it, which no light hand-in would then meet.
    // Asserts GATE_PREFLIGHT_FIRST.quick_engine_last.
    #[test]
    fn a_check_quick_runs_past_the_doc_checks_and_the_build_is_named() {
        let g = "\t@\"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\"";
        let docs = "\t@$(MAKE) --no-print-directory _doc-checks\n";
        let build = "building-maps building-programs --check";
        let whole = format!("_quick:\n{docs}{g} {build}\n\n_doc-checks:\n{g} check md-size\n");
        assert_eq!(past_doc_checks(&whole), None);
        for other in [
            format!("_quick:\n{docs}{g} check md-size\n{g} {build}\n"),
            format!("_quick:\n{g} {build}\n"),
            format!("_quick:\n{docs}{g} {build}\n\n_doc-checks:\n{g} {build}\n"),
        ] {
            assert!(past_doc_checks(&other).unwrap().contains("a light tree"));
        }
    }
}
