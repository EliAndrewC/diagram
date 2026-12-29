// A light builder's cargo, rustc and building make targets are refused, the checks that compile nothing pass, a Rust builder's tree is
// never asked, and the list is the Makefile's.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use karo_base::light_builds::BUILDS;

use super::super::light::builds;
use super::{put, refusal, world};

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
#[test]
fn a_light_builder_s_builds_are_refused_and_a_rust_builder_s_pass() {
    let w = world("light", &["T06"], "");
    for cmd in [
        "make rust-test CRATE=x",
        "cargo check",
        "cd a && /x/rustc b.rs",
    ] {
        assert_eq!(refusal(&w.bash(cmd)), None, "{cmd}");
    }
    // the same builder holding a light tree
    let light = w.base.join("light1");
    put(&light.join("x.md"), "x\n");
    let pool = json!({"trees": [{"tree": light, "feature": "470", "tasks": ["T06"], "since": ""}]});
    put(&w.clone.join(".git/builder-pool.json"), &pool.to_string());
    for (cmd, what) in [
        ("make rust-test CRATE=x", "`make rust-test` compiles"),
        (
            "timeout 170 make crate-checks",
            "`make crate-checks` compiles",
        ),
        ("cargo check", "`cargo` compiles"),
        ("cd a && /x/rustc b.rs", "`rustc` compiles"),
    ] {
        let said = w.bash(cmd);
        let text = refusal(&said).unwrap_or_else(|| panic!("passed: {cmd}"));
        assert!(
            text.contains(what)
                && text.contains("light1 is a light tree")
                // a measurement that needs a build is told its way out
                && text.contains("or a measurement needs a build, run `make builder-done` as it stands")
                // and one whose tree holds documents alone the other, which its hand-in would take for the finished task (S1572)
                && text.contains("with no work, or documents alone, run none and report `RUNNER: a Rust builder takes it`"),
            "{text}"
        );
    }
    for cmd in [
        "make builder-checks CRATE=x",
        "make format",
        // the fix the hand-in names for a `///` a light builder wrote
        "make comment-form-fix",
        // its brief's own checks: the suite of a guard on develop's kept build, and quick's lines but the engine build
        "make guard-messages SUITE=context-cap-hooks",
        "make doc-checks",
        "grep -rn 'cargo check' docs",
        "make builder-done T=T06",
    ] {
        assert_eq!(refusal(&w.bash(cmd)), None, "{cmd}");
    }
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
#[test]
fn a_mention_builds_nothing() {
    assert_eq!(builds("echo 'cargo test'; grep rust-test Makefile"), None);
    assert_eq!(builds("make quick").as_deref(), Some("make quick"));
}

// The Makefile's targets that build, read from its recipes, their sub-makes and prerequisites. A `rust` step is read as building unless
// `mark` spares it by name. A new step that compiles nothing, as `rust base` does (it prints a commit), is spared there and never listed in
// BUILDS, which would refuse a light builder a command that builds nothing.
fn built(makefile: &str) -> BTreeSet<String> {
    let re = |p: &str| karo_text::regex::build(p).unwrap();
    let head = re(r"^([A-Za-z0-9_. -]+):(?!=)(.*)$");
    let mark = re(
        r#"(?:karo-gate\.sh"?|"\$\$g") (?:rust (?!(?:base|comments|format|fn-length)\b)|building-maps|hamlet|pool maps? )|\$\(HAMLET_RUN\)|hookrun\.sh|static-run\.sh|rust-compiles\.sh|"\$\$cargo""#,
    );
    let sub = re(r"\$\(MAKE\) (?:--no-print-directory )?([a-z_][\w-]*)");
    let mut runs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut out = BTreeSet::new();
    let mut now: Vec<String> = Vec::new();
    for l in makefile.lines() {
        if l.starts_with('\t') {
            for t in &now {
                let subs = sub
                    .captures_iter(l)
                    .map_while(Result::ok)
                    .map(|c| c[1].to_owned());
                runs.entry(t.clone()).or_default().extend(subs);
                if mark.is_match(l).unwrap() {
                    out.insert(t.clone());
                }
            }
        } else if let Some(c) = head.captures(l).unwrap() {
            let deps = c[2].split("##").next().unwrap_or_default().to_owned();
            if !deps.contains('=') {
                now = c[1].split_whitespace().map(str::to_owned).collect();
                for t in &now {
                    let words = deps.split_whitespace().map(str::to_owned);
                    runs.entry(t.clone()).or_default().extend(words);
                }
            }
        } else if !l.is_empty() && !l.starts_with('#') {
            now.clear();
        }
    }
    // the first two compile nothing over comments and documents, and a light tree runs a guard's suite on develop's kept guard
    let free = ["builder-checks", "format", "guard-messages"];
    out.retain(|t| !free.contains(&t.as_str()));
    loop {
        let more: Vec<String> = runs
            .iter()
            .filter(|(t, r)| {
                !out.contains(*t) && !free.contains(&t.as_str()) && !r.is_disjoint(&out)
            })
            .map(|(t, _)| t.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        out.extend(more);
    }
    // a goal a builder types: no internal target, no special one
    out.retain(|t| !t.starts_with(['_', '.']));
    out
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
#[test]
fn a_rust_step_that_compiles_nothing_is_no_build() {
    let step = |s: &str| built(&format!("t:\n\tb=\"$$(\"$$g\" rust {s})\"\n")).contains("t");
    for spared in ["base", "comments", "format", "fn-length"] {
        assert!(!step(spared), "{spared}");
    }
    for compiles in ["test", "lint --crate x", "baseline"] {
        assert!(step(compiles), "{compiles}");
    }
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
#[test]
fn the_list_is_the_makefile_s() {
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let listed: BTreeSet<String> = BUILDS.iter().map(|t| (*t).to_owned()).collect();
    let built = built(&karo_text::makefile::text(std::path::Path::new(at)).unwrap());
    assert!(built.is_subset(&listed), "{:?}", &built - &listed);
    let elsewhere = karo_project::testkit::elsewhere("targets");
    let mut gone = &listed - &built;
    gone.retain(|t| !elsewhere.contains(t));
    assert_eq!(gone, BTreeSet::new());
}
