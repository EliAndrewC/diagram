// Filings under a `make pool-run` list: which of them join the run, and which are held.

use super::*;
use karo_gate_core::ci::fixtures::task_files;

// Under a run list with `FOLLOW=1`, a task filed in the pool tree held for a listed task joins the run's end; filed from no held
// tree it is held as it is filed.
#[test]
fn a_filing_by_a_listed_task_s_builder_joins_a_follow_run() {
    use karo_lane::pool_hold;
    use karo_text::builder_pool;
    let (_dir, root) = quick_repo("task-add-follow");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 listed\n",
    );
    landed(&root);
    let common = common_of(&root);
    let names = pool_hold::run::parse("9001 T01").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "t"), (true, 2, 10)).unwrap();
    let held = cli(&words(&["9001"]), &root, "a filing from no held tree");
    assert!(
        held.stdout
            .contains(" held as it is filed - make pool-run's list stands"),
        "{}",
        held.stdout
    );
    // the coordinator's tree is no builder's: no parents; a builder's tree held for 9001 T01 names it, by its path as given or
    // another spelling of it
    assert!(super::super::parents(&common, &root, &|_| None).is_empty());
    let b7 = root.join("b7");
    std::fs::create_dir_all(&b7).unwrap();
    let mut trees = builder_pool::read_all(&common);
    trees.push(builder_pool::Tree {
        tree: b7.clone(),
        feature: "9001-x".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    });
    builder_pool::write(&common, &trees).unwrap();
    assert_eq!(super::super::parents(&common, &b7, &|_| None), ["9001 T01"]);
    assert_eq!(
        super::super::parents(&common, &b7.join("."), &|_| None),
        ["9001 T01"]
    );
    let line = pool_hold::hold_filed_by(
        &common,
        "9001 T60",
        "t",
        (&super::super::parents(&common, &b7, &|_| None), None),
    )
    .unwrap()
    .unwrap();
    let joins =
        line.contains("joins the end of the run list, a follow-up of 9001 T01 (depth left 1)");
    assert!(joins, "{line}");
    // a caller names parents beside the tree's (the tier review's carry: the tasks of the commit a finding is on)
    let given = |k: &str| (k == super::super::PARENTS).then(|| " 9001 T02 , ,9001 T03".to_owned());
    assert_eq!(
        super::super::parents(&common, &root, &given),
        ["9001 T02", "9001 T03"]
    );
    // a filing whose caller names a listed task joins, through the whole filing; cli_wrote_by names them so,
    // its environment given here, so what this run's own caller holds changes nothing
    let env = super::env_of(&[(super::super::PARENTS, "9001 T01")]);
    let joined = super::super::cli_with(&words(&["9001"]), &root, "a carried finding", &env);
    let line = "joins the end of the run list, a follow-up of 9001 T01";
    assert!(joined.stdout.contains(line), "{}", joined.stdout);
    let parents = ["9001 T01".to_owned()];
    let (by, _) = super::super::parents::cli_wrote_by_with(
        &words(&["9001"]),
        &root,
        "a second finding",
        &parents,
        &super::env_of(&[]),
    );
    assert!(by.stdout.contains(line), "{}{}", by.stdout, by.stderr);
}

// A follow-up filed with a kind tag joins a `FOLLOW=1` run with its kind recorded, so that its own follow-ups count under it; one
// with no tag records none.
#[test]
fn a_filing_s_kind_is_recorded_on_the_run() {
    use karo_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-follow-kind");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 listed\n",
    );
    landed(&root);
    let common = common_of(&root);
    let names = pool_hold::run::parse("9001 T01").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "t"), (true, 2, 10)).unwrap();
    let env = super::env_of(&[(super::super::PARENTS, "9001 T01")]);
    let title = "[kind: local/tooling] a carried finding";
    let tagged = super::super::cli_with(&words(&["9001"]), &root, title, &env);
    assert!(tagged.stdout.contains("joins the end"), "{}", tagged.stdout);
    let plain = super::super::cli_with(&words(&["9001"]), &root, "another finding", &env);
    assert!(plain.stdout.contains("joins the end"), "{}", plain.stdout);
    let r = pool_hold::run::read(&common).unwrap();
    assert_eq!(r.joined.len(), 2);
    let kinds: Vec<(&str, &str)> = r
        .kind
        .iter()
        .map(|(n, k)| (n.as_str(), k.as_str()))
        .collect();
    assert_eq!(kinds, [(r.joined[0].as_str(), "local")]);
}

// Under a run list, a tooling or bug filing by the session (from no held pool tree, no parents named) joins the run's end and does
// not wait for the GM's go, FOLLOW on or off. A map filing that is no bug, or a filing with no kind, is held, its own output saying
// why and how it joins. Under the pause every filing stays held.
#[test]
fn a_session_s_tooling_or_bug_filing_joins_a_run() {
    use karo_lane::pool_hold;
    let (_dir, root) = quick_repo("task-add-session-run");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 listed\n",
    );
    landed(&root);
    let common = common_of(&root);
    let names = pool_hold::run::parse("9001 T01").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let file = |title: &str| cli(&words(&["9001"]), &root, title);
    for title in [
        "[kind: local/tooling] a session's bug",
        "[kind: mechanism/tooling] a session's tool",
        "[kind: local/map] a map bug",
    ] {
        let said = file(title);
        let joins = said
            .stdout
            .contains("joins the end of the run list, the session's own");
        assert!(joins, "{title}: {}{}", said.stdout, said.stderr);
    }
    let r = pool_hold::run::read(&common).unwrap();
    assert_eq!((r.tasks.len(), r.tasks[0].as_str()), (4, "9001 T01"));
    assert!(r.joined.is_empty());
    assert_eq!(
        r.kind.get(&r.tasks[2]).map(String::as_str),
        Some("mechanism")
    );
    assert_eq!(r.depth.get(&r.tasks[2]), Some(&2));
    assert!(pool_hold::read(&common).is_empty());
    for title in ["[kind: mechanism/map] a map tool", "a filing with no kind"] {
        let said = file(title);
        let held = said
            .stdout
            .contains(" held as it is filed - make pool-run's list stands")
            && said
                .stdout
                .contains("no tooling or bug filing of the session")
            && said.stdout.contains("make prioritize");
        assert!(held, "{title}: {}", said.stdout);
    }
    assert_eq!(pool_hold::read(&common).len(), 2);
    pool_hold::pause(&common, "a pause", "t").unwrap();
    let said = file("[kind: local/tooling] a bug under the pause");
    assert!(
        said.stdout.contains("the pool is paused"),
        "{}",
        said.stdout
    );
    assert_eq!(pool_hold::run::read(&common).unwrap().tasks.len(), 4);
}
