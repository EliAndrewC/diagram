//! A filing under a `make pool-run` list with `FOLLOW=1` (477 T344): it joins the run's end from a listed task's own builder tree.

use super::*;

/// 477 T344: under a run list with `FOLLOW=1`, a task filed in the pool tree held for a listed task joins the run's end; filed
/// from no held tree it is held as it is filed.
#[test]
fn a_filing_by_a_listed_task_s_builder_joins_a_follow_run() {
    use l7r_shared::{builder_pool, pool_hold};
    let (_dir, root) = quick_repo("task-add-follow");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 listed\n");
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
    // a filing whose caller names a listed task joins, through the whole filing; cli_wrote_by names them so
    let env = crate::tests::env_of(&[(super::super::PARENTS, "9001 T01")]);
    let joined = super::super::cli_with(&words(&["9001"]), &root, "a carried finding", &env);
    let line = "joins the end of the run list, a follow-up of 9001 T01";
    assert!(joined.stdout.contains(line), "{}", joined.stdout);
    let parents = ["9001 T01".to_owned()];
    let (by, _) =
        super::super::cli_wrote_by(&words(&["9001"]), &root, "a second finding", &parents);
    assert!(by.stdout.contains(line), "{}{}", by.stdout, by.stderr);
}

/// 477 T360: a follow-up filed with a kind tag joins a `FOLLOW=1` run with its kind recorded, so its own follow-ups count under it;
/// one with no tag records none.
#[test]
fn a_filing_s_kind_is_recorded_on_the_run() {
    use l7r_shared::pool_hold;
    let (_dir, root) = quick_repo("task-add-follow-kind");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 listed\n");
    landed(&root);
    let common = common_of(&root);
    let names = pool_hold::run::parse("9001 T01").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "t"), (true, 2, 10)).unwrap();
    let env = crate::tests::env_of(&[(super::super::PARENTS, "9001 T01")]);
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
