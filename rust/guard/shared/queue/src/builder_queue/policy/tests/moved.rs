// 498 T05: the queue's readers find a feature wherever it stands. Every answer is asked of one clone three times - each feature in
// today's layout, moved on `staging` alone (the clone's tree not there yet), moved in both - and is the same each time.

use super::*;
use crate::builder_queue::{facts, gm, readings, unlisted};
use l7r_records::features::spec_dir;

fn git(clone: &Path, args: &[&str]) -> String {
    let o = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(clone)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

fn committed(clone: &Path, subject: &str) {
    git(clone, &["add", "-A"]);
    git(clone, &["commit", "-q", "-m", subject]);
    git(clone, &["update-ref", facts::STAGING, "HEAD"]);
}

// Every feature of `clone` moved to the new layout's open folder, the index still at the old one.
fn moved(clone: &Path) {
    let open = clone.join("specs/open/features");
    std::fs::create_dir_all(&open).unwrap();
    for d in spec_dir::all(clone) {
        std::fs::rename(&d, open.join(spec_dir::name(&d))).unwrap();
    }
}

// What each reader answers, one a line, a feature named by its directory's name alone.
fn answers(clone: &Path) -> Vec<String> {
    let common = clone.join(".git");
    // each reading made afresh: a kept one is by the directory's tree id, which a move does not change
    let _ = std::fs::remove_dir_all(common.join("l7r-cache"));
    let r = ranked(clone, "462");
    let mut out: Vec<String> = r
        .work
        .iter()
        .map(|w| format!("work {} {}", w.work.name(), w.work.command))
        .collect();
    out.extend(r.passed.iter().map(|p| format!("passed {p:?}")));
    let closed = super::super::closed::passed(clone, &r);
    out.extend(closed.iter().map(|p| format!("closed {}", p.name)));
    let queues = crate::builder_queue::queues(clone);
    out.extend(
        queues
            .iter()
            .map(|d| format!("queue {}", spec_dir::name(d))),
    );
    out.extend(
        unlisted(clone, &common, "461")
            .iter()
            .map(|u| format!("unlisted {}", u.tasks)),
    );
    let all = spec_dir::all(clone);
    for (d, text) in all.iter().zip(facts::spec_texts(&all, "tasks.md")) {
        assert_eq!(text, facts::spec_text(d, "tasks.md"));
        out.push(format!(
            "text {} {text:?} {:?}",
            spec_dir::name(d),
            facts::done_text(d)
        ));
    }
    let index = crate::builder_queue::task_index::spec_facts(&all);
    out.push(format!("facts {index:?}"));
    for e in crate::builder_queue::parse("T1 fix files=a waits=GM\nT2 fix files=a waits=GM:300#0\n")
        .unwrap()
    {
        out.push(format!("gm {:?}", gm::asked(clone, "470", &e)));
    }
    out.push(format!("for the GM {:?}", readings::ready_for_gm(clone)));
    out.push(format!("held {:?}", readings::holds::held(clone, "470-gm")));
    let start = crate::builder_queue::staging_start::staging_start(clone, "461", &["T81".into()]);
    out.push(format!("start {start:?}"));
    out.push(format!(
        "run {:?}",
        super::super::run::feature(clone, "462")
    ));
    out
}

// Catches a reader that lists `specs/` or builds `specs/<feature>` itself: it finds nothing once the feature moves.
#[test]
fn every_reader_answers_alike_wherever_the_features_stand() {
    let (_dir, clone) = world("moved", &format!("461 all{WORDS}\n"));
    answered(&clone);
    let spec = |f: &str, name: &str, text: &str| put(&clone.join("specs").join(f).join(name), text);
    let done = "**Status**: Done 2026-12-04\n\n## Review history\n\n- round 1: FAITHFUL.\n";
    spec("469-done", "spec.md", done);
    spec("469-done", "tasks.md", "- [x] T1 a\n- [ ] T2 left behind\n");
    spec("461-landing-lane", "tasks-done.md", "- [x] T01 archived\n");
    let row = |q: &str, from: &str| {
        format!("{{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"{q}\"{from}}}\n")
    };
    let from = ", \"moved_from\": {\"feature\": \"300-old\", \"row\": 0}";
    let rows = row("shall T1 go?", "") + &row("the old one?", from);
    spec("470-gm", "gm-review.jsonl", &rows);
    spec("470-gm", "tasks.md", "- [ ] T1 waits on him\n");
    let ruling = "{\"trigger\": \"ask:set-down-470-x\", \"ruling\": \"accept\", \"what\": \"set 470 down\", \"utc\": \"2026-12-01T00:00:00Z\"}\n";
    spec("470-gm", "arbiter.jsonl", ruling);
    committed(&clone, "the features");
    // filed after 469's close: named, where T2 is the close's own
    let late = "- [x] T1 a\n- [ ] T2 left behind\n- [ ] T3 filed late\n";
    spec("469-done", "tasks.md", late);
    committed(&clone, "a late filing");
    for at in ["clone", "staged"] {
        let set = format!("{{\"hand-in-base\": {{\"state\": \"{at}\"}}}}\n");
        put(&clone.join("docs/settings/switches.json"), &set);
        committed(&clone, "the tiers");
        let was = git(&clone, &["rev-parse", "HEAD"]);
        let today = answers(&clone);
        for holds in [
            "closed 469 T3",
            "queue 461-landing-lane",
            "queue 462-efficiency-backlog",
            "gm Some(\"470#0\")",
            "gm Some(\"470#1\")",
            "held Some(\"ask:set-down-470-x\")",
        ] {
            assert!(today.iter().any(|a| a == holds), "{holds}: {today:#?}");
        }
        assert!(!today.iter().any(|a| a == "closed 469 T2"), "{today:#?}");
        assert!(today.iter().any(|a| a.contains("- [x] T01 archived")));
        // staging moved, the clone's tree not there yet
        moved(&clone);
        committed(&clone, "moved");
        git(&clone, &["checkout", "-q", "--detach", &was]);
        assert!(clone.join("specs/469-done").is_dir());
        assert_eq!(answers(&clone), today, "{at}: staging alone");
        let absent = super::super::run::staged_dir(&clone, "469").unwrap();
        assert_eq!(absent, clone.join("specs/open/features/469-done"));
        git(&clone, &["checkout", "-q", "--detach", facts::STAGING]);
        assert!(!clone.join("specs/469-done").exists());
        assert_eq!(answers(&clone), today, "{at}: both");
        git(&clone, &["checkout", "-q", "--detach", &was]);
        git(&clone, &["update-ref", facts::STAGING, &was]);
    }
}

// Catches a filing's commit looked for at one path: a line filed at `specs/<feature>` on `staging`, its feature moved there since.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_line_not_on_develop_names_the_commit_that_filed_it_before_its_feature_moved() {
    let (_dir, clone) = world("moved-wait", "");
    committed(&clone, "the features");
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    let tasks = clone.join("specs/461-landing-lane/tasks.md");
    let had = std::fs::read_to_string(&tasks).unwrap();
    put(&tasks, &format!("{had}- [ ] T90 filed\n"));
    committed(&clone, "file-staged: T90");
    let filed = git(&clone, &["rev-parse", "--short=10", "HEAD"]);
    moved(&clone);
    committed(&clone, "moved");
    let why = super::super::unpromoted::wait(&clone, "461", "T90");
    assert!(why.contains(&format!("filed by {filed}")), "{why}");
}
