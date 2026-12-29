// A builder's step whose row a hand-in changed goes from `staging` to its reader, through a promotion that waits for nobody, to its verdict in a
// commit of its own.

use std::path::Path;
use std::time::{Duration, Instant};

use karo_gate_checks::checks::builder_steps::readers::{
    self, held, reading, Reading, ASKED, JUDGED, PATH,
};
use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::record::repo::utc_now;
use karo_gate_land_filing::step_judged;
use karo_lane::pool_hold::run::{standing_priority, write_priority};
use karo_lane::tiers::{set, By, RUN_DISPATCH};

use super::{World, DEVELOP, STAGING};
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::ends;
use crate::dispatch::PROGRAM;
use crate::log;

// The list stating `minutes` for one step, committed on `staging`.
fn listed(w: &World, minutes: u32) {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let faults = r#"{"what": "w", "count": 4, "days": 1, "when": "caught", "min_each": 2.5, "from": "counted.md"}"#;
    let text = format!("{{\"steps\": [{{\"step\": \"one\", \"minutes_day\": {minutes}, \"faults\": {faults}}}]}}\n");
    put(&lane, PATH, &text);
    put(&lane, "counted.md", "4 of 2.5\n");
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900: a row"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
}

// Would catch a promotion held for a reader at work, a verdict that finds its row gone to `develop` and is dropped, and a second reader.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
// Asserts BUILDER_STEP_WEIGHED.worth_weighed
// Asserts BUILDER_STEP_WEIGHED.verdict_files_itself
#[test]
fn a_row_is_promoted_while_its_reader_works_and_its_verdict_follows() {
    let w = World::new("flow-step-reader");
    listed(&w, 2);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    listed(&w, 3);
    let now = utc_now();
    let by = By {
        why: "the flow of S2438",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let (stub, shell, go) = (w.root.join("stub"), w.root.join("shell"), w.root.join("go"));
    let waits = format!(
        "#!/bin/sh\nn=0\nwhile [ ! -e '{}' ] && [ $n -lt 600 ]; do sleep 0.1; n=$((n+1)); done\necho 'ADOPT one'\n",
        go.display()
    );
    karo_gate_core::write_executable(&stub, &waits);
    karo_gate_core::write_executable(&shell, "#!/bin/sh\nexit 0\n");
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let count = |m: &str| {
        let lines = log::read(&w.common).to_vec();
        lines.iter().filter(|l| l["move"] == m).count()
    };
    let sweep = || ends(&w.common, &env, &now, Path::new("/proc"));
    // figures that do not pay want no reader
    listed(&w, 11);
    sweep();
    assert_eq!(count(ASKED), 0);
    listed(&w, 3);
    sweep();
    sweep();
    assert_eq!((count(ASKED), count(JUDGED)), (1, 0));
    // the promotion's check as it reads the readers: red for a row that nobody reads
    let red = |tree: &Path, _: &str| {
        let moves = readers::moves(&w.common);
        let owed = readers::unread(tree, "HEAD");
        let bare = |(s, k): &(String, String)| reading(&moves, s, k) != Reading::Out;
        i32::from(owed.is_empty() || owed.iter().any(bare))
    };
    assert!(w.promote_by(&red));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    std::fs::write(&go, "").unwrap();
    let until = Instant::now() + Duration::from_secs(20);
    while count(JUDGED) == 0 && Instant::now() < until {
        sweep();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!((count(ASKED), count(JUDGED)), (1, 1));
    let text = git(&w.root, &["show", &format!("{STAGING}:{PATH}")]);
    let key = readers::key_of(&text, "one").unwrap();
    let words = ["one", "adopt", "r1", &*key].map(str::to_owned);
    let said = step_judged::cli(&w.coordinator, &words);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        held(&w.root, STAGING, "one", &key).as_deref(),
        Some("adopt")
    );
    assert!(w.promote());
    assert_eq!(
        held(&w.root, DEVELOP, "one", &key).as_deref(),
        Some("adopt")
    );
}

// Would catch a refusal that is filed and leaves the task that takes the step out where it was in the queue.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn a_refused_step_s_task_is_next_in_the_queue() {
    let w = World::new("flow-step-refused");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let text = "{\"steps\": [{\"step\": \"one\", \"minutes_day\": 2, \"task\": \"S901\"}]}\n";
    put(&lane, PATH, text);
    for id in ["S901", "S902"] {
        let task = format!("---\nid: {id}\ntitle: a task\ntype: Tooling\nkind: local/tooling\nresearch: rendering\n---\n\n### {id} (why)\n");
        put(
            &lane,
            &format!("specs/open/standalone-tasks/{id}.md"),
            &task,
        );
    }
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900: a row and its task"]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    let speed_up = "standalone S902".to_owned();
    write_priority(&w.common, &[speed_up.clone()], &utc_now()).unwrap();
    let key = readers::key_of(text, "one").unwrap();
    let words = ["one", "refuse", "r1", &*key].map(str::to_owned);
    let said = step_judged::cli(&w.coordinator, &words);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let list = standing_priority(&w.common);
    assert_eq!(
        list,
        ["standalone S901".to_owned(), speed_up],
        "{}",
        said.stdout
    );
}
