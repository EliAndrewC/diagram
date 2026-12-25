// The decision a conversion replaced in its process-format bundle: a converted ident's bundle, a first run's and a later
// one's, holds `decision.md` as it stood before the conversion, the conversion uncommitted or landed with commits since; the bundle of
// an ident first written in the new layout says it replaced none; and where git cannot tell, no bundle is written. These tests
// catch a conversion judged with no sight of the rules it replaced.

use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use super::super::review::bundle_text;
use super::super::DIR;
use super::layouts::new_ident;
use super::{ident, run, GOOD};
use crate::checks::tests::{commit, held as repo, put};

const HEAD: &str = "## The old decision this directory replaced";
const NONE: &str = "## No old decision: ";
const RULE: &str = "an engine edit or a commit resets it";

// `OLD_RULE` at `root` committed in the old layout, its decision holding [`RULE`], then rewritten in the new one, uncommitted.
fn converted(root: &Path) {
    ident(root, "OLD_RULE", GOOD);
    let old = format!("{DIR}/OLD_RULE/decision.md");
    put(root, &old, &format!("The rule: {RULE}.\n"));
    commit(root);
    std::fs::remove_file(root.join(old)).unwrap();
    new_ident(root, "OLD_RULE");
}

fn bundle(root: &Path, name: &str) -> String {
    bundle_text(root, name, &root.join("bundle.md"))
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.old_rules_kept.
#[test]
fn a_conversion_s_bundle_holds_the_decision_it_replaced() {
    let root = repo("pf-replaced");
    converted(&root);
    let uncommitted = bundle(&root, "OLD_RULE");
    let holds = |md: &str| {
        let part = md.split(HEAD).nth(1).unwrap_or_default();
        assert!(part.contains(RULE), "{md}");
        assert!(part.contains("Rule EVERY old rule in it."), "{md}");
        assert!(part.contains("one line for each old rule ruled"), "{md}");
        assert!(
            part.contains("for EACH broken one, a whole block of its own"),
            "{md}"
        );
    };
    holds(&uncommitted);
    // landed, with a commit after it: the same text, from the conversion's base
    commit(&root);
    put(&root, &format!("{DIR}/OLD_RULE/why.md"), "Why, since.\n");
    commit(&root);
    let landed = bundle(&root, "OLD_RULE");
    holds(&landed);
    let place = |md: &str| {
        md.lines()
            .find(|l| l.starts_with(HEAD))
            .map(str::to_owned)
            .unwrap()
    };
    assert_eq!(place(&uncommitted), place(&landed));
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.old_rules_kept.
#[test]
fn an_ident_first_written_in_the_new_layout_replaced_no_decision() {
    // no commit yet at all: nothing can have been replaced
    let root = repo("pf-replaced-none");
    new_ident(&root, "NEW_RULE");
    assert!(bundle(&root, "NEW_RULE").contains(NONE));
    let root = repo("pf-replaced-none-since");
    put(&root, "other.md", "x\n");
    commit(&root);
    new_ident(&root, "NEW_RULE");
    // the ident uncommitted, then landed: said both times, so a bundle that says neither was written by an older build
    for since in ["y\n", "z\n"] {
        let md = bundle(&root, "NEW_RULE");
        assert!(!md.contains(HEAD), "{md}");
        assert!(md.contains(NONE), "{md}");
        put(&root, "other.md", since);
        commit(&root);
    }
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.old_rules_kept.
#[test]
fn a_bundle_is_refused_where_the_old_decision_cannot_be_read() {
    let ask = ["--format-bundle", "--idents", "OLD_RULE"];
    // from here on git fails each command holding one of `words`, as it does where an object it needs is gone from the store
    let lose = |words: &'static [&str]| {
        let lost = move |cmd: &Command, input: &str| {
            // a word with a `:` is part of a `<rev>:<path>`, any other a word whole
            let named = |a: &str, w: &str| a == w || (w.contains(':') && a.contains(w));
            let holds = |w: &&str| cmd.get_args().any(|a| named(&a.to_string_lossy(), w));
            if words.iter().any(holds) {
                return Some(Output {
                    status: ExitStatus::from_raw(128 << 8),
                    stdout: Vec::new(),
                    stderr: b"fatal: bad object\n".to_vec(),
                });
            }
            l7r_held_git::output(cmd, input)
        };
        l7r_base::spawn::answering(Some(Rc::new(lost)));
    };
    let refused = |root: &Path, why: &str| {
        let out = run(root, &ask);
        let said = format!("{}{}", out.stdout, out.stderr);
        assert_ne!(out.code, 0, "{said}");
        assert!(
            said.contains("the decision OLD_RULE replaced cannot be read"),
            "{said}"
        );
        assert!(said.contains(why), "{said}");
        assert!(!said.contains("Read the bundle"), "{said}");
    };
    // the history cannot be read: HEAD's own commit is gone, for which the real git fails each of these three
    let root = repo("pf-replaced-no-log");
    new_ident(&root, "OLD_RULE");
    commit(&root);
    lose(&["HEAD:", "log", "rev-list"]);
    refused(&root, "git log failed");
    // the commit that took it out is known, the one before it is gone from the store
    let root = repo("pf-replaced-lost");
    converted(&root);
    commit(&root);
    lose(&["^:"]);
    refused(&root, "took it out, and git has no text before it");
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.old_rules_kept.
#[test]
fn a_later_run_carries_it_for_the_changed_and_the_broken_rules() {
    let root = repo("pf-replaced-later");
    converted(&root);
    let first = root.join(".git/first.md");
    std::fs::write(&first, bundle_text(&root, "OLD_RULE", &first)).unwrap();
    let verdict = root.join(".git/verdict.md");
    std::fs::write(&verdict, format!("BUNDLE: {}\n", first.display())).unwrap();
    let out = run(
        &root,
        &[
            "--format-bundle",
            "--idents",
            "OLD_RULE",
            "--previous",
            &verdict.display().to_string(),
        ],
    );
    let path = out
        .stdout
        .split("Read the bundle ")
        .nth(1)
        .and_then(|l| l.split(" and rule").next())
        .unwrap();
    let md = std::fs::read_to_string(path).unwrap();
    let part = md.split(HEAD).nth(1).unwrap();
    assert!(part.contains(RULE), "{md}");
    assert!(part.contains("On this later run"), "{md}");
    assert!(!part.contains("Rule EVERY old rule in it."), "{md}");
}

// The old history.md and its parts stand in the bundle for `reasons_sourced`: a reason carried over from them is not unsourced.
#[test]
fn a_conversion_s_bundle_holds_its_old_history() {
    let root = repo("pf-replaced-history");
    converted(&root);
    // the old layout's history, committed before the conversion
    let section = "### The old history.md of OLD_RULE, at ";
    let said = super::super::replaced::history(&root, "OLD_RULE").unwrap();
    assert!(said.contains(section), "{said}");
    let at = format!("{DIR}/OLD_RULE");
    let old = root.join(&at).join("decision.md");
    std::fs::write(&old, "The rule.\n").unwrap();
    put(
        &root,
        &format!("{at}/history.md"),
        "the tool build keeps none\n",
    );
    put(&root, &format!("{at}/history/01.md"), "an older reason\n");
    commit(&root);
    std::fs::remove_file(old).unwrap();
    std::fs::remove_file(root.join(&at).join("history/01.md")).unwrap();
    new_ident(&root, "OLD_RULE");
    commit(&root);
    let md = bundle(&root, "OLD_RULE");
    let part = md.split(section).nth(1).unwrap();
    assert!(
        part.contains(&format!(
            "- {at}/history.md:\n\n````text\nthe tool build keeps none\n````\n"
        )),
        "{md}"
    );
    assert!(part.contains("an older reason"), "{md}");
    // an ident that replaced none has no such section, and one whose old directory held no history is said so
    let root = repo("pf-replaced-history-none");
    put(&root, &format!("{at}/decision.md"), "The rule.\n");
    commit(&root);
    let said = super::super::replaced::history(&root, "OLD_RULE").unwrap();
    assert!(said.ends_with("- none stood there\n"), "{said}");
    new_ident(&root, "NEW_RULE");
    assert_eq!(
        super::super::replaced::history(&root, "NEW_RULE").unwrap(),
        ""
    );
}
