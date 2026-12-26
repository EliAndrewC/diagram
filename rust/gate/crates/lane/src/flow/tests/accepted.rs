// ONE HAND-IN CARRYING ALL AN ACCEPTED ONE CAN, THEN ITS LANDING. A builder's hand-in puts ONE commit on `staging` holding its work, its box
// ticked and the tick's archive move (`hand_in/own_tick.rs` of the hand-in crate), so that the tick is never apart from the work it
// records. Beside them that commit carries every record its work moves - the idents' lists, the make-targets page, its plan review's
// ledger row - so that the landing moves main to `develop`'s snapshot and writes nothing of its own. A hand-in is some 130 git starts, so
// these are asked of one walk, each question in a function of its own name.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_text::builder_pool::{self, Tree};

use super::{handed, World, DEVELOP, FEATURE, SPEC, SPEC_MD, STAGING, WORK};

// The other feature the repair spans.
const OTHER: &str = "specs/open/features/901-flow";
const OTHER_TASKS: &str = "# Tasks - feature 901\n\n## Tasks\n\n- [ ] T03 [kind: mechanism/tooling] the other feature's task\n      research: rendering\n- [ ] T04 [kind: mechanism/tooling] left open\n      research: rendering\n";
// A `tasks/` part on `staging` that the work removes.
const PART: &str = "specs/open/features/900-flow/tasks/02-t09.md";
// The make-targets page the push's `make-docs` check compares with the Makefile.
const PAGE: &str = "docs/generated/make-targets.html";
// The ident the hand-in adds, and the `refs.json` `check process-idents` compares.
const ADDED: &str = "docs/process/FLOW_RULE";
const IDENT: &str = r#"{"label": "CONVENTION", "summary": "the summary", "triggers": [{"kind": "event", "case": "the first case that arises"}], "enforcement": [{"kind": "tool", "what": "make quick"}], "self_assessment": [{"kind": "tool", "what": "make quick"}]}"#;
// An ident on `staging` whose history names NEW_RULE, which has no `refs.json` yet.
const NAMING: &str = "docs/process/HELD_RULE";
// A generated list whose `specs/` entries the work takes out as `staging` has already.
const LIST: &str = "docs/process/LIST_RULE/refs.json";

fn list(files: &[&str]) -> String {
    let each: Vec<String> = files
        .iter()
        .map(|f| format!("    {{\n      \"file\": \"{f}\"\n    }}"))
        .collect();
    format!("{{\n  \"rules\": [\n{}\n  ]\n}}\n", each.join(",\n"))
}

// `staging`'s own list by the time the work comes: its `specs/` entries gone, others added.
fn list_now() -> String {
    list(&["0", "00", "000", "a", "b", "c", "d"])
}

fn on_staging(w: &World, subject: &str) {
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", subject]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
}

// What stands on `staging` before the work, the pool tree brought to it; then what `staging` gains while the tree is held.
fn before(w: &World) {
    put(&w.root, PART, "- [ ] T09 a stale copy\n");
    put(&w.root, &format!("{OTHER}/tasks.md"), OTHER_TASKS);
    put(
        &w.root,
        &format!("{OTHER}/plan.md"),
        "# Plan - feature 901\n",
    );
    put(&w.root, &format!("{OTHER}/spec.md"), SPEC_MD);
    put(&w.root, &format!("{NAMING}/CLAUDE.md"), "the summary\n");
    put(&w.root, &format!("{NAMING}/why.md"), "Why.\n");
    put(&w.root, &format!("{NAMING}/history.md"), "## Of NEW_RULE\n");
    put(&w.root, "docs/process/NEW_RULE/CLAUDE.md", "the new\n");
    put(&w.root, "docs/process/NEW_RULE/why.md", "Why.\n");
    l7r_gate_process_checks::checks::process_idents::regenerate_refs(&w.root, &["HELD_RULE"])
        .unwrap();
    put(
        &w.root,
        LIST,
        &list(&["a", "b", "c", "d", "specs/1", "specs/2"]),
    );
    on_staging(w, "as it stood");
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    put(&w.root, LIST, &list_now());
    on_staging(w, "the list moved on");
}

// The work in the pool tree: one file, the Makefile, an ident whole, as the hand-in asks of one the work adds, with a note naming it, the
// first note naming NEW_RULE, the list's `specs/` entries out, and the part removed.
fn work(w: &World) {
    put(&w.tree, WORK, "the flow's work\n");
    let page = "flow:   ## [tests] the flow's target\n\techo flow\n";
    put(&w.tree, "Makefile", page);
    for (file, text) in [
        ("CLAUDE.md", "the summary\n\nThe rule.\n"),
        ("why.md", "Why.\n"),
        ("ident.json", IDENT),
        (
            "history.md",
            "## A choice (2026-12-08, 900 T01)\n\n- **Taken**: the choice.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n",
        ),
        (
            "measurements/results/2026-12-09T08-13-54Z/counts.tsv",
            "blocked\t3\n",
        ),
    ] {
        put(&w.tree, &format!("{ADDED}/{file}"), text);
    }
    put(&w.tree, "notes/rule.md", "the work under FLOW_RULE\n");
    put(&w.tree, "docs/named.md", "under NEW_RULE\n");
    put(&w.tree, LIST, &list(&["a", "b", "c", "d"]));
    git(&w.tree, &["rm", "-q", PART]);
}

// The pool past the builder count: T01's tree, more at work than any count recorded (a command reads its own directory's, here this
// repository's), and last a free one, clean, at `staging`'s tip, which is returned.
fn full_pool(w: &World) -> std::path::PathBuf {
    let beside = |name: &str| w.root.parent().unwrap().join(name);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.tasks = vec!["T01".to_owned(), "901:T03".to_owned()];
    }
    for n in 10..60 {
        let tree = beside(&format!("flow-at-work-{n}"));
        std::fs::create_dir_all(&tree).unwrap();
        trees.push(Tree {
            tree,
            feature: FEATURE.to_owned(),
            tasks: vec![format!("T{n}")],
            since: String::new(),
        });
    }
    let spare = beside("flow-spare-494-t61");
    let at = spare.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    trees.push(Tree {
        tree: spare.clone(),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    spare
}

// `make builder-done T=T01,901:T03 F=900`, its home holding its builder's transcript.
fn hand_in(w: &World) -> Reply {
    let home = w.common.join("home");
    let row = |kind: &str, message: serde_json::Value| {
        serde_json::json!({"type": kind, "timestamp": "2026-12-19T10:00:00Z", "message": message})
            .to_string()
    };
    let brief = "BUILDER-BRIEF 900 T01,901:T03 KIND=fix JOBS=1 TREE=/t";
    let usage = serde_json::json!({"input_tokens": 2, "output_tokens": 3});
    let turn = serde_json::json!({"id": "m", "model": "opus", "content": [], "usage": usage});
    let said = [
        row("user", serde_json::json!({"content": brief})),
        row("assistant", turn),
    ];
    put(&home, ".claude/projects/-diagram/s.jsonl", &said.join("\n"));
    let var = |n: &str| match n {
        "MSG" => "900 T01, 901 T03: the repair\n\nDecisions: none".to_owned(),
        "GUARD" => "the flow's target added to the Makefile".to_owned(),
        "HOME" => home.display().to_string(),
        _ => String::new(),
    };
    let args = ["T01,901:T03".to_owned(), FEATURE.to_owned()];
    l7r_gate_land::hand_in_with(&args, &w.tree, &var)
}

// The hand-in made while another git process holds `staging`'s lock, which is let go some while after the hand-in's own commit stands,
// past git's default wait of 0.1 s; beside its reply, `staging`'s tip as the lock was let go.
fn past_a_held_lock(w: &World) -> (Reply, String) {
    let lock = w.common.join("refs/heads/staging.lock");
    std::fs::write(&lock, "").unwrap();
    std::thread::scope(|s| {
        let holder = s.spawn(|| {
            let began = std::time::Instant::now();
            let pause = std::time::Duration::from_millis(20);
            // the tree's own HEAD, a commit's name while it stands detached: read from its file, no git started a look
            let head = l7r_text::layout::own_git_dir(&w.tree).join("HEAD");
            let was = std::fs::read_to_string(&head).unwrap();
            let base = w.tip(STAGING);
            let made = || {
                let now = std::fs::read_to_string(&head).unwrap_or_default();
                now != was && now.trim() != base && w.ticked_at(now.trim(), "T01")
            };
            while !made() && began.elapsed().as_secs() < 60 {
                std::thread::sleep(pause);
            }
            std::thread::sleep(pause * 10);
            let at = w.tip(STAGING);
            std::fs::remove_file(&lock).unwrap();
            at
        });
        (hand_in(w), holder.join().unwrap())
    })
}

#[test]
fn a_hand_in_puts_all_it_carries_on_staging_in_one_commit_and_its_landing_adds_nothing() {
    let w = World::new("flow-accepted");
    before(&w);
    work(&w);
    w.review_t01();
    let spare = full_pool(&w);
    let was = w.tip(STAGING);
    assert!(!w.ticked_at(&was, "T01"));
    let (said, unmoved) = past_a_held_lock(&w);
    handed(&said);
    // the move waited for the lock, and the one commit's parent is the tip the hand-in found
    assert_eq!(unmoved, was);
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    both_boxes_ticked(&w, &tip);
    its_records_beside_it(&w, &tip);
    a_part_removed_and_a_list_as_staging_has_it(&w, &tip);
    its_usage_line(&w);
    the_free_tree_dropped(&w, &spare, &said);
    the_landing_adds_nothing(&w, &tip);
}

// The box ticked and moved to the archive in that commit, the other feature's too, and the rest left open. A qualified task's `:` may not
// reach the scratch ref's name, where git refuses it, and none is left.
fn both_boxes_ticked(w: &World, tip: &str) {
    let changed = w.changed(tip);
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    assert!(w.ticked_at(tip, "T01"), "{}", w.tasks_at(tip));
    assert!(!w.ticked_at(tip, "T02"));
    let theirs = l7r_records::features::tasks::all_text_at(&w.root, tip, "901");
    let archived = |t: &str| l7r_records::features::tasks::archived(&theirs, t);
    assert!(archived("T03") && !archived("T04"), "{theirs}");
    assert_eq!(git(&w.root, &["for-each-ref", "refs/l7r/hand-in/"]), "");
}

// The make-targets page and the added ident's list; and, NEW_RULE's first list written, the list of each ident that file names whole.
fn its_records_beside_it(w: &World, tip: &str) {
    let changed = w.changed(tip);
    let own = format!("{ADDED}/refs.json");
    for record in [PAGE, &own] {
        assert!(changed.iter().any(|c| c == record), "{record}: {changed:?}");
    }
    let held = |dir: &str| git(&w.root, &["show", &format!("{tip}:{dir}/refs.json")]);
    let refs = held(ADDED);
    assert!(refs.contains("\"notes/rule.md\""), "{refs}");
    let refs = held(NAMING);
    let line = "\"docs/process/NEW_RULE/refs.json\"";
    assert!(refs.contains(line), "{refs}");
}

// The carry, which restores bare boxes from the parts, does not stop on the part that is gone; and a change to a list that merges to
// `staging`'s own text is not read as lost.
fn a_part_removed_and_a_list_as_staging_has_it(w: &World, tip: &str) {
    let changed = w.changed(tip);
    assert!(changed.contains(&PART.to_owned()), "{changed:?}");
    let listed = ["ls-tree", "-r", "--name-only", tip, "--", PART];
    assert_eq!(git(&w.root, &listed), "");
    let now = git(&w.root, &["show", &format!("{tip}:{LIST}")]);
    assert_eq!(now, list_now().trim_end());
}

// The usage log's one line says what the task went on, read from its builder's transcript under the hand-in's home.
fn its_usage_line(w: &World) {
    let text = std::fs::read_to_string(w.common.join("l7r-events/usage/usage.jsonl")).unwrap();
    let line: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(line["feature"], "900");
    assert_eq!(line["tokens"]["total"], 5, "{line}");
    assert_eq!(line["parts"][0]["agent"], "builder");
    assert_eq!(line["activity"]["words alone"]["turns"], 1);
    assert_eq!(line["minutes"]["unattributed"], 0.0);
}

// The release drops the free clean tree past the builder count, whose build caches hold the disk the next gate's floor asks for; the
// hand-in's own, within the count, stays warm in the pool.
fn the_free_tree_dropped(w: &World, spare: &std::path::Path, said: &Reply) {
    assert!(!spare.exists(), "{}", said.stdout);
    assert!(w.tree.is_dir());
    let pool = builder_pool::read(&w.common);
    assert!(pool.iter().all(|t| t.tree != spare));
    assert!(pool.iter().any(|t| t.tree == w.tree && t.free()));
}

// The promotion and the landing meet the box already ticked: each passes it over, never refused, no `owed` tick line written. Main moves to
// `develop`'s snapshot, and no commit of the landing's own changes a tracked file: no tick, no ledger row, no page, no list.
fn the_landing_adds_nothing(w: &World, hand_in: &str) {
    assert!(w.promote());
    let snapshot = w.tip(DEVELOP);
    assert!(w.ticked_at(&snapshot, "T01"), "{}", w.tasks_at(&snapshot));
    let lane = std::fs::read_to_string(w.common.join("l7r-lane/lane.jsonl")).unwrap_or_default();
    let ticks = lane.contains("promotion-tick") || lane.contains("tick_why");
    assert!(!ticks, "{lane}");
    let moved = ["diff", "--name-only", hand_in, &snapshot, "--", SPEC];
    assert_eq!(git(&w.root, &moved), "");
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let main = w.tip("refs/remotes/origin/main");
    git(&w.root, &["merge-base", "--is-ancestor", &snapshot, &main]);
    assert_eq!(git(&w.root, &["diff", "--name-only", &snapshot, &main]), "");
    let own = ["log", "--format=%s", &format!("{snapshot}..{main}")];
    assert!(!git(&w.root, &own).contains("regenerated"));
    assert!(w.ticked_at(&main, "T01"), "{}", w.tasks_at(&main));
    assert_eq!(w.taken_at(&main), Vec::<String>::new());
}
