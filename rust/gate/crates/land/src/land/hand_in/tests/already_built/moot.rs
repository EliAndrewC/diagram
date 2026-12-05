//! RED FIRST (468 T169), the 2026-12-05 case: repairs r224 (463 T151) and r228 (463 T149,T153,T155) were answered moot through
//! `make builder-done ALREADY_BUILT=` at ~05:08Z, their changes on origin/main, and their boxes stayed open until the session
//! ticked all four by hand. A moot repair whose changes are all on origin/main has its open tasks ticked onto `staging`.

use std::path::Path;

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_core::Reply;

use super::{built, has, held, repair_ran, repair_world, reported, tip, Close, SPEC};

const CHANGE: &str = "562ef8922f209e81cad0218252944feb4391d3f1";

/// A moot as the lane writes it: a `done` line handing in `tasks` as `CHANGE`, then the `moot` line answering r9, its change found
/// `on` that base; its reply.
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

/// RED FIRST: the moot's change on origin/main - its task 9001 T01, still open, is ticked on staging's tip, staging moved, the tree
/// freed, one line. Old code: staging unmoved, T01 open.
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
    let ticked = git(
        &root,
        &["grep", "-h", "T01 one", &now, "--", "specs/9001-x"],
    );
    has(&ticked, "- [x] T01 one");
    let text = git(&root, &["show", &format!("{now}:{SPEC}")]);
    has(&text, "- [ ] T02 two");
    assert!(!held(&root));
}

/// Found on staging alone, nothing is ticked: its tasks are owed their landing, which the queue reads.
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

/// Every task already ticked (the session ticked them by hand first): nothing written, nothing owed.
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

/// A tick refused (here the feature's last boxes, whose report cannot be written): the moot stands, the tree is put back (nothing left in it) and freed,
/// the line ends with the tick owed and the refusal is said on stderr.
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
        "fixed by 9b15",
        &Ok(l7r_shared::builder_pool::Base::Staged),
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

/// A hand-in base off staging ticks nothing and says the tick owed.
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
        "fixed by 9b15",
        &Ok(l7r_shared::builder_pool::Base::Origin),
        &close,
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        "make tick owes 9001 T01: hand-in-base is origin",
    );
    assert_eq!(tip(&root), was);
}
