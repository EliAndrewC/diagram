// Tests of `karo-gate task-withdraw`: a filed task ticked `Withdrawn`, its unfilled plan stub removed, who and why in the event log;
// every refusal together and nothing written while one stands.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::ci::fixtures::{plan_files, task_files};
use karo_gate_plan::plan::template::stubs;

use super::{cli, cli_with, code_commits, names, naming, without_stub};
use crate::held::{published, repo};
use crate::tests::{env_of, root_of};
use crate::{now_secs, utc_text};

mod e2e;

// T02's file once it is withdrawn.
const T02_CLOSED: &str = "specs/open/features/9001-x/tasks/closed/F9001.T02.md";

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn stub(task: &str, perf: bool) -> String {
    let [_, plain, with_perf, ..] = stubs(task);
    let text = if perf { with_perf } else { plain };
    format!("{}\n\n", text.trim_end_matches('\n'))
}

const WHY: &str = "a duplicate of T01";

// Two filed tasks and one with no section withdrawn at once: each file closed with its text kept and the withdrawal in its header, each
// unfilled stub (one with the performance checklist) out of plan.md, the rest of both files as they were, and a line a task in the
// event log.
#[test]
fn a_filed_task_is_ticked_withdrawn_and_its_stub_removed() {
    let dir = repo("withdraw");
    let root = root_of(&dir);
    let events = dir.join("events");
    let env = env_of(&[("KARO_EVENTS_DIR", &events.to_string_lossy())]);
    let d = root.join("specs/open/features/9001-x");
    let plan = std::fs::read_to_string(root.join("specs/open/features/9001-x/plan.md")).unwrap();
    karo_os::testkit::tasks::add(&d, "- [ ] T10 a duplicate\n      research: rendering\n- [ ] T11 no defect\n- [ ] T12 no section\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the tasks filed"]);
    let with = format!(
        "{plan}{}{}## T99 - the close\n",
        stub("T10", false),
        stub("T11", true)
    );
    put(&root, "specs/open/features/9001-x/plan.md", &with);
    let said = cli_with(&words(&["9001", "T10,T11 T12"]), &root, WHY, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let date = utc_text(now_secs())[..10].to_owned();
    let ended = format!("withdrawn: {date}: {WHY}\n");
    for (id, title) in [
        ("T10", "a duplicate"),
        ("T11", "no defect"),
        ("T12", "no section"),
    ] {
        assert!(!d.join(format!("tasks/F9001.{id}.md")).exists());
        let closed = format!("tasks/closed/F9001.{id}.md");
        let closed = std::fs::read_to_string(d.join(closed)).unwrap();
        let kept = closed.contains(&format!("title: {title}\n"));
        assert!(kept && closed.contains(&ended), "{closed}");
    }
    // its line is the form its readers know (the plan gate's scope asks it)
    let now = karo_records::features::tasks::done_text(&d).unwrap();
    let withdrawn = now
        .lines()
        .filter(|l| karo_records::features::withdrawn_box(l));
    assert_eq!(withdrawn.count(), 3);
    let left = std::fs::read_to_string(root.join("specs/open/features/9001-x/plan.md")).unwrap();
    assert_eq!(left, format!("{plan}## T99 - the close\n"));
    let first = format!("task-withdraw: 9001-x T10 ticked `Withdrawn {date}: {WHY}` in specs/open/features/9001-x/tasks/F9001.T10.md, its unfilled plan stub removed from specs/open/features/9001-x/plan.md\n");
    assert!(said.stdout.starts_with(&first), "{}", said.stdout);
    let third = format!(
        "task-withdraw: 9001-x T12 ticked `Withdrawn {date}: {WHY}` in specs/open/features/9001-x/tasks/F9001.T12.md\n"
    );
    assert!(said.stdout.contains(&third), "{}", said.stdout);
    let last = "task-withdraw: changed specs/open/features/9001-x/tasks/F9001.T10.md specs/open/features/9001-x/tasks/F9001.T11.md specs/open/features/9001-x/tasks/F9001.T12.md specs/open/features/9001-x/plan.md - the closed files staged, nothing committed; recorded in ";
    assert!(said.stdout.contains(last), "{}", said.stdout);
    let log = std::fs::read_to_string(events.join("9001-x.jsonl")).unwrap();
    let rows: Vec<serde_json::Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[1]["ev"], "TaskWithdrawn");
    assert_eq!(rows[1]["task"], "T11");
    assert_eq!(rows[1]["why"], WHY);
    assert_eq!(rows[1]["tree"].as_str(), root.to_str());
    // the closed files' moves staged, nothing committed
    let status = crate::git(&root, &["status", "--porcelain"]).1;
    assert_eq!(
        String::from_utf8_lossy(&status),
        ["T10", "T11", "T12"].iter().fold(
            " M specs/open/features/9001-x/plan.md\n".to_owned(),
            |all, id| format!("{all}R  specs/open/features/9001-x/tasks/F9001.{id}.md -> specs/open/features/9001-x/tasks/closed/F9001.{id}.md\n")
        )
    );
    // withdrawn again: already ticked, as an archived task is
    let again = cli_with(&words(&["9001", "T10"]), &root, WHY, &env);
    assert_eq!(
        again.stderr,
        "task-withdraw: refused, nothing written (451 T359):\n  T10 is already ticked\n"
    );
    put(
        &root,
        "specs/open/features/9001-x/tasks-done.md",
        "- [x] T08 archived\n",
    );
    let archived = cli_with(&words(&["9001", "T08"]), &root, WHY, &env);
    assert!(archived.stderr.contains("  T08 is already ticked\n"));
    // a task with no section, and no plan.md at all: the box alone
    std::fs::remove_file(root.join("specs/open/features/9001-x/plan.md")).unwrap();
    let alone = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    assert_eq!(alone.code, 0, "{}", alone.stderr);
    assert!(alone.stdout.contains(
        "task-withdraw: changed specs/open/features/9001-x/tasks/F9001.T02.md - the closed"
    ));
}

// Each refusal, all of a run's together, and neither file touched.
#[test]
fn a_task_worked_started_or_carried_is_refused_and_nothing_is_written() {
    let dir = repo("withdraw-refused");
    let root = root_of(&dir);
    let env = env_of(&[("KARO_EVENTS_DIR", &dir.join("events").to_string_lossy())]);
    let usage = cli(&words(&["9001"]), &root, WHY);
    assert_eq!(
        (
            usage.code,
            usage.stderr.starts_with("usage: make task-withdraw F=")
        ),
        (2, true)
    );
    assert_eq!(cli_with(&words(&["9001", " , "]), &root, WHY, &env).code, 2);
    let thin = cli_with(&words(&["9001", "T01"]), &root, "dup", &env);
    assert!(thin.stderr.starts_with("task-withdraw: WHY needs a REASON"));
    let none = cli_with(&words(&["99999", "T01"]), &root, WHY, &env);
    assert!(none
        .stderr
        .starts_with("task-withdraw: no single feature 99999 with a task under "));
    // T01's section is filled in since the fixture's commit filed it, T03 holds an open research box, T09 is ticked, T77 was never filed
    let t01 = root.join("specs/open/features/9001-x/tasks/F9001.T01.md");
    let filed = std::fs::read_to_string(&t01).unwrap();
    std::fs::write(&t01, format!("{filed}\nwhat was decided\n")).unwrap();
    let held =
        || karo_records::features::tasks::open_text(&root.join("specs/open/features/9001-x"));
    let before = held().unwrap();
    let said = cli_with(&words(&["9001", "T01 T03 T09 T77"]), &root, WHY, &env);
    assert_eq!(said.code, 2);
    let want = "task-withdraw: refused, nothing written (451 T359):\n  T01's plan section has been filled in (specs/open/features/9001-x/tasks/F9001.T01.md): it is no withdrawal but a landing - make land F=9001 T=T01 - or empty the section back to its template first\n  T03 holds an open box under its line (a `research: physical` task's): a ticked task with one open is never archived - close it by hand\n  T09 is already ticked\n  T77 is no open task of 9001-x\n";
    assert_eq!(said.stderr, want);
    assert_eq!(held().unwrap(), before);
    // an unfilled stub with more under the task's headings is filled in; a stub alone, reviewed, carries a verdict
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &format!("{}### T02 Notes\n\nmore\n", stub("T02", false)),
    );
    let more = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    assert!(more
        .stderr
        .contains("T02's plan section has been filled in"));
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &stub("T02", false),
    );
    karo_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        "{\"tasks\": {\"T02\": {\"reviewed\": \"2026-11-26\"}}}",
    );
    let ruled = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    assert!(ruled.stderr.contains("  T02's plan section carries a review verdict: a reviewed task is no withdrawal but a landing - make land F=9001 T=T02\n"), "{}", ruled.stderr);
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), "not json");
    // started in a tree: a mark naming it, a bundle's member among them
    let start_env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    assert_eq!(
        crate::task_start::cli_with(&words(&["9001", "T01,T02"]), &root, &start_env).code,
        0
    );
    let started = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    let tree = root.to_string_lossy();
    assert_eq!(started.stderr, format!("task-withdraw: refused, nothing written (451 T359):\n  T02 is started in {tree} (make task-start): unstart it there first - make -C {tree} task-unstart F=9001 T=T01\n"));
    std::fs::remove_dir_all(root.join(".git/task-marks")).unwrap();
    // a mark of a tree that no longer exists is no start: the refusal is the one for the carried code, alone
    let gone = dir.join("removed-tree").to_string_lossy().into_owned();
    put(&root, ".git/task-marks/9001-x/T02.json", &format!("{{\"feature\": \"9001-x\", \"task\": \"T02\", \"tree\": \"{gone}\", \"utc\": \"2026-11-26T00:00:00Z\"}}\n"));
    // a commit naming the task that changes only specs/, docs/process/audits/ and the ledger is a filing or a move, never its code;
    // T77, never filed, refuses the whole run, so that nothing is written
    put(&root, "specs/open/features/9001-x/request.md", "moved\n");
    put(&root, "docs/process/audits/x.md", "audit\n");
    put(&root, ".tooling/logs/review-ledger/2026-11.md", "row\n");
    git(
        &root,
        &[
            "add",
            "specs/open/features/9001-x/request.md",
            "docs/process/audits/x.md",
            ".tooling/logs/review-ledger/2026-11.md",
        ],
    );
    git(
        &root,
        &["commit", "-qm", "9001 T02 moved to 9002 T05; T03 filed"],
    );
    let moved = cli_with(&words(&["9001", "T02 T77"]), &root, WHY, &env);
    assert_eq!(
        moved.stderr,
        "task-withdraw: refused, nothing written (451 T359):\n  T77 is no open task of 9001-x\n"
    );
    // its code carried: a commit since origin/main whose head names the feature's number and the task
    put(&root, "scripts/b.py", "y = 2\n");
    git(&root, &["add", "scripts/b.py"]);
    git(&root, &["commit", "-qm", "9001 T02: the second, built"]);
    let carried = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    assert!(carried.stderr.contains("  T02's code is carried in the clone (the commit \"9001 T02: the second, built\", since origin/main): a task with code closes by a landing - make land F=9001 T=T02\n"), "{}", carried.stderr);
    assert!(!carried.stderr.contains("is started"), "{}", carried.stderr);
    published(&root);
    // the feature's last open boxes: the closing check is the last tick's
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T02 the second\n- [x] T09 done\n",
    );
    let last = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    assert_eq!(last.stderr, "task-withdraw: refused, nothing written (451 T359):\n  T02 would leave 9001-x no open box: the feature's last tick runs the closing check, which a withdrawal does not - close it with make tick F=9001\n");
    // a file that cannot be read raises, and a held filing lock refuses
    std::fs::write(root.join("specs/open/features/9001-x/plan.md"), [0xff]).unwrap();
    assert_eq!(cli_with(&words(&["9001", "T02"]), &root, WHY, &env).code, 1);
    dir.held_lock(0, usize::MAX, || {});
    let at_once = env_of(&[("KARO_TASK_ADD_LOCK_WAIT", "0")]);
    let locked = cli_with(&words(&["9001", "T02"]), &root, WHY, &at_once);
    assert!(locked.stderr.contains("still holds"), "{}", locked.stderr);
}

// A task a builder holds a pool tree for, with no start made, is refused with the release named. A tree held for another feature's
// task of that id, and a free one, hold nothing; a hold naming no feature is any feature's.
#[test]
fn a_task_a_builder_holds_a_pool_tree_for_is_refused() {
    let dir = repo("withdraw-pooled");
    let root = root_of(&dir);
    let env = env_of(&[("KARO_EVENTS_DIR", &dir.join("events").to_string_lossy())]);
    let tree = root.to_string_lossy();
    let pool = |feature: &str, tasks: &[&str]| {
        let tree = karo_text::builder_pool::Tree {
            tree: root.join("pool-b1"),
            feature: feature.to_owned(),
            tasks: words(tasks),
            since: "2026-11-26T22:29:28Z".to_owned(),
        };
        karo_text::builder_pool::write(&root.join(".git"), &[tree]).unwrap();
    };
    pool("9001", &["T07", "T02"]);
    let held = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    assert_eq!(held.stderr, format!("task-withdraw: refused, nothing written (451 T359):\n  T02 is held by a builder's pool tree ({tree}/pool-b1, held for 9001 T07,T02 since 2026-11-26T22:29:28Z): its builder may be working it - free the tree first: make builder-tree-release T=T02 F=9001\n"));
    for (feature, tasks) in [("9002", &["T02"][..]), ("", &[])] {
        pool(feature, tasks);
        // the command's own entry, the environment read from the process: refused for T77 alone, the pool naming nothing
        let other = cli(&words(&["9001", "T77"]), &root, WHY);
        assert_eq!(other.stderr, "task-withdraw: refused, nothing written (451 T359):\n  T77 is no open task of 9001-x\n");
    }
    pool("", &["T02"]);
    let bare = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    let named = bare
        .stderr
        .contains("  T02 is held by a builder's pool tree (");
    assert!(named);
}

// The withdrawal a builder makes of its own task from its own tree (`make builder-done ALREADY_BUILT=`) passes over that tree's
// hold and start, which `make task-withdraw` refuses, and every other refusal stands.
#[test]
fn a_builder_s_own_tree_withdraws_its_own_held_and_started_task() {
    let dir = repo("withdraw-own");
    let root = root_of(&dir);
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &stub("T02", false),
    );
    let held = karo_text::builder_pool::Tree {
        tree: root.clone(),
        feature: "9001".to_owned(),
        tasks: words(&["T02"]),
        since: "2026-12-03T00:00:00Z".to_owned(),
    };
    karo_text::builder_pool::write(&root.join(".git"), &[held]).unwrap();
    let start_env = env_of(&[("KARO_GATE_TREE", &root.to_string_lossy())]);
    let started = crate::task_start::cli_with(&words(&["9001", "T02"]), &root, &start_env);
    assert_eq!(started.code, 0, "{}", started.stderr);
    // the hold and the start are the tree's own: withdrawn; a missing task is still refused from its own tree
    let own = super::in_own_tree(&root, "9001", &words(&["T02"]), WHY).map(|_| ());
    assert!(own.is_ok(), "{own:?}");
    let missing = super::in_own_tree(&root, "9001", &words(&["T77"]), WHY).unwrap_err();
    let named = missing.contains("  T77 is no open task of 9001-x\n");
    assert!(named, "{missing}");
    // a file that cannot be read raises, its traceback the refusal's text
    let plan = std::fs::read(root.join("specs/open/features/9001-x/plan.md")).unwrap();
    std::fs::write(root.join("specs/open/features/9001-x/plan.md"), [0xff]).unwrap();
    let raised = super::in_own_tree(&root, "9001", &words(&["T02"]), WHY).unwrap_err();
    assert!(raised.contains("Traceback"), "{raised}");
    std::fs::write(root.join("specs/open/features/9001-x/plan.md"), plan).unwrap();
    let text = std::fs::read_to_string(root.join(T02_CLOSED)).unwrap();
    assert!(text.contains("\nwithdrawn: "), "{text}");
    let elsewhere = dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    // another tree is not the own one, by path or resolved
    assert!(!super::is_own(Some(&elsewhere), &root));
}

// A TASK WHOSE OWN COMMIT IS ALREADY ON `staging`, its box left open (501 T49, built by a3d30bba51 and dispatched again two days
// later): its builder closes it from its own tree, the box and the event log naming the commit. `make task-withdraw` still refuses
// it, and so does the builder's own closing while `staging` lacks the commit or the commit leaves the task open by its message.
#[test]
fn a_task_whose_commit_staging_holds_closes_as_built_from_its_own_tree_alone() {
    let dir = repo("withdraw-built");
    let root = root_of(&dir);
    let env = env_of(&[("KARO_EVENTS_DIR", &dir.join("events").to_string_lossy())]);
    let t02 = words(&["T02"]);
    let own = |why: &str| super::withdraw(&root, "9001", &t02, why, &env, Some(&root)).unwrap();
    let refused = |why: &str| own(why).unwrap_err().stderr;
    let build = |file: &str, message: &str| {
        put(&root, file, "x = 1\n");
        git(&root, &["add", file]);
        git(&root, &["commit", "-qm", message]);
        git(&root, &["rev-parse", "HEAD"])
    };
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &stub("T02", false),
    );
    let first = build("scripts/c.py", "9001 T02 and a deadlock: built by hand");
    let landing = "  T02's code is carried in the clone (the commit \"9001 T02 and a deadlock: built by hand\", since origin/main): a task with code closes by a landing - make land F=9001 T=T02\n";
    // no staging, then a staging without the commit
    assert!(refused(WHY).contains(landing));
    git(&root, &["update-ref", "refs/heads/staging", "HEAD^"]);
    assert!(refused(WHY).contains(landing));
    // on staging, and the newest leaves it open: refused with the way on
    let part = build("scripts/d.py", "9001 T02: half\n\nLeaves open: T02 -> T03");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let open = refused(WHY);
    let want = format!("  T02 is left open by its own commit {} \"9001 T02: half\" (its `Leaves open:` or `Completes:` line): it closes with what is left of it - build that and hand it in: make builder-done T=T02 F=9001 MSG=\"<subject>\"; where nothing is left, its tick is the session's (make tick): report it\n", &part[..10]);
    assert!(open.contains(&want), "{open}");
    // left open, it is read as undecided and no commit is named; so is one of no single feature
    let read = |feature: &str| super::built(&root, feature, &t02, WHY).unwrap();
    let plain = super::Built {
        task: "T02".to_owned(),
        why: WHY.to_owned(),
        decided: false,
    };
    assert_eq!(read("9001"), [plain.clone()]);
    assert_eq!(read("99999"), [plain]);
    // a later commit finishes it: `make task-withdraw` refuses it still, and its own tree closes it, every commit named
    let last = build("scripts/e.py", "9001 T02: the rest");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let by_hand = cli_with(&words(&["9001", "T02"]), &root, WHY, &env);
    let said = by_hand.stderr;
    assert!(said.contains("make land F=9001 T=T02"), "{said}");
    // a commit main holds already is what it was built by all the same
    published(&root);
    // its section an unfilled stub, a withdrawal closes it; filled in or reviewed, it is decided and a tick does
    let ruled = "{\"tasks\": {\"T02\": {\"reviewed\": \"2026-12-23\"}}}";
    for (plan, review, decided) in [
        (stub("T02", false), "{}", false),
        (stub("T02", false), ruled, true),
        ("### T02 (why)\n\nfilled\n".to_owned(), "{}", true),
    ] {
        plan_files(&root.join("specs/open/features/9001-x"), &plan);
        karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), review);
        let one = read("9001").remove(0);
        assert_eq!((one.task.as_str(), one.decided), ("T02", decided));
        assert!(one.why.contains(&last[..10]), "{}", one.why);
    }
    std::fs::write(root.join("specs/open/features/9001-x/plan.md"), [0xff]).unwrap();
    let raised = super::built(&root, "9001", &t02, WHY).unwrap_err();
    assert!(raised.contains("Traceback"), "{raised}");
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), "{}");
    plan_files(&root.join("specs/open/features/9001-x"), "");
    // the stub as a plan from before the task was a file holds it
    put(
        &root,
        "specs/open/features/9001-x/plan.md",
        &stub("T02", false),
    );
    let why = format!("already built - commit {}", &last[..12]);
    let out = own(&why).map_err(|r| r.stderr).unwrap();
    let named = format!("{why} (its code: {}, {})", &part[..10], &first[..10]);
    assert!(out.contains(&named), "{out}");
    assert!(out.contains("its unfilled plan stub removed"), "{out}");
    let text = std::fs::read_to_string(root.join(T02_CLOSED)).unwrap();
    assert!(text.contains("\nwithdrawn: "), "{text}");
    assert!(text.contains(&named), "{text}");
}

// A TASK MOVED WITH ITS BOX OPEN AFTER ITS CODE LANDED (493 T34, built as 477 T622): the commits under each id it had are its own, so
// its builder closes it as built, `make task-withdraw` refuses it while `develop` lacks them, and an old commit that leaves the old id
// open leaves the task open.
#[test]
fn a_moved_task_s_commits_under_its_old_ids_are_its_own() {
    let dir = repo("withdraw-moved");
    let root = root_of(&dir);
    let env = env_of(&[("KARO_EVENTS_DIR", &dir.join("events").to_string_lossy())]);
    let t02 = words(&["T02"]);
    let map =
        "8001 T622\t8002 T5\t2026-12-17\n8002 T5\t9001 T02\t2026-12-18\nS7\t9001 T01\t2026-12-18\n";
    assert!(karo_records::features::moved::parse(map).is_ok());
    put(&root, karo_records::features::moved::MAP, map);
    plan_files(
        &root.join("specs/open/features/9001-x"),
        "### T02 (why)\n\nfilled\n",
    );
    let build = |file: &str, message: &str| {
        put(&root, file, "x = 1\n");
        git(&root, &["add", file]);
        git(&root, &["commit", "-qm", message]);
        git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let read = || super::built(&root, "9001", &t02, WHY).unwrap().remove(0);
    // another task of the old feature is not this one: no commit named
    build("scripts/c.py", "8001 T6220: another's");
    assert_eq!((read().decided, read().why.as_str()), (false, WHY));
    // the first id's commit leaves that id open: so is the task
    let half = build(
        "scripts/d.py",
        "8001 T622: half\n\nLeaves open: T622 -> T623",
    );
    assert!(!read().decided);
    let own = super::withdraw(&root, "9001", &t02, WHY, &env, Some(&root)).unwrap();
    let refused = own.unwrap_err().stderr;
    let open = format!("T02 is left open by its own commit {}", &half[..10]);
    assert!(refused.contains(&open), "{refused}");
    // the second id's finishes it: decided, both commits named, the newest first
    let rest = build("scripts/e.py", "8002 T5: the rest");
    let one = read();
    let named = format!("(its code: {}, {})", &rest[..10], &half[..10]);
    assert!(one.decided && one.why.ends_with(&named), "{}", one.why);
    // unlanded, no withdrawal by hand
    let by_hand = cli_with(&words(&["9001", "T02"]), &root, WHY, &env).stderr;
    let carried = "T02's code is carried in the clone (the commit \"8002 T5: the rest\"";
    assert!(by_hand.contains(carried), "{by_hand}");
    // a standalone task's, its id alone at the subject's head or behind its key
    let first = build("scripts/f.py", "standalone S7: half");
    let last = build("scripts/g.py", "S7: the rest");
    let one = super::built(&root, "9001", &words(&["T01"]), WHY).unwrap();
    let named = format!("(its code: {}, {})", &last[..10], &first[..10]);
    assert!(one[0].why.ends_with(&named), "{}", one[0].why);
}

// The two readings by themselves: a commit subject that names a task as its own, and a plan without a task's stub.
#[test]
fn a_subject_names_its_task_and_a_stub_is_the_template_alone() {
    assert!(names("451 T359: the two ways out", "451", "T359"));
    assert!(names("451 T299 T282: a bundle", "451", "T282"));
    assert!(!names("451 T35: another", "451", "T359"));
    assert!(!names("4510 T359: another feature", "451", "T359"));
    assert!(!names("the sampler's log, and T359 filed", "451", "T359"));
    assert!(!names("451 T1: it mentions T359 after", "451", "T359"));
    // a commit counts as code only by a path outside specs/, docs/process/audits/ and the ledger; a merge lists none
    let log = "\u{1}a1 451 T359: built\n\nspecs/open/features/451-x/tasks.md\nrust/a.rs\n\u{1}a2 451 T359 moved to 462 T1\n\nspecs/open/features/451-x/tasks.md\nspecs/open/features/451-x/request.md\n\u{1}a3 451 T359: audited\n\ndocs/process/audits/a.md\n.tooling/logs/review-ledger/2026-11.md\n\u{1}a4 Merge main\n\u{1}a5 451 T359: the ledger's neighbor\n\n.tooling/logs/review-ledger/2026-11.md.bak\n";
    let read: Vec<(String, String)> = code_commits(log)
        .into_iter()
        .map(|c| (c.sha, c.subject))
        .collect();
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    let want = [
        pair("a1", "451 T359: built"),
        pair("a5", "451 T359: the ledger's neighbor"),
    ];
    assert_eq!(read, want);
    // the commits of a task's code are named after the reason, but for one it names already; a sha shorter than the cut is whole
    let shas = words(&["0123456789abcdef", "fedcba9876543210", "abc"]);
    assert_eq!(naming("built", &[]), "built");
    assert_eq!(naming("built by 01234567", &shas[..1]), "built by 01234567");
    assert_eq!(
        naming("built by 01234567", &shas),
        "built by 01234567 (its code: fedcba9876, abc)"
    );
    // no heading of the task, one that only mentions it among them
    let other = "### T180 (449's T351 and T359 bundles)\n\ntext\n";
    assert_eq!(without_stub(other, "T359"), Ok(None));
    // the stub at the end of the file with no blank line after, and a hand-filled section
    let bare = stub("T359", false);
    assert_eq!(
        without_stub(bare.trim_end(), "T359"),
        Ok(Some(String::new()))
    );
    assert_eq!(
        without_stub("### T358, T359 (bundle)\n\nfilled\n", "T359"),
        Err(())
    );
}

// Whether the tasks named are the feature's last open boxes, which a withdrawal refuses and `make builder-done ALREADY_BUILT=`
// ticks in its place; where there is no spec directory, they never are.
#[test]
fn the_last_open_boxes_are_told_from_the_rest() {
    let dir = repo("withdraw-last");
    let root = root_of(&dir);
    task_files(
        &root.join("specs/open/features/9001-x"),
        "# Tasks\n\n- [ ] T01 one\n- [x] T02 two\n- [ ] T03 three\n",
    );
    assert!(!super::last_boxes(&root, "9001", &words(&["T01"])));
    assert!(super::last_boxes(&root, "9001", &words(&["T01", "T03"])));
    // a task with no open box here (its box in a lane batch's snapshot alone) closes nothing, though the count matches
    assert!(!super::last_boxes(&root, "9001", &words(&["T01", "T09"])));
    assert!(!super::last_boxes(&root, "9002", &words(&["T01", "T03"])));
    // the GM's box is no task: with it alone left, these are the last, and a withdrawal of them is refused as any feature's last is
    let gm = "- [ ] GM review (make gm-reviewed F=9001)\n";
    let tasks = format!("# Tasks\n\n- [ ] T01 one\n- [x] T02 two\n{gm}");
    task_files(&root.join("specs/open/features/9001-x"), &tasks);
    plan_files(&root.join("specs/open/features/9001-x"), "# Plan\n");
    assert!(super::last_boxes(&root, "9001", &words(&["T01"])));
    let refused = super::cli(&words(&["9001", "T01"]), &root, "a duplicate of T02");
    assert_eq!(refused.code, 2);
    assert!(
        refused.stderr.contains("would leave 9001-x no open box"),
        "{}",
        refused.stderr
    );
}

// In a plan rolled over into `plan/` parts, an unfilled stub in a part is removed from the part, and a filled section in the
// task's own file refuses the withdrawal.
#[test]
fn a_rolled_over_plan_s_stub_is_removed_from_its_part_and_a_filled_section_refuses() {
    use karo_records::features::archive::plan_parts::{END, MARK};
    let dir = repo("withdraw-parts");
    let root = root_of(&dir);
    let env = env_of(&[("KARO_EVENTS_DIR", &dir.join("events").to_string_lossy())]);
    let d = root.join("specs/open/features/9001-x");
    let tasks = karo_records::features::tasks::open_text(&d).unwrap();
    task_files(
        &root.join("specs/open/features/9001-x"),
        &format!("{tasks}- [ ] T10 a duplicate\n- [ ] T11 worked\n"),
    );
    let plan = format!("# plan\n\n{MARK}\n- `plan/01-t10.md`\n{END}\n\n## T99 - the close\n");
    // a task's filled section is in its own file; the stub stands as a plan from before the task was a file holds it
    plan_files(
        &root.join("specs/open/features/9001-x"),
        "## T11 (why)\n\nfilled in\n",
    );
    put(&root, "specs/open/features/9001-x/plan.md", &plan);
    let part = format!(
        "<!-- Part 1 -->\n\n{}## T11 (why)\n\nfilled in\n",
        stub("T10", false)
    );
    put(&root, "specs/open/features/9001-x/plan/01-t10.md", &part);
    let worked = cli_with(&words(&["9001", "T11"]), &root, WHY, &env);
    assert!(
        worked
            .stderr
            .contains("T11's plan section has been filled in"),
        "{}",
        worked.stderr
    );
    let said = cli_with(&words(&["9001", "T10"]), &root, WHY, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(
            "its unfilled plan stub removed from specs/open/features/9001-x/plan/01-t10.md"
        ),
        "{}",
        said.stdout
    );
    let left =
        std::fs::read_to_string(root.join("specs/open/features/9001-x/plan/01-t10.md")).unwrap();
    assert_eq!(left, "<!-- Part 1 -->\n\n## T11 (why)\n\nfilled in\n");
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/9001-x/plan.md")).unwrap(),
        plan
    );
}

// A task that is a file of its own is withdrawn in it: the file closed, its line read as a withdrawn one, and no tasks.md made.
#[test]
fn a_task_s_own_file_is_withdrawn_to_closed() {
    let dir = repo("withdraw-file");
    let root = root_of(&dir);
    let events = dir.join("events");
    let env = env_of(&[("KARO_EVENTS_DIR", &events.to_string_lossy())]);
    put(
        &root,
        "specs/open/features/9001-x/tasks/F9001.T10.md",
        "---\nid: F9001.T10\ntitle: a duplicate\ntype: Lane\n---\n",
    );
    let said = cli_with(&words(&["9001", "T10"]), &root, WHY, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("open/features/9001-x/tasks/F9001.T10.md"),
        "{}",
        said.stdout
    );
    let d = root.join("specs/open/features/9001-x");
    assert!(!d.join("tasks.md").exists());
    assert!(!d.join("tasks/F9001.T10.md").exists());
    let done = karo_records::features::tasks::done_text(&d).unwrap();
    let line = done.lines().find(|l| l.contains("T10")).unwrap();
    assert!(karo_records::features::withdrawn_box(line), "{line}");
}

// Tasks of 476 filed before the documents moved on 2026-12-08 could not be withdrawn, their own files' unfilled stubs taken for written ones
// (S1517). Would catch that, a filled section in a task's own file passed, or a refusal that does not name that file.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn a_task_s_own_file_is_withdrawn_with_an_old_stub_and_refused_by_its_path_with_a_filled_one() {
    let dir = repo("withdraw-old-stub");
    let root = root_of(&dir);
    let events = dir.join("events");
    let env = env_of(&[("KARO_EVENTS_DIR", &events.to_string_lossy())]);
    let old = stubs("T10")
        .into_iter()
        .rfind(|s| s.contains(concat!("under dev/", "measurements/")))
        .unwrap();
    let file = "specs/open/features/9001-x/tasks/F9001.T10.md";
    let text = format!("---\nid: F9001.T10\ntitle: a duplicate\ntype: Lane\n---\n\n{old}");
    put(
        &root,
        file,
        &text.replace("<the place as it should be>", "the wells drawn"),
    );
    let worked = cli_with(&words(&["9001", "T10"]), &root, WHY, &env);
    let want = format!("T10's plan section has been filled in ({file}): it is no withdrawal");
    assert!(worked.stderr.contains(&want), "{}", worked.stderr);
    // the same where the feature has no plan.md (S2094)
    std::fs::remove_file(root.join("specs/open/features/9001-x/plan.md")).unwrap();
    let worked = cli_with(&words(&["9001", "T10"]), &root, WHY, &env);
    assert!(worked.stderr.contains(&want), "{}", worked.stderr);
    put(&root, file, &text);
    let said = cli_with(&words(&["9001", "T10"]), &root, WHY, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!root.join(file).exists());
}

// A standalone task is withdrawn by its id to the finished ones' folder, though it is the only one open: its home never closes.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn a_standalone_task_is_withdrawn_though_the_last_one_open() {
    let dir = repo("withdraw-standalone");
    let root = root_of(&dir);
    let events = dir.join("events");
    let env = env_of(&[("KARO_EVENTS_DIR", &events.to_string_lossy())]);
    let own = "---\nid: S2\ntitle: a duplicate\ntype: Lane\n---\n";
    // one whose section is filled in is refused as a feature's is (S2094), and one with its stub alone is not
    let file = "specs/open/standalone-tasks/S2.md";
    let filled = stub("S2", false).replace("<what changes, where", "<the well moves, where");
    put(&root, file, &format!("{own}\n{filled}"));
    let worked = cli_with(&words(&["standalone", "S2"]), &root, WHY, &env);
    let want = format!("S2's plan section has been filled in ({file})");
    assert!(worked.stderr.contains(&want), "{}", worked.stderr);
    put(&root, file, &format!("{own}\n{}", stub("S2", false)));
    assert!(!super::last_boxes(&root, "standalone", &["S2".to_owned()]));
    let said = cli_with(&words(&["standalone", "S2"]), &root, WHY, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!root.join("specs/open/standalone-tasks/S2.md").exists());
    let closed = root.join("specs/closed/standalone-tasks/S2.md");
    let text = std::fs::read_to_string(closed).unwrap();
    let kept = text.contains("\nwithdrawn: ") && text.contains(WHY);
    assert!(kept, "{text}");
}

// Promotion's runner files a task with its finding written under the header and no template. Would catch such a task, which nobody has
// worked, refused as filled in (S2094), its folded note or a changed header taken for work, or the text a builder added passed.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn a_task_that_says_what_its_filing_wrote_is_withdrawn_and_one_written_in_since_is_refused() {
    let dir = repo("withdraw-as-filed");
    let root = root_of(&dir);
    let events = dir.join("events");
    let env = env_of(&[("KARO_EVENTS_DIR", &events.to_string_lossy())]);
    let file = "specs/open/standalone-tasks/S3.md";
    let head = "---\nid: S3\ntitle: a figure past its limit\ntype: Lane\n---\n";
    let found = "\n### S3 (found by the watchdog)\n\nRead the page and mend the cause.\n";
    let withdraw = || cli_with(&words(&["standalone", "S3"]), &root, WHY, &env);
    let want = "S3's plan section has been filled in";
    put(&root, file, &format!("{head}{found}"));
    // no commit holds it yet: nothing says it was filed so
    assert!(withdraw().stderr.contains(want));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S3 filed"]);
    put(
        &root,
        file,
        &format!("{head}{found}\n**Small change.** the limit.\n"),
    );
    let worked = withdraw();
    assert!(worked.stderr.contains(want), "{}", worked.stderr);
    let head = head.replace("Lane\n", "Lane\nresearch: rendering\n");
    let note = "      folded in: seen again\n";
    put(&root, file, &format!("{head}\n{note}{found}"));
    let said = withdraw();
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!root.join(file).exists());
    // a task with no file of its own has no filing to be as
    assert!(!super::filed::unchanged(
        &root.join("specs/open/standalone-tasks"),
        "S9"
    ));
}
