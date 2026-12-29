// The kind tag's readers of the tasks files; the tag's forms and each kind's follow limits are tested where they live,
// `karo_os::change_kind`.

// Every part of a feature's tasks files read by its id's key, a task on two lines read by the tagged one.
#[test]
fn a_feature_s_lines_are_read_from_every_tasks_file_the_tagged_one_kept() {
    use crate::ci::fixtures::{put, scratch};
    let dir = scratch("change-kind-lines");
    let root = dir.path();
    crate::ci::fixtures::task_files(
        &root.join("specs/open/features/477-x"),
        "# x\n- [ ] T05 [kind: speed/map] open\n  - [ ] T9 nested\n",
    );
    put(
        root,
        "specs/open/features/477-x/tasks-done.md",
        "- [x] T6 done\n",
    );
    put(
        root,
        "specs/open/features/477-x/archive/tasks-done/001-T1-T2.md",
        "- [x] T1 untagged\n- [x] T2 [kind: docs/tooling] twice\n- [x] X3 no id\n",
    );
    put(
        root,
        "specs/open/features/477-x/archive/tasks-done/002-T1-T2.md",
        "- [x] T1 [kind: local/map] again\n- [x] T2 untagged\n",
    );
    crate::ci::fixtures::task_files(
        &root.join("specs/open/features/4770-y"),
        "- [ ] T8 another feature\n",
    );
    let read = super::lines(root, "477");
    let keys: Vec<&str> = read.keys().map(String::as_str).collect();
    assert_eq!(keys, ["T1", "T2", "T5", "T6"]);
    assert_eq!(read["T1"], "- [x] T1 [kind: local/map] again");
    assert_eq!(read["T2"], "- [x] T2 [kind: docs/tooling] twice");
    assert_eq!(
        read["T5"],
        "- [ ] T05 [kind: speed/map] [touches: none] open"
    );
    assert!(super::lines(root, "999").is_empty());
}

// A carried finding: a local fix in the domain of the first task it names whose line is tagged, then of its change's tasks, its files and
// its reviewer's word; none where nothing says it. Would catch a default come back.
// Asserts TASK_APPROACH_ANSWERED.finding_takes_domain.
#[test]
fn a_carried_finding_is_a_local_fix_in_the_domain_of_the_change_it_names() {
    use crate::ci::fixtures::{put, scratch};
    let dir = scratch("change-kind-carried");
    let root = dir.path();
    crate::ci::fixtures::task_files(
        &root.join("specs/open/features/477-x"),
        "- [ ] T4 untagged\n- [ ] T5 [kind: speed/map] x\n- [ ] T6 [kind: soon/x] bad\n",
    );
    put(
        root,
        "specs/open/standalone-tasks/S2.md",
        "---\nid: S2\ntitle: alone\ntype: Lane\nkind: speed/map\n---\n",
    );
    let from = |title: &str, parents: &[String]| {
        super::carried(root, title, parents).map_or("none".to_owned(), |t| t.written())
    };
    let carried = |title: &str| from(title, &[]);
    assert_eq!(carried("a slip (edge, on abc, S2; lane-9)"), "local/map");
    assert_eq!(carried("a slip (S3)"), "none");
    assert_eq!(
        carried("a slip (edge, on abc, 477 T5; lane-9)"),
        "local/map"
    );
    assert_eq!(
        carried("a slip (477 T4, 477 T6: then 477 T05)"),
        "local/map"
    );
    assert_eq!(carried("a slip (477 T4)"), "none");
    assert_eq!(carried("a slip (477 T99, 4770 T5, 477 Tx, 477 T)"), "none");
    assert_eq!(carried("a slip"), "none");
    // the change's own tasks, then the files, then the reviewer's word; files of both domains settle nothing
    let parents = ["477 T4".to_owned(), "477 T5".to_owned()];
    assert_eq!(from("a slip in rust/gate/src/a.rs", &parents), "local/map");
    assert_eq!(
        carried("a slip in `./rust/gate/src/a.rs`:4"),
        "local/tooling"
    );
    let own = "a slip in rust/shop/stock/src/b.rs";
    assert_eq!(carried(own), "none");
    // a tree's names are read at its top, where its git directory stands
    put(root, ".git/HEAD", "");
    put(
        root,
        ".settings/project/names.toml",
        "[lists]\ntools = [\"rust/shop\"]\n",
    );
    assert_eq!(carried(own), "local/tooling");
    assert_eq!(
        carried("(rust/phases/src/a.rs) [domain: tooling]"),
        "local/map"
    );
    let both = "rust/phases/src/a.rs beside docs/process/x.md";
    assert_eq!(carried(both), "none");
    assert_eq!(
        carried(&format!("{both} [domain: Tooling]")),
        "local/tooling"
    );
    assert_eq!(carried("a slip [domain: map]"), "local/map");
    for odd in ["a slip [domain: engine]", "a slip [domain: map"] {
        assert_eq!(carried(odd), "none");
    }
}
