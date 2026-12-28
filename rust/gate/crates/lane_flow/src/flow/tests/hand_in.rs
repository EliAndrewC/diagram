// WHAT REFUSES OR STOPS A HAND-IN, AND WHAT MEETS IT ON `staging`: refused by its tick and answered, stopped in conflict and resumed, its
// lists written by its own tree's tool. What an accepted one carries is `accepted.rs`'s. Each case is a walk of some 130 git starts or
// more, so the questions one walk can answer are asked of one.

use l7r_gate_core::ci::fixtures::{git, plan_files, put, whole_plan};
use l7r_gate_plan::plan::folded::{FOLDED, LATE};
use l7r_gate_process_checks::checks::process_idents::WRITER;
use l7r_records::features::task_view::with_notes;
use l7r_records::gm_questions::{self, Level, New, Status};
use std::fmt::Write as _;
use std::path::Path;

use super::{handed, World, DEVELOP, FEATURE, SPEC, STAGING, WORK};

const OWN: &str = "---\nid: F900.T01\ntitle: the flow's first task\ntype: Lane\n---\n\nWhy.\n";

// `files` written over `staging`'s tip as one filing's commit there, which it gives back.
pub(super) fn filed(w: &World, files: &[(&str, &str)]) -> String {
    let filing = w.root.parent().unwrap().join("filing");
    if !filing.exists() {
        let at = filing.to_string_lossy().into_owned();
        let add = ["worktree", "add", "-q", "--detach", &at, STAGING];
        git(&w.root, &add);
    }
    for (path, text) in files {
        put(&filing, path, text);
    }
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "900: a filing"]);
    let tip = git(&filing, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &tip]);
    tip
}

// T01's file saying `own` on `staging`, and the pool tree at that commit.
fn t01_a_file(w: &World, own: &str) -> String {
    let open = format!("{SPEC}/tasks/F900.T01.md");
    let was = filed(w, &[(&open, own)]);
    git(&w.tree, &["checkout", "-q", "--detach", &was]);
    was
}

// A task that is a file of its own is handed in as a line's is: its file moved to `tasks/closed/` in the one commit, the lists as they
// stood, the box read as ticked there and once promoted.
#[test]
fn a_hand_in_of_a_task_that_is_a_file_moves_it_to_closed_in_its_one_commit() {
    let w = World::new("flow-hand-in-file");
    let lists = format!("{SPEC}/tasks.md");
    let (open, closed) = (
        format!("{SPEC}/tasks/F900.T01.md"),
        format!("{SPEC}/tasks/closed/F900.T01.md"),
    );
    let was = t01_a_file(&w, OWN);
    assert!(!w.ticked_at(&was, "T01"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    for path in [WORK, &open, &closed] {
        assert!(changed.iter().any(|c| c == path), "{path}: {changed:?}");
    }
    assert!(!changed.contains(&lists), "{changed:?}");
    assert!(w.ticked_at(&tip, "T01") && !w.ticked_at(&tip, "T02"));
    assert!(w.promote());
    assert!(w.ticked_at(&w.tip(DEVELOP), "T01"));
}

// Catches a plan review's verdict carried in a hand-in, where it would meet every other task's: it stands outside git, read from the
// coordinator's tree as from the builder's, and no commit on `staging` or `develop` holds a record.
#[test]
fn a_reviewed_task_s_hand_in_carries_no_verdict() {
    let w = World::new("flow-hand-in-verdict");
    w.review_t01();
    handed(&w.hand_in());
    assert!(w.promote());
    for tip in [w.tip(STAGING), w.tip(DEVELOP)] {
        let held = git(&w.root, &["ls-tree", "-r", "--name-only", &tip]);
        assert!(!held.contains("plan-review.json"), "{held}");
    }
    let record = l7r_records::features::review_record::value(&w.root.join(SPEC)).unwrap();
    assert_eq!(record["tasks"]["T01"]["verdict"], "CLEAR");
}

// A lock left on the task branch: the hand-in stands on `staging`, says that the branch does not keep it, and is promoted as any is.
#[test]
fn a_hand_in_its_task_branch_would_not_take_says_so_and_is_promoted() {
    let w = World::new("flow-hand-in-unkept");
    let branch = "refs/heads/task/900-T01";
    let lock = w.common.join(format!("{branch}.lock"));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let said = w.hand_in();
    handed(&said);
    let tip = w.tip(STAGING);
    let unkept = format!("builder-done: NOT kept at {branch}, staging alone holds it: ");
    assert!(said.stdout.contains(&unkept), "{}", said.stdout);
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), tip);
}

// A task a builder files in its tree with no form asked for is a file, which its hand-in carries: the feature's list is changed by the
// tick alone, and the task stands open once promoted. A question for the GM that escalation-check has not judged holds neither the filing
// nor the hand-in (S1530): it stands in the list outside git, and in an old row of the tree's record. Its field on the process rule it
// serves is carried with it (529 T01).
#[test]
fn a_task_filed_in_a_builder_s_tree_is_a_file_its_hand_in_carries() {
    let w = World::new("flow-hand-in-filing");
    let words = [FEATURE.to_owned()];
    let title = "a hook left for later";
    let asked = New {
        question: "which wall is his?",
        source: "a case",
        level: Level::Normal,
        about: "F900.T01",
        waits: "F900.T01",
    };
    gm_questions::ask(&w.common, &asked, "2026-12-25T00:00:00Z").unwrap();
    let old = "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"T01, his?\"}\n";
    put(&w.tree, &format!("{SPEC}/gm-review.jsonl"), old);
    // a filing runs `make quick`'s checks, which the world has no Makefile for
    put(&w.tree, "Makefile", "quick:\n\t@true\n");
    // one by hand that gives a title alone is told all it lacks at once, and leaves nothing for the hand-in
    let before = git(&w.tree, &["status", "--porcelain", "-uall"]);
    let bare = l7r_gate_task_add::task_add::cli(&words, &w.tree, title);
    let places = bare.stderr.matches("='<").count();
    assert!(bare.code == 2 && places > 4, "{}", bare.stderr);
    // and so does one that asks for the line of a list a task once was
    let line = [FEATURE, "--form", "line"].map(str::to_owned);
    let (line, _) = l7r_gate_task_add::task_add::cli_wrote(&line, &w.tree, title);
    let said = line.stderr.contains("FORM=line is no form");
    assert!(line.code == 2 && said, "{}", line.stderr);
    let after = git(&w.tree, &["status", "--porcelain", "-uall"]);
    assert_eq!(after, before);
    // a program's filing of tooling work has nobody to ask which process rule it serves, so its file says that is unsettled
    let tagged = format!("[kind: local/tooling] {title}");
    // nor the question lists, which a filing reads for its task's type
    let pages =
        ["hooks", "aim", "answering"].map(|p| format!("docs/process/question-lists/{p}.md"));
    for page in &pages {
        let own = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../..")
            .join(page);
        put(&w.tree, page, &std::fs::read_to_string(own).unwrap());
    }
    let (said, _) = l7r_gate_task_add::task_add::cli_wrote(&words, &w.tree, &tagged);
    for rel in pages.iter().map(String::as_str).chain(["Makefile"]) {
        std::fs::remove_file(w.tree.join(rel)).unwrap();
    }
    assert_eq!(said.code, 0, "{}", said.stderr);
    let id = said.stdout["task-add: ".len()..].split_once(' ').unwrap().0;
    let rel = format!("{SPEC}/tasks/F900.{id}.md");
    assert!(w.tree.join(&rel).is_file(), "{}", said.stdout);
    handed(&w.hand_in());
    assert!(w.promote());
    for tip in [w.tip(STAGING), w.tip(DEVELOP)] {
        let text = git(&w.root, &["show", &format!("{tip}:{rel}")]);
        assert!(text.contains(&format!("title: {title}\n")), "{text}");
        assert!(text.contains("\nrule: unsettled\n"), "{text}");
        let list = git(&w.root, &["show", &format!("{tip}:{SPEC}/tasks.md")]);
        assert!(!list.contains(title), "{list}");
        assert!(w.ticked_at(&tip, "T01") && !w.ticked_at(&tip, id));
    }
    let open = gm_questions::read(&w.common);
    assert_eq!(open[0].status, Status::Owed);
}

// The same with two notes folded into the task's file: the one its builder had goes with it to `tasks/closed/`, and the one filed late, once
// the builder had the tree, stands open as a file of its own, after the promotion too.
#[test]
fn a_late_note_in_a_task_s_file_is_a_file_of_its_own_after_the_hand_in() {
    let w = World::new("flow-hand-in-file-late");
    let had = format!("{FOLDED}a quote\n");
    let seen = with_notes(OWN, &had).unwrap();
    t01_a_file(&w, &seen);
    let late = with_notes(&seen, &format!("{had}{FOLDED}a slip{LATE}t01 held T01]\n"));
    filed(
        &w,
        &[(&format!("{SPEC}/tasks/F900.T01.md"), &late.unwrap())],
    );
    handed(&w.hand_in());
    assert!(w.promote());
    for tip in [w.tip(STAGING), w.tip(DEVELOP)] {
        assert!(w.ticked_at(&tip, "T01"));
        let at = |rel: &str| git(&w.root, &["show", &format!("{tip}:{SPEC}/tasks/{rel}")]);
        let closed = at("closed/F900.T01.md");
        let kept = closed.contains(had.trim_end()) && !closed.contains("a slip");
        assert!(kept, "{closed}");
        let own = at("F900.T01a.md");
        assert!(own.contains("title: a slip (folded into T01 late"), "{own}");
    }
}

// The verdicts of `plan`'s blocks and of its T01 section, each at the digest of its text, as `make plan-verdict` records them.
fn reviewed(plan: &str, verdict: &str) -> serde_json::Value {
    let mut blocks = serde_json::Map::new();
    for (key, text, _) in l7r_os::plan_text::blocks(plan) {
        let sha = l7r_base::sha256::hex(text.as_bytes());
        let entry = serde_json::json!({"verdict": verdict, "sha256": sha, "text": text, "reviewed": "2026-12-20"});
        blocks.insert(key, entry);
    }
    let section = l7r_os::plan_text::task_sections(plan)["T01"].clone();
    let sha = l7r_base::sha256::hex(section.as_bytes());
    let task = serde_json::json!({"verdict": verdict, "section_sha256": sha, "section_text": section, "reviewed": "2026-12-20"});
    serde_json::json!({"feature": "900-flow", "blocks": blocks, "tasks": {"T01": task}})
}

// T01's hand-in refused, `staging` still at `was`, until the process rule of `task` is judged, which it then is.
fn waits_for_rule(w: &World, task: &str, was: &str) {
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}", said.stdout);
    let why = format!("{task} changes our process, so its process rule is judged by `rule-check`");
    assert!(said.stderr.contains(&why), "{}", said.stderr);
    assert!(said.stderr.contains("make decide F=900 T=T01"));
    assert_eq!(w.tip(STAGING), was);
    w.rule_judged(SPEC, task);
}

// A hand-in whose task has no CLEAR plan review is refused by its tick, then answered. Refused, it leaves nothing committed, `staging` where
// it stood and the work back in the tree uncommitted, a touched ident's `refs.json` regenerated to the base's own text; the resume holds
// that text and never reads it as the work's change lost. The section, now CLEAR, says another filed task was built inside it (`Built
// here: T02 - ...`), and MSG says nothing of it: the one commit ticks both, T02's box saying where it was built and its stub gone, else T02
// would stand open until a session ticked it by hand.
// Would catch too: a reviewed task, or one built inside it, handed in with its process rule judged by nobody.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart.
#[test]
fn a_hand_in_refused_for_its_plan_review_is_answered_and_ticks_what_its_section_built() {
    let w = World::new("flow-hand-in-refused");
    let refs = "docs/process/FLOW_RULE/refs.json";
    put(&w.root, "docs/process/FLOW_RULE/CLAUDE.md", "the summary\n");
    put(&w.root, "docs/process/FLOW_RULE/why.md", "Why.\n");
    put(&w.root, "docs/named.md", "under FLOW_RULE\n");
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["FLOW_RULE"])
        .unwrap();
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ident"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let base = std::fs::read_to_string(w.root.join(refs)).unwrap();
    let was = w.tip(STAGING);
    w.review_by_builder();
    // ten code lines: a smaller change owes no Approach items (S1839), so its hand-in would not ask that T02 be named
    put(&w.tree, "notes/more.txt", &"the flow's work\n".repeat(10));
    // the work touches the naming file and carries the refs.json out of date
    put(&w.tree, "docs/named.md", "under FLOW_RULE, again\n");
    put(&w.tree, refs, &base.replace("named.md", "stale.md"));
    let list = "## A. At task start\n\n1. one\n";
    put(&w.tree, "docs/process/approach-checklist.md", list);
    let stub = l7r_gate_plan::plan::template::stubs("T02")[1].clone();
    let plan = format!("# Plan - feature 900, the flow test's feature\n\n### T01 the flow's first task\n\nBuilt here: T02 - the same work, which it absorbed\n\n### T01 Approach (checklist part A)\n\n1. **one** answered\n\n{stub}");
    plan_files(&w.tree.join(SPEC), &plan);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let by_tick = "hand-in: refused by the tick - nothing committed";
    assert!(said.stderr.contains(by_tick), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    let status = git(&w.tree, &["status", "--porcelain"]);
    assert!(status.contains("notes/"), "{status}");
    assert!(w
        .tree
        .join(l7r_gate_core::ci::fixtures::task_file(SPEC, "T01"))
        .is_file());
    assert_eq!(std::fs::read_to_string(w.tree.join(refs)).unwrap(), base);
    // a refused hand-in logs no line of the usage log
    let usage = || std::fs::read_to_string(w.common.join("l7r-events/usage/usage.jsonl"));
    assert!(usage().is_err());
    // the review recorded, but the host's Approach names no T02: refused still, for T02 alone
    l7r_records::features::testkit::review(
        &w.tree.join(SPEC),
        reviewed(&whole_plan(&w.tree.join(SPEC)), "CLEAR").to_string(),
    );
    // its plan CLEAR, it waits for its process rule
    waits_for_rule(&w, "T01", &was);
    let unnamed = w.hand_in();
    assert_eq!(unnamed.code, 2, "{}\n{}", unnamed.stdout, unnamed.stderr);
    let why = "T02 is built inside T01's section, whose Approach block does not name T02";
    assert!(unnamed.stderr.contains(why), "{}", unnamed.stderr);
    // answered: it names T02, and is reviewed again
    let plan = plan.replace("**one** answered", "**one** answered, for T02 too");
    plan_files(&w.tree.join(SPEC), &plan);
    l7r_records::features::testkit::review(
        &w.tree.join(SPEC),
        reviewed(&whole_plan(&w.tree.join(SPEC)), "CLEAR").to_string(),
    );
    // the record written anew above holds no verdict on a rule
    w.rule_judged(SPEC, "T01");
    // T02's process rule is asked for by its host's `make decide`, which prints it
    waits_for_rule(&w, "T02", &was);
    handed(&w.hand_in());
    // its own line, unknown where no home is set, the hand-in standing all the same
    let line: serde_json::Value = serde_json::from_str(usage().unwrap().trim()).unwrap();
    assert_eq!(line["tasks"], serde_json::json!(["T01"]));
    assert_eq!(line["percent"], "unknown");
    let tip = w.tip(STAGING);
    let changed = w.changed(&tip);
    assert!(changed.contains(&"docs/named.md".to_owned()), "{changed:?}");
    let held = git(&w.root, &["show", &format!("{tip}:{refs}")]);
    assert_eq!(held, base.trim_end());
    for task in ["T01", "T02"] {
        assert!(w.ticked_at(&tip, task), "{}", w.tasks_at(&tip));
    }
    assert!(w.tasks_at(&tip).contains(" built inside T01"));
    let body = git(&w.root, &["log", "-1", "--format=%B", &tip]);
    let says = "Built here: T02 - as T01's plan section says\n";
    assert!(body.contains(says), "{body}");
}

// The hand-in stops in conflict, and its builder's round 2 of the plan review is recorded while it stands (`make plan-verdict`), before the
// next `make builder-done`. Its CLEAR is what the tick reads, and another task's verdict stands beside it. The work also moves a module into
// another crate, its paths alone changed, while `staging` deletes it at the old path: the builder keeps the deletion, and the moved copy
// left out is not read as the work's own file dropped.
#[test]
fn a_hand_in_stopped_in_conflict_goes_on_by_what_its_builder_left_in_the_tree() {
    let w = World::new("flow-hand-in-conflict");
    w.review_by_builder();
    let (old, new) = ("rust/a/src/q/kept.rs", "rust/b/src/q/kept.rs");
    let rest: String = (0..20).fold(String::new(), |mut folded, n| {
        let _ = writeln!(folded, "// Line {n}.");
        folded
    });
    let text = |krate: &str| {
        format!("{rest}// The module the split moves.\npub fn kept(line: &str) -> bool {{\n    {krate}::brief::mechanism(line)\n}}\n")
    };
    let on_staging = |subject: &str| {
        git(&w.root, &["add", "-A"]);
        git(&w.root, &["commit", "-qm", subject]);
        git(&w.root, &["update-ref", STAGING, "HEAD"]);
    };
    // the module both start from, then another task's code on staging meanwhile
    put(&w.root, old, &text("crate"));
    on_staging("the module");
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    put(&w.root, "a.txt", "theirs\n");
    git(&w.root, &["rm", "-q", "--", old]);
    on_staging("another's, the module retired");
    let plan = "# Plan - feature 900, the flow test's feature\n\n## T01 the flow's first task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered\n";
    put(&w.tree, &format!("{SPEC}/plan.md"), plan);
    put(&w.tree, "a.txt", "mine\n");
    git(&w.tree, &["rm", "-q", "--", old]);
    put(&w.tree, new, &text("l7r_lane"));
    let mut round = reviewed(plan, "BLOCKED");
    round["tasks"]["T02"] = serde_json::json!({"verdict": "CLEAR", "reviewed": "2026-12-20"});
    l7r_records::features::testkit::review(&w.tree.join(SPEC), round.to_string());
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stderr.contains(new), "{}", said.stderr);
    let status = git(&w.tree, &["status", "--porcelain"]);
    assert!(status.contains("a.txt"), "{status}");
    // round 2, written over the record as it stands
    l7r_records::features::review_record::store(&w.tree.join(SPEC), &round, &{
        let mut now = reviewed(plan, "CLEAR");
        now["tasks"]["T02"] = round["tasks"]["T02"].clone();
        now
    })
    .unwrap();
    w.rule_judged(SPEC, "T01");
    put(&w.tree, "a.txt", "theirs\nmine\n");
    git(&w.tree, &["add", "--", "a.txt"]);
    git(&w.tree, &["rm", "-q", "--", new]);
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    assert!(w.ticked_at(&tip, "T01"), "{}", w.tasks_at(&tip));
    let record = l7r_records::features::review_record::text(&w.root.join(SPEC)).unwrap();
    let both = record.contains("\"T02\"") && !record.contains("BLOCKED");
    assert!(both, "{record}");
    let kept = ["ls-tree", "-r", "--name-only", &tip, "--", old, new];
    assert_eq!(git(&w.root, &kept), "");
}

// `staging` holding FLOW_RULE and an older test stating no rule, the gate's tools `tool` there; the pool tree brought to it.
fn with_rule(tag: &str, tool: &str) -> World {
    let w = World::new(tag);
    let own = "docs/process/FLOW_RULE";
    let card = "the summary\n\n- `bites`: it bites.\n";
    put(&w.root, &format!("{own}/CLAUDE.md"), card);
    put(&w.root, &format!("{own}/why.md"), "Why.\n");
    put(&w.root, &format!("{own}/ident.json"), "{}\n");
    put(&w.root, STATED, OLDER);
    l7r_gate_core::write_executable(&w.root.join(super::TOOL), tool);
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["FLOW_RULE"])
        .unwrap();
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ident and its tool"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    w
}

const STATED: &str = "rust/a/src/q/tests.rs";
const OLDER: &str = "#[test]\nfn an_older_case() {}\n";

// A hand-in whose work changes the lists' writer (a source WRITER names) has its idents' `refs.json` written by its own tree's build,
// and its commit carries them as that build wrote them: the hand-in's older writer would put back what the work changed. Its swap
// is lost to a filing that build's run lets in, and the carry asks for the lists no second time: built and scanned again at each carry,
// they would take so long that `staging` moved again under it. T02's hand-in keeps its commit on its task branch meanwhile, and T01's,
// which read that branch at its start, leaves it there: deleted by name alone, T02's work would be lost and done again.
#[test]
fn a_hand_in_that_changes_the_lists_writer_has_its_own_tree_write_them_once() {
    let refs = "docs/process/FLOW_RULE/refs.json";
    let branch = "refs/heads/task/900-T02";
    // the tool, asked for the lists, says so and writes them; T02's hand-in and a filing land by then
    let tool = format!(
        "#!/bin/sh\n[ \"$3\" = --refresh-work ] || exit 0\ncd \"$5\"\necho asked >> \"$(git rev-parse --git-common-dir)/asked\"\ngit update-ref {branch} refs/l7r/test/half\ngit update-ref {STAGING} refs/l7r/test/filing\necho '{{\"by\": \"the own build\"}}' > '{refs}'\necho 'check-process-idents: written: {refs}'\n"
    );
    let w = with_rule("flow-hand-in-own-writer", &tool);
    let was = w.tip(STAGING);
    git(&w.root, &["update-ref", branch, &was]);
    let msg = "900 T02: its build half";
    let half = ["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", msg];
    let half = git(&w.root, &half);
    git(&w.root, &["update-ref", "refs/l7r/test/half", &half]);
    put(&w.root, "specs/open/features/900-filed.md", "a filing\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "a filing"]);
    let filing = git(&w.root, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", "refs/l7r/test/filing", &filing]);
    git(&w.root, &["reset", "-q", "--hard", &was]);
    put(&w.tree, WRITER[0], "fn writes_otherwise() {}\n");
    let said = w.hand_in();
    handed(&said);
    let carried = "(carried onto its new tip 1 time(s) after a lost swap)";
    assert!(said.stdout.contains(carried), "{}", said.stdout);
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), filing);
    let asked = std::fs::read_to_string(w.common.join("asked")).unwrap();
    assert_eq!(asked, "asked\n");
    let changed = w.changed(&tip);
    assert!(changed.contains(&refs.to_owned()), "{changed:?}");
    let held = git(&w.root, &["show", &format!("{tip}:{refs}")]);
    assert_eq!(held, "{\"by\": \"the own build\"}");
    assert_eq!(w.tip(branch), half);
}

// A hand-in whose rekey of the claims index fails goes onto `staging` and says so, naming what the rekey could not read (S1520).
#[test]
fn a_hand_in_whose_rekey_fails_goes_on_and_says_it() {
    let w = World::new("flow-hand-in-rekey");
    put(&w.root, "docs/generated/claims-index.json", "no object\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "an index no tool reads"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    put(&w.tree, "rust/hamlet/src/a.rs", "fn a() {}\n");
    let said = w.hand_in();
    handed(&said);
    for part in ["`claims rekey` FAILED (exit 1)", "JSONDecodeError"] {
        assert!(said.stdout.contains(part), "{}", said.stdout);
    }
}

// A task ticked on `staging` while this tree was held comes back by no road: its unfilled stub, which the tree's own roll-over had moved
// into a new part of the plan, is in neither the open plan nor the archive. A part is not taken whole because its file is new.
#[test]
fn a_hand_in_whose_tree_rolled_the_plan_over_brings_back_no_ticked_task_s_stub() {
    use l7r_records::features::archive::plan_parts::{END, MARK};
    let w = World::new("flow-hand-in-stub-back");
    let stub = l7r_gate_plan::plan::template::stubs("T02")[1].clone();
    let plan = format!("{SPEC}/plan.md");
    let head = "# Plan - feature 900, the flow test's feature\n\n## Task sections\n\n";
    let other = w.root.parent().unwrap().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    let staged = |subject: &str| {
        git(&other, &["add", "-A"]);
        git(&other, &["commit", "-qm", subject]);
        let sha = git(&other, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
    };
    put(&other, &plan, &format!("{head}{stub}"));
    staged("900 T02 filed");
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    // T02 built and ticked on `staging`: its file moved to `closed/` and its filled section archived
    l7r_gate_core::ci::fixtures::tick(&other, SPEC, &["T02"]);
    put(&other, &plan, head);
    let built = "# Plan, done\n\n### T02 (the fix)\n\nBuilt.\n";
    put(&other, &format!("{SPEC}/plan-done.md"), built);
    staged("900 T02 built and ticked");
    // T01's tree, at the older tip, rolled the plan over
    let listed = format!("{head}{MARK}\n- `plan/01-t02.md`\n{END}\n");
    put(&w.tree, &plan, &listed);
    let part = format!("{SPEC}/plan/01-t02.md");
    put(&w.tree, &part, &format!("<!-- Part 1 -->\n\n{stub}"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let held = git(
        &w.root,
        &[
            "grep",
            "-h",
            "### T02",
            &tip,
            "--",
            "specs/closed/features/900-flow",
        ],
    );
    assert_eq!(held, "### T02 (the fix)");
    assert!(!w.changed(&tip).contains(&part));
}

// A FLOW TEST'S HAND-IN RUNS ITS WORLD'S TOOLS ALONE, WHATEVER TREE ITS PROCESS NAMES. The plain hand-in's promotion is run again in a process whose
// `L7R_GATE_TREE` names a tree whose launcher says it was called, as a test binary run by hand from a gate's shell has it. Under a real
// tree that launcher would build the tool, and go on in the deleted world, holding a compiler token, after its test had ended.
#[test]
fn a_hand_in_runs_its_world_s_tools_whatever_tree_the_process_names() {
    let dir = l7r_os::tempdir::TempDir::new("flow-hand-in-tools");
    let called = dir.join("called");
    std::fs::create_dir_all(dir.join("scripts/gates")).unwrap();
    let says = format!("#!/bin/sh\necho \"$*\" >> '{}'\n", called.display());
    l7r_gate_core::write_executable(&dir.join(super::TOOL), &says);
    let case = "flow::tests::promotion::a_promotion_adds_no_change_of_its_own_outlives_validation_s_stop_and_passes_the_wait_on";
    let ran = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", case])
        .env("L7R_GATE_TREE", dir.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(said.contains("1 passed"), "{said}");
    let asked = std::fs::read_to_string(&called).unwrap_or_default();
    assert_eq!(asked, "");
}

// The half's commit kept under the name its task had before a move, its handout having built on it: the hand-in, under the name the
// task has now, takes that ref away. Left standing, the next handout would apply the half's work a second time.
#[test]
fn a_half_kept_under_its_task_s_old_name_is_superseded_by_the_hand_in() {
    let w = World::new("flow-halves-moved");
    let clone = l7r_lane_facts::knobs::clone_of(&w.common);
    put(
        &clone,
        "specs/task-map.tsv",
        "900 T05\t900 T01\t2026-12-25\n",
    );
    let made = ["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", "the half"];
    let half = git(&w.root, &made);
    let old = "refs/l7r/done/900-T05";
    git(&w.root, &["update-ref", old, &half]);
    let on = serde_json::json!({"utc": "2026-12-25T18:01:00Z", "event": "builds-on", "tree": w.tree, "detail": "900 T01", "commit": half});
    l7r_gate_task_tree::builder_tree::log_in(&w.common, &on);
    handed(&w.hand_in());
    let refs = l7r_lane::task_refs::read(&w.root).unwrap();
    let kept: Vec<&str> = refs.iter().map(|r| r.refname.as_str()).collect();
    assert!(!kept.is_empty() && !kept.contains(&old), "{kept:?}");
}

// T01's work is also the whole of another feature's task, whose plan section is its unfilled stub: `ALSO=` of it is refused at once, and
// what the refusal names closes it: withdrawn in T01's own tree, its box goes onto `staging` in the hand-in's one commit (526 T18, 511 T87).
#[test]
fn another_feature_s_task_built_here_is_withdrawn_in_the_hand_in_s_commit() {
    let w = World::new("flow-also-elsewhere");
    let other = "specs/open/features/901-y";
    let plan = l7r_gate_plan::plan::template::stubs("T07")[1].clone();
    l7r_gate_core::ci::fixtures::tasks(&w.root, other, &["T07 the same fault", "T08 another"]);
    plan_files(&w.root.join(other), format!("# Plan\n\n{plan}"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "another feature"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    // T07 alone was briefed at review tier `builder`, so T01's own section is not asked
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let lines = std::fs::read_to_string(&log).unwrap_or_default();
    let brief = serde_json::json!({"utc": "2026-12-25T00:00:00Z", "event": "brief", "detail": "901 T07", "tier": "builder"});
    std::fs::write(&log, format!("{lines}{brief}\n")).unwrap();
    let was = w.tip(STAGING);
    put(&w.tree, super::WORK, "the flow's work\n");
    let args = ["T01".to_owned(), super::FEATURE.to_owned()];
    let var = |name: &str| match name {
        "MSG" => super::MSG.to_owned(),
        "ALSO" => "901:T07".to_owned(),
        _ => String::new(),
    };
    let said = l7r_gate_land::hand_in_with(&args, &w.tree, &var);
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let way = "make task-withdraw F=901 T=T07 WHY=\"built in full by 900 T01\"";
    assert!(said.stderr.contains(way), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    let args = ["901".to_owned(), "T07".to_owned()];
    let closed = l7r_gate_task_add::task_withdraw::cli(&args, &w.tree, "built in full by 900 T01");
    assert_eq!(closed.code, 0, "{}\n{}", closed.stdout, closed.stderr);
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let all = l7r_records::features::tasks::all_text_at(&w.root, &tip, "901");
    let ticked = |t: &str| l7r_records::features::tasks::archived(&all, t);
    assert!(ticked("T07") && !ticked("T08"), "{all}");
    assert!(w.ticked_at(&tip, "T01"));
}

// T01's work is also the whole of a standalone task, named by its bare id: `ALSO=S5` ticks it in the hand-in's one commit, as
// `ALSO=standalone:S5` does. It would catch the id read as a task of T01's own feature, whose tick is refused (503 T72 with S1383).
#[test]
fn a_standalone_task_built_here_is_named_by_its_bare_id() {
    const FILED: &str = "specs/open/standalone-tasks/S5.md";
    for (tag, also) in [("bare", "S5"), ("keyed", "standalone:S5")] {
        let w = World::new(&format!("flow-also-standalone-{tag}"));
        let own = super::standalone::OWN.replace("id: S2", "id: S5");
        put(&w.root, FILED, &own);
        git(&w.root, &["add", "-A"]);
        git(&w.root, &["commit", "-qm", "S5: filed"]);
        git(&w.root, &["update-ref", STAGING, "HEAD"]);
        git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
        put(&w.tree, super::WORK, "the flow's work\n");
        let args = ["T01".to_owned(), super::FEATURE.to_owned()];
        let var = |name: &str| match name {
            "MSG" => super::MSG.to_owned(),
            "ALSO" => also.to_owned(),
            _ => String::new(),
        };
        handed(&l7r_gate_land::hand_in_with(&args, &w.tree, &var));
        let tip = w.tip(STAGING);
        assert!(w.ticked_at(&tip, "T01"), "{tag}");
        let files = super::standalone::files(&w, &tip);
        assert_eq!(files, ["specs/closed/standalone-tasks/S5.md"], "{tag}");
    }
}

// A measurement's hand-in takes in a second one that its record answers (494 T12 with T13): the host's section holds a filing checklist,
// so no plan review will ever rule on it, and the second task was handed out to nobody, so it has no start. Both ways of naming it tick it
// in the one commit: a `Built here:` line in the host's section, its own section still its stub, and `ALSO=` with a checklist of its own.
// The feature with no plan review recorded at all is handed in the same way: its first task owes none (527 T16's was refused).
#[test]
fn a_measurement_takes_in_another_by_its_section_s_line_or_by_also() {
    let checklist = |t: &str| {
        format!("### {t} Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n\n")
    };
    let host = format!("# Plan\n\n### T01 (the count)\n\n{}", checklist("T01"));
    let stub = l7r_gate_plan::plan::template::stubs("T02")[1].clone();
    let line = "Built here: T02 - the same record answers it";
    let own = format!("### T02 (the count after)\n\n{}", checklist("T02"));
    for (tag, plan, also, recorded) in [
        (
            "flow-count-line",
            format!("{host}{line}\n\n{stub}"),
            "",
            true,
        ),
        ("flow-count-also", format!("{host}{own}"), "T02", true),
        ("flow-count-first", format!("{host}{own}"), "T02", false),
    ] {
        let w = World::new(tag);
        w.review_by_builder();
        put(
            &w.tree,
            "docs/records/measurements/2026-12-25/count/results.md",
            "the figures\n",
        );
        plan_files(&w.tree.join(SPEC), &plan);
        // the feature's review was held, of a section since archived: it says nothing of these two
        let held = serde_json::json!({"feature": "900-flow", "tasks": {}, "blocks": {"T09": {"verdict": "CLEAR", "sha256": "0"}}});
        if recorded {
            l7r_records::features::testkit::review(&w.tree.join(SPEC), held.to_string());
        }
        let args = ["T01".to_owned(), super::FEATURE.to_owned()];
        let var = |name: &str| match name {
            "MSG" => super::MSG.to_owned(),
            "ALSO" => also.to_owned(),
            _ => String::new(),
        };
        handed(&l7r_gate_land::hand_in_with(&args, &w.tree, &var));
        let tip = w.tip(STAGING);
        for task in ["T01", "T02"] {
            assert!(w.ticked_at(&tip, task), "{tag}: {}", w.tasks_at(&tip));
        }
    }
}

// Two tasks each add an entry to a decision's full history: the second's tree was handed out before the first's hand-in rolled it over.
// Would catch an entry lost, one kept twice, or a hand-in stopped in conflict by the other's roll-over.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn a_hand_in_whose_base_rolled_a_decision_s_history_over_keeps_every_entry_once() {
    const HISTORY: &str = "docs/process/A_B/history.md";
    const PART: &str = "docs/process/A_B/history/01.md";
    let w = World::new("flow-hand-in-history");
    let entry = |n: usize| format!("## Entry {n}\n\n- **Taken**: {}\n", "x".repeat(3_000));
    let entries = |ns: &[usize]| ns.iter().map(|n| entry(*n)).collect::<Vec<_>>().join("\n");
    let base = filed(&w, &[(HISTORY, &entries(&[1, 2, 3, 4, 5, 6]))]);
    git(&w.tree, &["checkout", "-q", "--detach", &base]);
    // the other task's entry carried the history past the bar, and its writer rolled it over
    let rolled = [
        (PART, entries(&[1, 2, 3, 4])),
        (HISTORY, entries(&[5, 6, 7])),
    ];
    filed(&w, &rolled.each_ref().map(|(p, t)| (*p, t.as_str())));
    put(&w.tree, HISTORY, &entries(&[1, 2, 3, 4, 5, 6, 8]));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let show = |p: &str| git(&w.root, &["show", &format!("{tip}:{p}")]);
    let whole = format!("{}\n{}", show(PART), show(HISTORY));
    for n in 1..=8 {
        assert_eq!(whole.matches(&format!("## Entry {n}\n")).count(), 1, "{n}");
    }
}
