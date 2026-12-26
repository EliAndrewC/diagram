// A repair answered moot whose changes are all on origin/main has its open tasks ticked onto `staging`. Their work is done, and
// nothing else would tick them.

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_core::Reply;

use super::{
    built, commit, has, held, of, repair_ran, repair_world, reported, tip, Close, BETWEEN, HOME,
    STAGING,
};

const CHANGE: &str = "562ef8922f209e81cad0218252944feb4391d3f1";

// A moot as the lane writes it: a `done` line handing in `tasks` as `CHANGE`, then the `moot` line answering r9, its change found
// `on` that base; its reply.
fn moot_on(root: &Path, tasks: &str, on: &str) -> Reply {
    let log = root.join(".git/builder-pool.log");
    let done = serde_json::json!({"utc": "2026-12-05T02:21:27Z", "event": "done", "tree": "/t", "detail": tasks, "commit": CHANGE, "handed_in": true, "base": "staged"});
    let moot = serde_json::json!({"utc": "2026-12-05T05:15:58Z", "event": "moot", "repair_of": "r9", "moot": "already built", "detail": tasks, "changes": [CHANGE], "on_main": [{"change": CHANGE, "copy": CHANGE, "on": on}], "handed": [tasks]});
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, format!("{text}{done}\n{moot}\n")).unwrap();
    Reply {
        stdout: format!("repair-moot: r9 answered moot (1 on {on}), a moot line of x\n"),
        stderr: String::new(),
        code: 0,
    }
}

// The moot's change is on origin/main: its task 9001 T01, still open, is ticked on staging's tip, staging moved, the tree freed,
// one line said.
#[test]
fn the_2026_12_05_case_a_moot_repair_s_tasks_on_origin_main_are_ticked_onto_staging() {
    let (_dir, root, tree) = repair_world("moot-ticks");
    let was = tip(&root);
    let said = repair_ran(&tree, &|_, _| moot_on(&root, "9001 T01", "origin/main"));
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    has(&said.stdout, "; 9001 T01 ticked, committed as ");
    has(&said.stdout, "freed - nothing owed");
    let now = tip(&root);
    assert_eq!(git(&root, &["rev-parse", &format!("{now}^")]), was);
    let subject = git(&root, &["log", "-1", "--format=%s", &now]);
    has(
        &subject,
        "ticked as already built: 9001 T01 (repair r9 answered moot",
    );
    has(&of(&root, &now, "T01"), "- [x] T01 ");
    has(&of(&root, &now, "T02"), "- [ ] T02 ");
    assert!(!held(&root));
}

// The ticks of a moot are a feature's last, and it owes a measurement another feature carried to it: the ticks stand, and the feature left
// open with no task is said on a line of its own and on the lane's owed line.
// Asserts FEATURE_CLOSES_WITH_REPORT.unclosed_said.
#[test]
fn a_moot_that_leaves_its_feature_unclosed_says_so() {
    let (_dir, root, tree) = repair_world("moot-unclosed");
    std::fs::remove_file(root.join(HOME).join("tasks/F9001.T02.md")).unwrap();
    let tasks = "# Tasks\n\n- [ ] GM review (make gm-reviewed F=9001)\n";
    let carries = "# Y\n\n`Carried: SC-001 -> 9001 speed`\n";
    let files = [
        ("specs/open/features/9001-x/tasks.md", tasks),
        ("specs/open/features/9002-y/spec.md", carries),
    ];
    commit(&root, "a key carried", &files);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let said = repair_ran(&tree, &|_, _| moot_on(&root, "9001 T01", "origin/main"));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(&said.stdout, "; 9001 T01 ticked, committed as ");
    has(
        &said.stdout,
        "9001-x has no open task left and is not closed: 9002-y's SC-001 is carried here",
    );
    let log = std::fs::read_to_string(
        l7r_text::names::lane_dir(&root.join(".git")).join(l7r_text::names::LANE_LOG),
    );
    has(&log.unwrap(), "\"unclosed\":\"9001-x\"");
}

// Found on staging alone, nothing is ticked: its tasks are owed their landing, which the queue reads.
#[test]
fn a_moot_found_on_staging_alone_ticks_nothing() {
    let (_dir, root, tree) = repair_world("moot-staging");
    let was = tip(&root);
    let said = repair_ran(&tree, &|_, _| moot_on(&root, "9001 T01", "staging"));
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(&said.stdout, "freed - nothing owed");
    assert_eq!(tip(&root), was);
    assert!(!held(&root));
}

// A moot answered by a commit that cites a ruling, or by a ruling alone, holds no change's evidence: `on_main` is empty, and the
// branch that commit stands on is the line's own `on`. Its tasks are ticked where that branch is origin/main alone.
// Catches a task ticked as standing on origin/main where the commit stands on staging, or where nothing says where it stands.
#[test]
fn a_moot_by_a_cited_ruling_ticks_only_where_its_commit_is_on_origin_main() {
    for (tag, on, ticks) in [
        ("moot-cited-staging", Some("staging"), false),
        ("moot-cited-main", Some("origin/main"), true),
        ("moot-ruled", None, false),
    ] {
        let (_dir, root, tree) = repair_world(tag);
        let was = tip(&root);
        let said = repair_ran(&tree, &|_, _| {
            let done = moot_on(&root, "9001 T01", "origin/main");
            let log = root.join(".git/builder-pool.log");
            let text = std::fs::read_to_string(&log).unwrap();
            let (before, last) = text.trim_end().rsplit_once('\n').unwrap();
            let mut line: serde_json::Value = serde_json::from_str(last).unwrap();
            line["on_main"] = serde_json::json!([]);
            line["ruling"] = "ask:r9-land".into();
            if let Some(on) = on {
                line["cited_by"] = CHANGE.into();
                line["on"] = on.into();
            }
            std::fs::write(&log, format!("{before}\n{line}\n")).unwrap();
            done
        });
        assert_eq!((said.code, said.stderr.as_str()), (0, ""), "{tag}");
        has(&said.stdout, "freed - nothing owed");
        assert_eq!(tip(&root) != was, ticks, "{tag}: {}", said.stdout);
        assert!(!held(&root));
    }
}

// A moot whose task has no open box, here one tasks.md does not hold: nothing written, nothing owed.
#[test]
fn a_moot_whose_tasks_are_already_ticked_writes_nothing() {
    let (_dir, root, tree) = repair_world("moot-ticked");
    let was = tip(&root);
    let said = repair_ran(&tree, &|_, _| moot_on(&root, "9001 T07", "origin/main"));
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    has(&said.stdout, "freed - nothing owed");
    assert_eq!(tip(&root), was);
    assert!(!held(&root));
}

// A tick refused (here the feature's last boxes, whose report cannot be written): the moot stands, the tree is put back (nothing left in it) and freed,
// the line ends with the tick owed and the refusal is said on stderr.
#[test]
fn a_refused_tick_leaves_the_moot_and_says_the_tick_owed() {
    let (_dir, root, tree) = repair_world("moot-refused");
    let was = tip(&root);
    let moot = |_: &str, _: &str| moot_on(&root, "9001 T01,T02", "origin/main");
    let close = Close {
        moot: &moot,
        report: &|_: &Path, _: &str| Err("no event log\n".to_owned()),
    };
    let args = ["r9".to_owned(), "main".to_owned()];
    let said = built(
        &args,
        &tree,
        ("fixed by 9b15", ""),
        &Ok(l7r_text::builder_pool::Base::Staged),
        &close,
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        "its tasks' tick refused (below), make tick owes 9001 T01,T02",
    );
    has(
        &said.stderr,
        "the feature report could not be written: no event log",
    );
    assert_eq!(tip(&root), was);
    assert_eq!(git(&tree, &["status", "--porcelain", "-uall"]), "");
    assert!(!held(&root));
}

// A hand-in base off staging ticks nothing and says the tick owed.
#[test]
fn a_base_off_staging_says_the_tick_owed() {
    let (_dir, root, tree) = repair_world("moot-origin");
    let was = tip(&root);
    let moot = |_: &str, _: &str| moot_on(&root, "9001 T01", "origin/main");
    let close = Close {
        moot: &moot,
        report: &reported,
    };
    let args = ["r9".to_owned(), "main".to_owned()];
    let said = built(
        &args,
        &tree,
        ("fixed by 9b15", ""),
        &Ok(l7r_text::builder_pool::Base::Origin),
        &close,
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        "make tick owes 9001 T01: hand-in-base is origin",
    );
    assert_eq!(tip(&root), was);
}

// A tick refused on a task that is not the feature's last box (here a `research: physical` task with a research box open): the
// moot stands, the refusal names it a moot repair's task, and the tick is owed.
#[test]
fn a_refused_tick_of_a_box_not_the_last_names_it_a_moot_repair_s_task() {
    let (_dir, root, tree) = repair_world("moot-boxes");
    let own = root.join(HOME).join("tasks/F9001.T01.md");
    l7r_records::features::task_view::set_field(&own, "research", "physical").unwrap();
    l7r_gate_core::ci::fixtures::task_text(&root, HOME, "T01", "      - [ ] a source read\n");
    commit(&root, "T01 a physical task", &[]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let was = tip(&root);
    let said = repair_ran(&tree, &|_, _| moot_on(&root, "9001 T01", "origin/main"));
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        "its tasks' tick refused (below), make tick owes 9001 T01",
    );
    has(
        &said.stderr,
        "T01 is a moot repair's task, and its tick refused",
    );
    assert_eq!(tip(&root), was);
    assert!(!held(&root));
}

// Every swap of staging lost while the moot's tasks are ticked: the moot stands, the tick owed.
#[test]
fn a_moot_whose_swap_is_lost_every_time_says_the_tick_owed() {
    let (_dir, root, tree) = repair_world("moot-lost");
    let other = root.clone();
    let n = Rc::new(Cell::new(0));
    let n_ = Rc::clone(&n);
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            n_.set(n_.get() + 1);
            commit(
                &other,
                "another",
                &[(
                    "specs/open/features/9001-x/notes.md",
                    &format!("{}\n", n_.get()),
                )],
            );
            git(&other, &["update-ref", STAGING, "HEAD"]);
        }));
    });
    let said = repair_ran(&tree, &|_, _| moot_on(&root, "9001 T01", "origin/main"));
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(&said.stdout, "times running, make tick owes 9001 T01");
    assert!(n.get() > 1);
    assert!(!held(&root));
}

// Staging gone by the time the moot's tasks are ticked: the moot stands, staging's refusal said on stderr, the tick owed.
#[test]
fn a_moot_whose_staging_cannot_be_read_says_the_tick_owed() {
    let (_dir, root, tree) = repair_world("moot-base");
    let said = repair_ran(&tree, &|_, _| {
        let r = moot_on(&root, "9001 T01", "origin/main");
        git(&root, &["update-ref", "-d", STAGING]);
        r
    });
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        "refs/heads/staging could not be read (below), make tick owes 9001 T01",
    );
    has(&said.stderr, "refs/heads/staging does not exist");
    assert!(!held(&root));
}
