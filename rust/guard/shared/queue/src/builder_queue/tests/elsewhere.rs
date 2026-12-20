// 489 T04 (plan D6): `waits=` takes a qualified `<feature>:T<n>` beside the bare form, resolved through the task map
// (`features/moved.rs`): one that resolves to the line's own feature is read as its bare id, one of another feature by that
// feature's box.

use super::*;

// A moved line's `waits=477:T5` (D6's qualified form) is read, kept and written back as it was read.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_qualified_wait_is_read_and_written_back() {
    let q = parse("T3 fix files=a waits=477:T5,T1,GM\n").unwrap();
    assert_eq!(q[0].waits, vec!["477:T5", "T1"]);
    assert!(q[0].gm);
    assert_eq!(q[0].text(), "T3 fix crates=- files=a waits=477:T5,T1,GM");
    // a qualified word that names no task, or no feature number, is no wait
    assert!(parse("T3 fix files=a waits=477:X5\n").is_err());
    assert!(parse("T3 fix files=a waits=x:T5\n").is_err());
    assert!(parse("T3 fix files=a waits=:T5\n").is_err());
}

// Through the map a qualified wait reaches where its task is now: the line's own feature's box read as a bare wait's is, another
// feature's by its ticked box, a feature or a box that is not there named so and never met.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_qualified_wait_resolves_through_the_map_and_reads_its_own_features_box() {
    let (_dir, clone) = world(
        "elsewhere",
        "T3 fix files=a waits=477:T5\nT8 fix files=c waits=477:T6\nT10 fix files=d waits=9:T1\nT11 fix files=e waits=477:T7\nT12 fix files=f waits=9:T2\nT13 fix files=g waits=9:T4\nT14 fix files=h waits=451:T1\n",
        POOL,
    );
    put(
        &clone.join(l7r_records::features::moved::MAP),
        "477 T5\t451 T1\t2026-12-16\n477 T6\t480 T2\t2026-12-16\n480 T2\t451 T3\t2027-01-04\n",
    );
    put(&clone.join("specs/9-none/tasks-done.md"), "- [x] T2 done\n");
    let common = clone.join(".git");
    let trees = l7r_base::builder_pool::read(&common);
    let b = board(&clone, &common, &clone.join("specs/451-x"), &trees).unwrap();
    // moved into 451 and ticked there: met; moved twice into 451, open: waits on the bare id
    assert_eq!(b.states[0], State::Ready, "{:?}", b.states);
    assert_eq!(b.states[1], State::Waiting("T3".to_owned()));
    // another feature's box, open: waits naming it; ticked: met
    assert_eq!(
        b.states[2],
        State::Waiting("9:T1 (another feature's task: its box not yet ticked)".to_owned())
    );
    assert_eq!(
        b.states[3],
        State::Waiting("477:T7 (no feature 477 under specs/)".to_owned())
    );
    assert_eq!(b.states[4], State::Ready, "{:?}", b.states);
    assert_eq!(
        b.states[5],
        State::Waiting("9:T4 (no box of 9's)".to_owned())
    );
    // its own feature named: the bare id's
    assert_eq!(b.states[6], State::Ready, "{:?}", b.states);
    assert_eq!(
        b.facts.elsewhere,
        [
            (
                "477:T7".to_owned(),
                "477:T7 (no feature 477 under specs/)".to_owned()
            ),
            (
                "9:T1".to_owned(),
                "9:T1 (another feature's task: its box not yet ticked)".to_owned()
            ),
            ("9:T4".to_owned(), "9:T4 (no box of 9's)".to_owned()),
        ]
        .into()
    );
}

// 494 T48: another feature's task clears a wait as the line's own feature's does - its done commit in the tree a handout starts from
// meets it with its box still open, `develop`'s or, for an entry starting at `staging`'s tip, `staging`'s - and names what is owed.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_wait_on_another_feature_s_task_clears_as_its_own_feature_s_does() {
    let (_dir, clone) = world("elsewhere-done", "T3 fix files=a waits=9:T1\n", POOL);
    let common = clone.join(".git");
    let dir = clone.join("specs/451-x");
    let state = || {
        let trees = l7r_base::builder_pool::read(&common);
        board(&clone, &common, &dir, &trees).unwrap().states[0].clone()
    };
    let at = |name: &str, rev: &str| git(&clone, &["update-ref", name, rev]);
    let sets = |text: &str| put(&clone.join("docs/settings/switches.json"), text);
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "base"]);
    for name in ["heads/base", "heads/develop", "remotes/origin/main"] {
        at(&format!("refs/{name}"), "HEAD");
    }
    git(
        &clone,
        &["commit", "-q", "--allow-empty", "-m", "9 T1: the change"],
    );
    at("refs/heads/change", "HEAD");
    let change = std::fs::read_to_string(common.join("refs/heads/change")).unwrap();
    let change = change.trim();
    put(
        &common.join(POOL_LOG),
        &format!("{{\"event\":\"done\",\"detail\":\"9 T1\",\"commit\":\"{change}\",\"handed_in\":true}}\n"),
    );
    let why = |base: &str| {
        let short = &change[..10];
        State::Waiting(format!("9:T1 (its done commit {short} not yet on {base})"))
    };
    assert_eq!(state(), why("origin/main"));
    sets("{\"start-base\": {\"state\": \"develop\"}}\n");
    assert_eq!(state(), why("develop"));
    // `staging` holds it: the entry waiting on it starts there
    at("refs/heads/staging", change);
    assert_eq!(state(), State::Ready);
    at("refs/heads/staging", "refs/heads/base");
    at("refs/heads/develop", change);
    assert_eq!(state(), State::Ready);
    // its done commit not yet carried: it waits, as a bare wait does
    at("refs/l7r/done/9-T1", change);
    let open = "9:T1 (another feature's task: its box not yet ticked)";
    assert_eq!(state(), State::Waiting(open.to_owned()));
    git(&clone, &["update-ref", "-d", "refs/l7r/done/9-T1"]);
    // ticked on `staging` and not on `develop`: handed in, its promotion owed
    put(&common.join(POOL_LOG), "");
    put(&clone.join("specs/9-none/tasks.md"), "- [x] T1 ticked\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "9 T1: ticked"]);
    at("refs/heads/staging", "HEAD");
    sets("{\"start-base\": {\"state\": \"develop\"}, \"hand-in-base\": {\"state\": \"staged\"}}\n");
    let ticked = "9:T1 (ticked on staging, not yet promoted to develop)";
    assert_eq!(state(), State::Waiting(ticked.to_owned()));
    // a feature `staging` alone holds is read there
    std::fs::remove_dir_all(clone.join("specs/9-none")).unwrap();
    assert_eq!(state(), State::Waiting(ticked.to_owned()));
    at("refs/heads/develop", "HEAD");
    assert_eq!(state(), State::Ready);
}
