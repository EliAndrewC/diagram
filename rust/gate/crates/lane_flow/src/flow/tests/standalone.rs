// A STANDALONE TASK THROUGH THE FLOW: `S2.md`, filed under `specs/open/standalone-tasks`, is handed in, promoted or ejected by its id as a
// feature's task is. Its key is the word `standalone` where a feature's is its number, as the Makefile gives it for `T=S2`.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_gate_land_carry::eject_revert::{eject, Ejection};
use karo_text::builder_pool;

use super::{handed, World, DEVELOP, STAGING, WORK};

pub(super) const KEY: &str = "standalone";
pub(super) const OPEN: &str = "specs/open/standalone-tasks/S2.md";
pub(super) const CLOSED: &str = "specs/closed/standalone-tasks/S2.md";
// A line of work: ten of them are no small change, whose hand-in is asked its questions.
pub(super) const LARGE: &str = "the standalone task's work\n";
pub(super) const OWN: &str = "---\nid: S2\ntitle: the flow's own task\ntype: Lane\nkind: mechanism/tooling\nresearch: rendering\n---\n\nWhy.\n";

// `OPEN` filed onto `staging`, the pool tree at that tip and held for S2.
pub(super) fn filed(w: &World) -> String {
    filed_beside(w, &[])
}

// [`filed`], with the files `others` (path, text) in the same filing.
pub(super) fn filed_beside(w: &World, others: &[(&str, &str)]) -> String {
    let filing = w.root.parent().unwrap().join("filing");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    for (rel, text) in others.iter().chain(&[(OPEN, OWN)]) {
        put(&filing, rel, text);
    }
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "S2: filed"]);
    let was = git(&filing, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &was]);
    git(&w.tree, &["checkout", "-q", "--detach", &was]);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        KEY.clone_into(&mut t.feature);
        t.tasks = vec!["S2".to_owned()];
    }
    builder_pool::write(&w.common, &trees).unwrap();
    was
}

// The standalone tasks' files as `rev` holds them, open and closed.
pub(super) fn files(w: &World, rev: &str) -> Vec<String> {
    let names = git(
        &w.root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            rev,
            "specs/open/standalone-tasks",
            "specs/closed/standalone-tasks",
        ],
    );
    names.lines().map(str::to_owned).collect()
}

// S2 filed, then handed in by its id: the commit before the hand-in, and the hand-in's own.
fn handed_in(w: &World) -> (String, String) {
    let was = filed(w);
    (was, handed_in_at(w))
}

// S2, filed, handed in by its id: the hand-in's own commit.
fn handed_in_at(w: &World) -> String {
    put(&w.tree, WORK, "the standalone task's work\n");
    let var = |name: &str| match name {
        "MSG" => "S2: the flow's work\n\nDecisions: none".to_owned(),
        _ => String::new(),
    };
    let args = ["S2".to_owned(), KEY.to_owned()];
    handed(&karo_gate_land::hand_in_with(&args, &w.tree, &var));
    w.tip(STAGING)
}

// The hand-in's one commit holds the work and the file's move, though S2 is the only standalone task open: its home never closes, so no
// closing check is asked. The promotion carries it.
#[test]
fn a_standalone_task_is_handed_in_and_promoted_by_its_id() {
    let w = World::new("flow-standalone");
    let was = filed_beside(&w, &[]);
    let tip = handed_in_at(&w);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let mut changed = w.changed(&tip);
    changed.retain(|p| !p.starts_with("docs/"));
    // git names a moved file by its new place
    assert_eq!(changed, [WORK, CLOSED]);
    assert_eq!(files(&w, &tip), [CLOSED]);
    let closed = git(&w.root, &["show", &format!("{tip}:{CLOSED}")]);
    assert!(closed.contains("\nverify: DONE. "), "{closed}");
    assert!(w.promote());
    assert_eq!(files(&w, &w.tip(DEVELOP)), [CLOSED]);
}

// S2 withdrawn on `staging` while its builder works, as the audit of 2026-12-28 withdrew S1902 (S2513). Would catch: its section handed in
// with nothing asked of it, and its file still saying withdrawn beside the work.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_task_withdrawn_while_it_is_built_is_asked_as_any_and_closed_as_built() {
    let w = World::new("flow-standalone-withdrawn");
    let base = filed(&w);
    let filing = w.root.parent().unwrap().join("filing");
    let gone = OWN.replace(
        "\n---\n\n",
        "\nwithdrawn: 2026-12-28: built already\n---\n\n",
    );
    std::fs::remove_file(filing.join(OPEN)).unwrap();
    put(&filing, CLOSED, &gone);
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "S2 withdrawn"]);
    let was = git(&filing, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &was]);
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]).trim(), base);
    // what its builder wrote in the open file: a small change with an aim left open, refused as any task's is
    let section = |aims: &str| format!("{OWN}\n**Small change.** One bound is mended.\n\n{aims}\n");
    let msg = "S2: the flow's work\n\nDecisions: none";
    put(&w.tree, WORK, &LARGE.repeat(12));
    let asked = "### S2 Questions: Aim, any work (docs/process/question-lists/aim.md)\n\n3. **Does it hide the fault?**\n   - **Answer**: <what>";
    put(&w.tree, OPEN, &section(asked));
    let said = hand_in_as(&w, msg);
    let why = "no plan review rules on its three aims";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    // the refusal left the work on the withdrawn file's place: answered there, and handed in
    let aims = "**Aims.** (1) No complaint. (2) No amount. (3) `docs/a.md` shows the cause gone.";
    put(
        &w.tree,
        CLOSED,
        &section(aims).replace(
            "\n---\n\n",
            "\nwithdrawn: 2026-12-28: built already\n---\n\n",
        ),
    );
    let said = hand_in_as(&w, msg);
    handed(&said);
    assert!(
        said.stdout.contains("was withdrawn while it was built"),
        "{}",
        said.stdout
    );
    let tip = w.tip(STAGING);
    assert_eq!(files(&w, &tip), [CLOSED]);
    let closed = git(&w.root, &["show", &format!("{tip}:{CLOSED}")]);
    assert!(
        closed.contains("\nverify: DONE. ") && !closed.contains("\nwithdrawn: "),
        "{closed}"
    );
    assert!(closed.contains("One bound is mended."), "{closed}");
}

// Would catch: a hand-in that ticks its task with a question of the task's lists open.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
#[test]
fn a_task_with_an_open_question_is_not_handed_in_until_it_is_answered() {
    let w = World::new("flow-standalone-questions");
    let was = filed(&w);
    let list = "### S2 Questions: Lane, new (docs/process/question-lists/lane.md)\n\n1. **Is it asked for?**\n   - **Answer**: ";
    put(&w.tree, WORK, &LARGE.repeat(10));
    put(&w.tree, OPEN, &format!("{OWN}\n{list}Yes.\n"));
    let said = hand_in_as(&w, "S2: the flow's work\n\nDecisions: none");
    assert_ne!(said.code, 0, "{}", said.stdout);
    let why = "S2's questions are not all answered - Lane: 1 names nothing that can be looked up";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    put(
        &w.tree,
        OPEN,
        &format!("{OWN}\n{list}RN-213 asks for it.\n"),
    );
    handed(&hand_in_as(&w, "S2: the flow's work\n\nDecisions: none"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}

// Would catch: a task handed in with no answer to whether it hides the fault, or with that question's list taken out for a reason.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first.
#[test]
fn a_task_is_not_handed_in_until_it_says_whether_it_hides_the_fault() {
    let w = World::new("flow-standalone-aim");
    let was = filed(&w);
    let list = "### S2 Questions: Aim, any work (docs/process/question-lists/aim.md)\n\n";
    let asked = "3. **Does it hide the fault?**\n   - **Answer**: ";
    put(&w.tree, WORK, &LARGE.repeat(10));
    put(&w.tree, OPEN, &format!("{OWN}\n{list}{asked}No.\n"));
    let said = hand_in_as(&w, "S2: the flow's work\n\nDecisions: none");
    assert_ne!(said.code, 0, "{}", said.stdout);
    let why = "S2's questions are not all answered - Aim: 3 names nothing that can be looked up";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    let answer = "`x.log` shows the cause, which the change takes away.";
    put(&w.tree, OPEN, &format!("{OWN}\n{list}{asked}{answer}\n"));
    handed(&hand_in_as(&w, "S2: the flow's work\n\nDecisions: none"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}

// Would catch: a speed-up handed in far above what it should take with no task that goes on, or its part refused once it names one.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
#[test]
fn a_speed_up_left_far_above_its_floor_is_handed_in_with_the_task_that_goes_on() {
    let w = World::new("flow-standalone-speed");
    let was = filed(&w);
    let list = "### S2 Questions: Speed-up, other work (docs/process/question-lists/speed-ups.md)\n\n12. **What should it take?** (when: both)\n   - **Answer**: 40 MB: 7 days of rows, `x.log`\n   - **After the work**: 11 times above, `x.log`";
    put(&w.tree, WORK, &LARGE.repeat(10));
    put(&w.tree, OPEN, &format!("{OWN}\n{list}\n"));
    let said = hand_in_as(&w, "S2: the flow's work\n\nDecisions: none");
    assert_ne!(said.code, 0, "{}", said.stdout);
    let why = "S2's questions are not all answered - Speed-up: 12 stands ten times or more above";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    put(&w.tree, OPEN, &format!("{OWN}\n{list}; goes on in S3\n"));
    handed(&hand_in_as(&w, "S2: the flow's work\n\nDecisions: none"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}

// Would catch: a change under ten code lines held at its hand-in for its question lists, or one that is not let through with them open.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
#[test]
fn a_small_change_is_handed_in_with_its_questions_unanswered() {
    let w = World::new("flow-standalone-small");
    let was = filed(&w);
    let list = "### S2 Questions: Aim, any work (docs/process/question-lists/aim.md)\n\n3. **Does it hide the fault?**\n   - **Answer**: <what>\n";
    put(&w.tree, OPEN, &format!("{OWN}\n{list}"));
    put(&w.tree, WORK, &LARGE.repeat(10));
    let said = hand_in_as(&w, "S2: the flow's work\n\nDecisions: none");
    assert!(
        said.stderr.contains("Aim: 3 not answered"),
        "{}",
        said.stderr
    );
    assert_eq!(w.tip(STAGING), was);
    put(&w.tree, WORK, &LARGE.repeat(9));
    handed(&hand_in_as(&w, "S2: the flow's work\n\nDecisions: none"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}

// Would catch: a change under the setting `small-change-lines` whose section says small change held for a plan review, or let through at
// under ten lines with its three aims answered by nobody; and one of ten lines or more asked a list that no reviewer reads.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
#[test]
fn a_small_change_is_handed_in_unreviewed_with_its_aims_answered() {
    let w = World::new("flow-standalone-unreviewed");
    let was = filed(&w);
    let aims = |said: &str| {
        let line = "**Small change.** One bound is mended.";
        format!("{OWN}\n{line}\n\n### S2 Questions: Aim, any work (docs/process/question-lists/aim.md)\n\n3. **Does it hide the fault?**\n   - **Answer**: {said}\n")
    };
    let msg = "S2: the flow's work\n\nDecisions: none";
    put(&w.tree, WORK, &LARGE.repeat(9));
    put(&w.tree, OPEN, &aims("<what>"));
    let said = hand_in_as(&w, msg);
    let why = "no plan review rules on its three aims";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    let paragraph =
        "**Aims.** (1) No complaint. (2) No amount. (3) `docs/a.md` shows the cause gone.";
    let unread = "### S2 Questions: Hook, new (docs/process/question-lists/hooks.md)\n\n1. **Is it needed?**\n   - **Answer**: <what>\n";
    put(
        &w.tree,
        OPEN,
        &format!("{}\n{paragraph}\n\n{unread}", aims("<what>")),
    );
    put(&w.tree, WORK, &LARGE.repeat(100));
    let said = hand_in_as(&w, msg);
    let why = "changes 100 code lines and only one under 100";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    put(&w.tree, WORK, &LARGE.repeat(99));
    handed(&hand_in_as(&w, msg));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}

// Would catch: a task built inside a small change asked for the approach the change itself does not owe, its host's file being closed first
// in the same hand-in (S2161 with S1344).
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
#[test]
fn a_task_built_inside_a_small_change_is_handed_in_with_it() {
    let stub = karo_gate_plan::plan::template::stubs("S3")[1].clone();
    built_inside("flow-standalone-small-inside", &stub);
}

// Would catch: a task the watchdog's look filed, its finding written in its file and no template, refused at the hand-in of the task it is
// built inside (S2542 in S2538), or its finding lost at the close.
// Asserts PLAN_LINTED_BEFORE_REVIEW.built_here_stands.
#[test]
fn a_task_filed_with_its_finding_is_handed_in_inside_another() {
    let found = "### S3 (found by the watchdog and filed by promotion's runner)\n\nlook 1 at S1.\n";
    let closed = built_inside("flow-standalone-found-inside", found);
    assert!(
        closed.contains(found.trim_end()) && closed.contains("\nbuilt-inside: S2\n"),
        "{closed}"
    );
}

// S3, filed with the section `stub`, built inside S2's small change and handed in with it: S3's closed file.
fn built_inside(tag: &str, stub: &str) -> String {
    let w = World::new(tag);
    let head = OWN.replace("id: S2", "id: S3").replace("Why.\n", "");
    let other = format!("{head}{stub}");
    filed_beside(&w, &[("specs/open/standalone-tasks/S3.md", &other)]);
    w.review_by_builder();
    let aims = "**Aims.** (1) No complaint. (2) No amount. (3) `docs/a.md` shows the cause gone.";
    // map work, whose rule no reviewer is asked of
    let own = OWN.replace("mechanism/tooling", "mechanism/map");
    let list = "## A. At task start\n\n1. one\n";
    put(&w.tree, "docs/process/approach-checklist.md", list);
    let built = "Built here: S3 - the same bound";
    let plan = "### S2 (it)\n\n**Small change.** One bound is mended.";
    put(
        &w.tree,
        OPEN,
        &format!("{own}\n{plan}\n\n{aims}\n\n{built}\n"),
    );
    put(&w.tree, WORK, &LARGE.repeat(20));
    handed(&hand_in_as(&w, "S2: the flow's work\n\nDecisions: none"));
    let closed = [CLOSED, "specs/closed/standalone-tasks/S3.md"];
    let tip = w.tip(STAGING);
    assert_eq!(files(&w, &tip), closed);
    git(&w.root, &["show", &format!("{tip}:{}", closed[1])])
}

// Would catch: a change to documents alone whose section says small change held at its hand-in for the lists it does not owe (S2009).
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
#[test]
fn a_change_to_documents_alone_is_handed_in_by_its_section_s_word() {
    let w = World::new("flow-standalone-documents");
    filed(&w);
    let list = "### S2 Questions: Review, told (docs/process/question-lists/reviews.md)\n\n2. **Tried before?**\n   - **Answer**: <what>\n";
    let aims = "**Aims.** (1) No complaint. (2) No amount. (3) `docs/a.md` shows the cause gone.";
    let section = format!("{OWN}\n**Small change.** One rule is said.\n\n{aims}\n\n{list}");
    put(&w.tree, OPEN, &section);
    put(&w.tree, "docs/a.md", "the rule\n");
    handed(&hand_in_as(&w, "S2: the flow's work\n\nDecisions: none"));
    assert_eq!(files(&w, &w.tip(STAGING)), [CLOSED]);
}

// Would catch: a ruling recorded on S2 while its builder writes its plan section stopping the hand-in, or either one lost.
#[test]
fn a_ruling_filed_on_a_task_being_worked_is_handed_in_with_its_plan() {
    let w = World::new("flow-standalone-ruled");
    filed(&w);
    let filing = w.root.parent().unwrap().join("filing");
    let row = serde_json::json!({"trigger": "ask:S2-stuck", "ruling": "continue"});
    let home = filing.join("specs/open/standalone-tasks");
    karo_records::features::rulings::append(&home, &row, &row.to_string()).unwrap();
    git(&filing, &["commit", "-qam", "arbiter: ask:S2-stuck"]);
    let ruled = git(&filing, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, ruled.trim()]);
    let plan = "### S2 (it)\n\n- **Approach**: the builder's own.\n";
    put(&w.tree, WORK, "the standalone task's work\n");
    put(&w.tree, OPEN, &format!("{OWN}\n{plan}"));
    handed(&hand_in_as(&w, "S2: the flow's work\n\nDecisions: none"));
    let tip = w.tip(STAGING);
    assert_eq!(files(&w, &tip), [CLOSED]);
    let closed = git(&w.root, &["show", &format!("{tip}:{CLOSED}")]);
    assert!(closed.contains(plan), "{closed}");
    let held = karo_records::features::rulings::in_file(CLOSED, &closed);
    assert_eq!(held, format!("{row}\n"), "{closed}");
}

// S2's hand-in from the pool tree with the message `msg`.
pub(super) fn hand_in_as(w: &World, msg: &str) -> Reply {
    let var = |name: &str| match name {
        "MSG" => msg.to_owned(),
        _ => String::new(),
    };
    karo_gate_land::hand_in_with(&["S2".to_owned(), KEY.to_owned()], &w.tree, &var)
}

// Ejected before its promotion, its file stands open again as it was filed, though the open folder had gone with it, and its repair names it.
#[test]
fn a_standalone_task_ejected_is_open_again() {
    let w = World::new("flow-standalone-eject");
    let (_, tip) = handed_in(&w);
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    // a ruling recorded on the finished task stays with it
    let row = serde_json::json!({"trigger": "ask:S2-red", "ruling": "continue"});
    let home = lane.join("specs/open/standalone-tasks");
    let at = karo_records::features::rulings::append(&home, &row, &row.to_string()).unwrap();
    assert_eq!(at, lane.join(CLOSED));
    git(&lane, &["commit", "-qam", "arbiter: ask:S2-red"]);
    let ruled = git(&lane, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, ruled.trim()]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: tip.clone(),
        feature: KEY.to_owned(),
        tasks: vec!["S2".to_owned()],
        snapshot: tip,
        batch: "check-1".to_owned(),
        why: "red".to_owned(),
        units: vec!["hooks-changed".to_owned()],
        ..Ejection::default()
    };
    eject(&lane, "2026-12-24T11:11:46Z", &e).unwrap();
    assert_eq!(files(&w, &w.tip(STAGING)), [OPEN]);
    let again = git(&w.root, &["show", &format!("{STAGING}:{OPEN}")]);
    let own = karo_records::features::rulings::above(&again);
    assert_eq!(own.trim(), OWN.trim());
    let held = karo_records::features::rulings::in_file(OPEN, &again);
    assert_eq!(held, format!("{row}\n"));
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open[0].tasks, ["S2"]);
}

const RECORD: &str = "specs/open/standalone-tasks/plan-review.json";

// `task`'s hand-in from the pool tree.
pub(super) fn hand_in(w: &World, task: &str) -> Reply {
    let msg = format!("{task}: the flow's work");
    let var = |name: &str| match name {
        "MSG" => msg.clone(),
        _ => String::new(),
    };
    karo_gate_land::hand_in_with(&[task.to_owned(), KEY.to_owned()], &w.tree, &var)
}

// `task`'s CLEAR, recorded in the pool tree by the verb a reviewer's `make plan-verdict` runs.
pub(super) fn cleared(w: &World, task: &str) {
    let plan = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
        let said = karo_gate_plan::plan::cli(&words, &w.tree);
        assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
        said.stdout
    };
    let sha = plan(&["section-sha", KEY, task]);
    let found = serde_json::json!([{"task": task, "rule": "none: the flow's own work", "searched": ["the flow"], "attempts": []}]);
    let verdict =
        serde_json::json!({"section_sha256": sha.trim(), "process_rule": found, "decisions": []})
            .to_string();
    put(&w.common, "verdict.json", &verdict);
    let at = w.common.join("verdict.json").display().to_string();
    plan(&["record-task", KEY, task, &at, "--as", "spec-fidelity"]);
}

// Catches S2's review looked for in a feature's record, or not asked at all: at review-tier `builder` its hand-in is refused while no CLEAR
// stands for its section, and taken with one in the record outside git, which no commit carries.
#[test]
fn a_standalone_task_s_hand_in_asks_its_own_plan_review() {
    let w = World::new("flow-standalone-review");
    let was = filed(&w);
    w.review_by_builder();
    put(&w.tree, WORK, "the flow's work\n");
    let section = "\n### S2 (the flow's own task)\n\n- **Approach**: the flow's work, reviewed.\n";
    put(&w.tree, OPEN, &format!("{OWN}{section}"));
    let refused = hand_in(&w, "S2");
    assert_ne!(refused.code, 0, "{}", refused.stdout);
    let said = format!("{}{}", refused.stdout, refused.stderr);
    // its own section is named, and no plan stage that the standalone tasks have not
    let own = said.contains("### S2 (the flow's own task)") && said.contains("make plan-delta");
    assert!(own && !said.contains("request.md"), "{said}");
    assert_eq!(w.tip(STAGING), was);
    cleared(&w, "S2");
    handed(&hand_in(&w, "S2"));
    let changed = w.changed(&w.tip(STAGING));
    assert!(!changed.iter().any(|p| p == RECORD), "{changed:?}");
    assert!(changed.iter().any(|p| p == CLOSED), "{changed:?}");
}

// Catches a hand-in stopped on the tasks' one record because another task's review reached `staging` first (S8, 2026-12-25, three times): S3
// is reviewed, handed in and closed while S2 is worked from the tip before it, and S2's hand-in meets no record of S3's: the verdicts of both stand outside git, the checked-in record as it was.
#[test]
fn a_standalone_task_is_handed_in_over_another_s_review() {
    const THIRD: &str = "specs/open/standalone-tasks/S3.md";
    let w = World::new("flow-standalone-records");
    let third = OWN.replace("id: S2", "id: S3");
    let was = filed_beside(&w, &[(THIRD, &third)]);
    w.review_by_builder();
    let pool = builder_pool::read_all(&w.common);
    for (task, file, text, work) in [
        ("S3", THIRD, &*third, "rust/third.txt"),
        ("S2", OPEN, OWN, WORK),
    ] {
        git(&w.tree, &["checkout", "-q", "--detach", &was]);
        let mut trees = pool.clone();
        for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
            t.tasks = vec![task.to_owned()];
        }
        builder_pool::write(&w.common, &trees).unwrap();
        put(&w.tree, work, "the flow's work\n");
        let section = format!("\n### {task} (the flow's own task)\n\n- **Approach**: {task}'s.\n");
        put(&w.tree, file, &format!("{text}{section}"));
        cleared(&w, task);
        handed(&hand_in(&w, task));
    }
    let home = w.root.join(RECORD);
    let got = karo_records::features::review_record::value(home.parent().unwrap()).unwrap();
    for task in ["S2", "S3"] {
        assert_eq!(got["tasks"][task]["verdict"], "CLEAR", "{got}");
    }
}

// Catches a landing that passes over a started standalone task, their home having no `tasks.md`: S3, started in the lane's tree, refuses T01's
// landing, whose delta touches the home, as another feature's started task would, and no more once S3 is started in another tree alone, though main lacks a commit of a file it is
// editing. S2's own landing goes, S3 beside it, its home's open tasks read from their files.
#[test]
fn a_started_standalone_task_holds_another_s_landing_that_touches_their_home() {
    // Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
    const HOME: &str = "specs/open/standalone-tasks";
    let w = World::new("flow-standalone-held");
    handed(&w.hand_in());
    let (_, tip) = handed_in(&w);
    // S3 filed onto `staging`
    let filing = w.root.parent().unwrap().join("filing");
    git(&filing, &["checkout", "-q", "--detach", &tip]);
    put(
        &filing,
        &format!("{HOME}/S3.md"),
        &OWN.replace("id: S2", "id: S3"),
    );
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "S3: filed"]);
    let filed = git(&filing, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &filed]);
    assert!(w.promote());
    let started = serde_json::json!({"feature": "standalone-tasks", "task": "S3"});
    let utc = "2026-12-24T10:00:00Z";
    let start = || {
        karo_records::features::marks::write(&w.common, &w.lane(), started.clone(), utc).unwrap();
    };
    start();
    let main = w.tip("origin/main");
    assert_ne!(w.land().code, 0);
    assert_eq!(w.tip("origin/main"), main);
    // S3 alone held it
    karo_records::features::marks::remove(&w.common, KEY, &["S3".to_owned()]);
    // started in another tree instead, its edit of the file S2's commit carries logged: what `develop` holds was handed in, so T01's goes
    karo_records::features::marks::write(&w.common, &filing, started.clone(), utc).unwrap();
    let at = git(&w.root, &["log", "-1", "--format=%ct", DEVELOP, "--", WORK]);
    let edited = karo_os::iso::utc(at.trim().parse().unwrap()).replace('Z', ".500Z");
    let edit = serde_json::json!({"ev": "PostToolUse", "cat": "edit", "task": "S3", "t": edited,
        "path": filing.join(WORK).to_string_lossy()});
    let log = "karo-events/standalone-tasks.jsonl";
    put(&w.common, log, &format!("{edit}\n"));
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert_ne!(w.tip("origin/main"), main);
    start();
    let own = w.land_as(KEY, "S2", HOME);
    assert_eq!(own.code, 0, "{}\n{}", own.stdout, own.stderr);
}

// Catches a make verb that reads its feature from the environment told of none for a standalone task, `F=` given or not: the real
// recipes are run, and what they hand on is what the lane answers.
#[test]
fn a_standalone_task_s_restart_and_stop_reach_the_lane_with_its_key() {
    let w = World::new("flow-standalone-verbs");
    let ours = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    karo_text::makefile::copy(&ours, &w.root);
    let gate = w.root.join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(gate.parent().unwrap()).unwrap();
    let script = "#!/bin/sh\nprintf '%s\\n' \"$2\" \"T=$T\" \"F=$F\" \"REASON=$REASON\" \"TASKS=$TASKS\" \"KIND=$KIND\"\n";
    karo_gate_core::write_executable(&gate, script);
    let verdict = serde_json::json!({"move": "restart-verdict", "task": "standalone S128", "verdict": "STOP", "why": "nothing moved"});
    crate::log::append(&w.common, "2026-12-25T19:11:08Z", "move", &verdict).unwrap();
    let answered = |verb: &str, of: &[&str]| {
        let mut make = std::process::Command::new("make");
        make.args([verb, "REASON=the bar was relaxed"])
            .args(of)
            .current_dir(&w.root);
        for inherited in ["MAKEFLAGS", "MFLAGS", "MAKELEVEL", "T", "F"] {
            make.env_remove(inherited);
        }
        let ran = make.output().unwrap();
        let handed = String::from_utf8(ran.stdout).unwrap();
        let env = |k: &str| match k {
            "ON" => Some("session".to_owned()),
            _ => handed
                .lines()
                .find_map(|l| l.strip_prefix(k)?.strip_prefix('='))
                .map(str::to_owned),
        };
        assert_eq!(handed.lines().next(), Some(verb));
        let args = [verb.to_owned()];
        crate::lane::cli(&args, &w.root, std::path::Path::new("/no/exe"), &env)
    };
    for of in [&["T=S128", "F=standalone"][..], &["T=S128"]] {
        // the review is found: what refuses is the tree, which this world never gave the task
        let r = answered("restart-override", of);
        assert_eq!(r.code, 1, "{}", r.stderr);
        assert!(r.stderr.contains("is no longer its task's"), "{}", r.stderr);
        let r = answered("run-stop", of);
        assert_eq!(r.code, 1, "{}", r.stderr);
        assert!(r.stderr.contains("standalone S128 not stopped"));
    }
    // a start by name hands on the tasks it names
    let r = answered("builders-start", &["TASKS=standalone S128", "KIND=all"]);
    assert!(r.stderr.contains("KIND=all"), "{}", r.stderr);
    // a feature's task keeps the feature given
    let r = answered("run-stop", &["T=T01", "F=900"]);
    assert!(r.stderr.contains("900 T01 not stopped"), "{}", r.stderr);
}

// A HAND-IN'S ROWS ARE ITS OWN: beside S2's plan review the log holds an open task's of another feature and one tied to no task. The
// hand-in carries S2's row alone. Where `staging` holds no ledger at the path the build looks at, as after a move of it, the hand-in
// goes through with no row and no mark, so the landing files the row.
// Catches a standalone hand-in that records every session's passes as its own.
#[test]
fn a_standalone_hand_in_carries_its_own_ledger_row_and_none_where_there_is_no_ledger() {
    let dir = karo_records::ledger::folder::DIR;
    let mark = karo_gate_land_base::MARK;
    for (tag, there) in [("flow-own-rows", true), ("flow-no-ledger", false)] {
        let w = World::new(tag);
        let log: String = [
            ("spec-fidelity", "MODE 4: PLAN REVIEW - feature standalone-tasks, task S2 (one)", "5 s"),
            ("spec-fidelity", "MODE 4: PLAN REVIEW - feature 900-flow, task T02 (two)", "6 s"),
            ("escalation-check", "Judge this draft", "7 s"),
        ]
        .map(|(check, subject, wall)| {
            let pass = serde_json::json!({"date": "2026-12-13", "check": check, "agent": wall, "subject": subject,
                "segment": 0, "wall": wall, "tokens": "1k in (0k cached) / 0.5k out"});
            format!("{pass}\n")
        })
        .concat();
        put(&w.common, "check-passes.jsonl", &log);
        filed(&w);
        if !there {
            let gone = w.root.parent().unwrap().join("filing");
            git(&gone, &["rm", "-rq", dir]);
            git(&gone, &["commit", "-qm", "the ledger moved"]);
            let at = git(&gone, &["rev-parse", "HEAD"]).trim().to_owned();
            git(&w.root, &["update-ref", STAGING, &at]);
            git(&w.tree, &["checkout", "-q", "--detach", &at]);
        }
        let tip = handed_in_at(&w);
        let rows = w.ledger_at(&tip);
        let body = git(&w.root, &["log", "-1", "--format=%B", &tip]);
        assert_eq!(rows.contains("task S2 (standalone S2"), there, "{rows}");
        assert_eq!(body.contains(mark), there, "{body}");
        let others = rows.contains("task T02") || rows.contains("Judge this");
        assert!(!others, "{rows}");
    }
}
