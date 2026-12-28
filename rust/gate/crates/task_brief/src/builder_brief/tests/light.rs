// A light tree's block says what the tree cannot do, and stays under the block's cap; a Rust tree's says nothing of it.

use super::{checked, common_of, env, put, real_length, words, world, HINT};
use l7r_gate_core::ci::fixtures::task_files;

#[test]
fn a_light_tree_s_block_says_that_nothing_compiles_there() {
    let (dir, root) = world("brief-light");
    let mut e = env(&dir);
    let clone = crate::builder_tree::pool(&root).unwrap().clone;
    task_files(&clone.join("specs/open/features/9001-x"), "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T02 [kind: docs/tooling] a rename\n");
    e.lights = 2;
    let light = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(light.stderr.contains("a LIGHT tree"), "{}", light.stderr);
    assert!(light.stdout.contains(super::super::LIGHT_LINE));
    assert!(light
        .stdout
        .contains("common-end.md, fix.md, light.md. Scratch:"));
    // would catch the line sending a tree of documents alone to the hand-in, which takes them for the finished task (S1572): the two
    // ends are light.md's to tell, and it tells both
    assert!(super::super::LIGHT_LINE.ends_with("where code is needed: light.md.\n"));
    // a light tree runs its guard's suite on develop's kept guard, so its CHECKS line names guard-messages as a Rust tree's does
    assert!(light.stdout.contains("CHECKS, first tier only: `make builder-checks CRATE=\"<the crates you changed>\"` and `make guard-messages SUITE=<guard changed>`; closing-checks, static, hooks-test, coverage: the landing tier's"), "{}", light.stdout);
    // its SHAPE line leaves out the code half, so the longest light block, the sweep hint's, is under the cap too
    let shape = "\nSHAPE: one edit in many places (a rename, a moved path): one search for every site, every edit, one check run.\n";
    let swept = super::super::hinted(&words(&["T02", "9001", "fix"]), &root, &e, "", true);
    assert_eq!(swept.code, 0, "{}", swept.stderr);
    assert!(swept.stdout.contains(super::super::LIGHT_LINE));
    assert!(swept.stdout.contains(&format!("{shape}{HINT}")));
    let n = real_length(&swept.stdout, &dir);
    assert!(n < 2000, "{n}");
}

// Catches the switch read and left out of the block, or a block taken past its cap by it.
#[test]
fn a_drawing_task_s_brief_says_that_research_is_deferred() {
    let (dir, root) = world("brief-deferred");
    let list = "# Tasks\n\n- [ ] T01 [kind: docs/map] a guide\n";
    task_files(&root.join("specs/open/features/9001-x"), list);
    let set = serde_json::json!({"review-tier": {"state": "builder"}, "research": {"state": "deferred", "why": "w", "who": "x", "utc": "t"}});
    l7r_os::testkit::knobs::write(&root, &set.to_string());
    l7r_gate_task_tree::world::filed_on_develop(&root);
    let said = checked(&dir, &root, &env(&dir), &["T01", "9001", "fix"]).stdout;
    assert!(said.contains("\nResearch switch: deferred.\n"), "{said}");
}

// The make targets `text` names as commands, in backticks.
fn named(text: &str) -> Vec<String> {
    let target = l7r_text::regex::build(r"`(?:[^`]* )?make ([a-z][\w-]*)").unwrap();
    let all = target.captures_iter(text).map_while(Result::ok);
    all.map(|c| c[1].to_owned()).collect()
}

// Would catch a brief, the builder's rules for a light tree or a procedure's checklist naming a target the guard refuses there: the
// check it names then runs on no light hand-in, though the builder was told to run it.
#[test]
fn what_a_light_tree_is_sent_to_run_is_never_refused_there() {
    let (dir, root) = world("brief-light-commands");
    let mut e = env(&dir);
    let line = "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n";
    task_files(&root.join("specs/open/features/9001-x"), line);
    e.lights = 1;
    let brief = checked(&dir, &root, &e, &["T01", "9001", "fix"]).stdout;
    assert!(brief.contains(super::super::LIGHT_LINE), "{brief}");
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let page = std::fs::read_to_string(top.join("docs/instructions/builder/light.md")).unwrap();
    // the citations of process decisions stand above the paragraph they are of
    let cites = |l: &&str| !l.starts_with("<!-- PROCESS: ");
    let page: Vec<&str> = page.lines().filter(cites).collect();
    let page = page.join("\n");
    let rules = page
        .split("\n\n")
        .find(|p| p.starts_with("A LIGHT TREE ("))
        .unwrap();
    for end in [
        "run `make builder-done` as it stands",
        "documents alone",
        "`RUNNER: a Rust builder takes it`",
    ] {
        assert!(rules.contains(end), "{end}: {rules}");
    }
    let mut sent = vec![
        ("the brief".to_owned(), brief),
        ("light.md".to_owned(), rules.to_owned()),
    ];
    for name in l7r_records::procedure::check(&top).unwrap() {
        let read = l7r_records::procedure::find(&top, &name).unwrap().unwrap();
        let [_, checklist, _] = read.parts;
        sent.push((name, checklist));
    }
    for (by, text) in &sent {
        for target in named(text) {
            let refused = l7r_base::light_builds::BUILDS.contains(&target.as_str());
            assert!(
                !refused,
                "{by} sends a light tree to `make {target}`, which it refuses"
            );
        }
    }
    let all: Vec<String> = sent.iter().flat_map(|(_, text)| named(text)).collect();
    for target in [
        "builder-checks",
        "guard-messages",
        "builder-done",
        "doc-checks",
    ] {
        assert!(all.iter().any(|t| t == target), "{target}: {all:?}");
    }
}

// Catches a documents task refused for a Rust task above it that the free light tree cannot take. Each set of builders ranks its
// own work, so a light task departs from no Rust pick, nor a Rust one from a light pick; within a set the first still stands, and
// at a light count of 0 the two are one ranking.
#[test]
fn a_brief_departs_only_from_a_pick_its_own_builders_could_take() {
    let (dir, root) = world("brief-light-sets");
    let mut e = env(&dir);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T03 [kind: local/tooling] code\n",
    );
    put(
        &common_of(&root),
        "pool-features.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let first = |line: &str| {
        task_files(&root.join("specs/open/features/9002-y"), line);
        l7r_gate_task_tree::world::filed_on_develop(&root);
    };
    let refused = |e: &crate::builder_tree::Env, t: &str| {
        let r = super::run(&words(&[t, "9001", "fix"]), &root, e, "");
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert!(
            r.stderr.contains("its pick is 9002 T05"),
            "{t}: {}",
            r.stderr
        );
    };
    first("- [ ] T05 [kind: local/tooling] code first\n");
    refused(&e, "T01");
    e.lights = 1;
    refused(&e, "T03");
    let light = super::run(&words(&["T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(light.code, 0, "{}", light.stderr);
    assert!(!light.stderr.contains("departs"), "{}", light.stderr);
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    // a light pick first: the light task is held to it, the Rust one is not
    first("- [ ] T05 [kind: docs/tooling] a guide first\n");
    refused(&e, "T01");
    let rust = super::run(&words(&["T03", "9001", "fix"]), &root, &e, "");
    assert_eq!(rust.code, 0, "{}", rust.stderr);
}
