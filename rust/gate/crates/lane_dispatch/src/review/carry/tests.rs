// The carry's own pieces, tested beside it.

// A carried finding is filed with a kind tag, a local fix in the domain of the change it names or was found on, so it counts under
// a kind once it lands; a title already tagged is kept as it is, and one whose domain nothing settles is refused with the tags to give.
// Asserts TASK_APPROACH_ANSWERED.finding_takes_domain.
// Asserts TASK_IS_ITS_OWN_FILE.compiler_asked.
#[test]
fn a_carried_finding_is_filed_tagged_a_local_fix_in_the_domain_of_its_change() {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-kinded");
    let tree = dir.path();
    l7r_gate_core::ci::fixtures::put(
        tree,
        "specs/open/features/477-x/tasks.md",
        "- [ ] T5 [kind: speed/map] x\n",
    );
    let kinded = |title: &str, parents: &[String]| {
        super::kinded(tree, title, parents).unwrap_or_else(|no| no.why)
    };
    assert_eq!(
        kinded("[bugfix] a slip (edge, on abc, 477 T5)", &[]),
        "[bugfix] [kind: local/map] a slip (edge, on abc, 477 T5)"
    );
    assert_eq!(
        kinded("a slip (edge, on abc)", &["477 T5".to_owned()]),
        "[kind: local/map] a slip (edge, on abc)"
    );
    let no = kinded("a slip (edge, on abc, 477 T6)", &[]);
    assert!(no.contains("KIND=local/map or KIND=local/tooling"), "{no}");
    let file = super::file_task(tree, "477", "a slip that names no file", &[]);
    assert!(file.unwrap_err().why.starts_with("no task, file or"));
    assert_eq!(
        kinded("a slip [domain: tooling]", &[]),
        "[kind: local/tooling] a slip [domain: tooling]"
    );
    assert_eq!(
        kinded("[kind: docs/map] a slip (477 T5)", &[]),
        "[kind: docs/map] a slip (477 T5)"
    );
}

// Would catch a finding about documents alone filed for a builder that compiles, or one that also names code filed for one that does not.
// Asserts TASK_IS_ITS_OWN_FILE.compiler_asked.
// Asserts EDGE_FINDING_CARRIED_AS_TASK.edge_carried.
// Asserts TASK_APPROACH_ANSWERED.finding_takes_domain.
#[test]
fn a_carried_finding_that_names_documents_alone_is_filed_as_docs() {
    let dir = l7r_gate_core::ci::fixtures::scratch("tier-review-kinded-docs");
    let kinded = |title: &str| super::kinded(dir.path(), title, &[]).unwrap();
    let docs = "`docs/process/X/why.md:12` still says ten (edge, 477 T6), as docs/process/a.md.";
    assert_eq!(kinded(docs), format!("[kind: docs/tooling] {docs}"));
    for code in [
        "docs/process/X/why.md:12 disagrees with rust/gate/a.rs:9",
        "docs/settings/knobs.json lacks a row",
        "a slip that names no file [domain: tooling]",
    ] {
        assert_eq!(kinded(code), format!("[kind: local/tooling] {code}"));
    }
}
