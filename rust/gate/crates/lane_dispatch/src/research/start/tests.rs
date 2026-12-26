// The runner's research starts and ends, over the site of the reader's tests; `make page-session` is a script that records what it was run as.

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::{json, Value};

use super::super::tests::{commit, Site};
use super::{swept, ENDED, LEFT, REFUSED, SHELL, STARTED};
use crate::dispatch::run::CGROUP;
use crate::log;
use l7r_lane::lane_wake::INFO;
use l7r_text::builder_pool::COORDINATOR;

const AT: &str = "2026-12-24T20:00:00Z";
const LATER: &str = "2026-12-24T20:20:00Z";
const DUES: &[&str] = &[
    "T02 [kind: docs/map] The reply",
    "T05 [bugfix] [kind: docs/map] a correction",
    "T04 [kind: local/map] what waited, after T02",
];

struct Runner {
    site: Site,
    shell: PathBuf,
}

impl Runner {
    // The site with the general brief in its coordinator's tree, and a shell that exits `rc`.
    fn new(tag: &str, rc: u8) -> Self {
        let site = Site::new(tag, &[("507-dues", DUES)]);
        put(
            &site.tree(COORDINATOR),
            super::BRIEF,
            "The general brief.\n",
        );
        let shell = site.main.join("shell");
        let r = Self { site, shell };
        r.exits(rc);
        r
    }

    fn exits(&self, rc: u8) {
        use std::os::unix::fs::PermissionsExt as _;
        let text = format!(
            "#!/bin/sh\necho \"$2 key=$ANTHROPIC_API_KEY\" >> {}\necho 'no tree was taken' >&2\nexit {rc}\n",
            self.ran_at().display()
        );
        std::fs::write(&self.shell, text).unwrap();
        std::fs::set_permissions(&self.shell, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn ran_at(&self) -> PathBuf {
        self.site.main.join("ran")
    }

    fn ran(&self) -> String {
        std::fs::read_to_string(self.ran_at()).unwrap_or_default()
    }

    fn sweep(&self, now: &str) -> Vec<Value> {
        let env = |k: &str| (k == SHELL).then(|| self.shell.to_string_lossy().into_owned());
        swept(&self.site.common(), &env, now, &|| false, &self.site.proc())
    }

    fn report(&self, tree: &str, text: &str) {
        put(
            &self.site.common(),
            &format!("l7r-reports/research-{tree}.md"),
            text,
        );
    }
}

fn moves(lines: &[Value]) -> Vec<&str> {
    lines.iter().filter_map(|l| l["move"].as_str()).collect()
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_free_place_is_given_the_first_work_one_start_a_sweep_until_the_places_are_full() {
    let r = Runner::new("research-start", 0);
    let common = r.site.common();
    let pages = r.site.made("pages");
    commit(&pages);
    let made = r.sweep(AT);
    assert_eq!(moves(&made), [STARTED]);
    assert_eq!(made[0]["tree"], pages.to_string_lossy().as_ref());
    let brief = l7r_text::names::lane_dir(&common).join("research/pages.md");
    assert_eq!(
        r.ran(),
        format!(
            "make page-session BRIEF={} TREE=pages TASKS='none: the finished work in pages that staging lacks' key=\n",
            brief.display()
        )
    );
    assert_eq!(
        std::fs::read_to_string(brief).unwrap(),
        "The general brief.\n\nBlocks: none\n\nYOUR WORK: item 1, the finished work in pages that staging lacks. Read first why its last filing stopped: the `filed` line of the newest log in /diagram/.git/page-sessions/ whose first line names pages.md; mend that\n"
    );
    r.site.session(1, "pages");
    // the next place takes a task, in a tree not made yet, which the start is told to claim
    let made = r.sweep(LATER);
    assert_eq!(
        (moves(&made), &made[0]["work"]),
        (vec![STARTED], &json!("507 T05"))
    );
    assert!(r.ran().ends_with("TREE=pages2 TASKS='507 T05' key=\n"));
    let lane = l7r_text::names::lane_dir(&common);
    assert!(std::fs::read_to_string(lane.join("research/pages2.md"))
        .unwrap()
        .ends_with("\n\nBlocks: none\n\nYOUR WORK: item 2, the task 507 T05, in pages2\n"));
    r.site.made("pages2");
    r.site.session(2, "pages2");
    assert!(r.sweep(LATER).is_empty());
}

// Catches a research start booked as holding up nothing while an open task waits on it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_start_s_brief_names_the_task_that_waits_on_its_work() {
    let r = Runner::new("research-waited", 0);
    let common = r.site.common();
    let lane = l7r_text::names::lane_dir(&common);
    let said = |tree: &str| {
        let brief = std::fs::read_to_string(lane.join(format!("research/{tree}.md"))).unwrap();
        l7r_event_log::waiter::waiter(&brief)
    };
    // the work left in a tree is that of the tasks claimed for it
    let pages = r.site.made("pages");
    commit(&pages);
    r.site.takes("507 T05 pages 2026-12-24T19:00:00Z\n507 T02 pages 2026-12-24T19:00:00Z\n507 T09 pages2 2026-12-24T19:00:00Z\n");
    assert_eq!(moves(&r.sweep(AT)), [STARTED]);
    assert_eq!(said("pages").as_deref(), Some("507 T04"));
    let waits = |task: &str| crate::research::waiter(&common, task);
    assert_eq!(waits("507 T02").as_deref(), Some("507 T04"));
    assert_eq!(waits("507 T05"), None);
    assert_eq!(waits("600 T01"), None);
    // a task's own file names what it waits on whole: S1 is not S11, nor T02 T021
    let file = |at: &str, on: &str| {
        put(
            &r.site.main,
            &format!("specs/open/{at}.md"),
            &format!("---\nwaits-on: {on}\n---\n"),
        );
    };
    file("features/508-x/tasks/F508.T03", "S11, F507.T021");
    file("standalone-tasks/S12", "F507.T05, S1");
    file("standalone-tasks/notes", "S11");
    // tasks where the features stand now, and a closed one's
    let list = ["T01 the page", "T02 the reply, after T01"];
    for at in ["open/features/509-y", "closed/features/510-z"] {
        let home = format!("specs/{at}");
        l7r_gate_core::ci::fixtures::tasks(&r.site.main, &home, &list);
        super::super::tests::waits_on(&r.site.main, &home, "T02", "T01");
    }
    git(&r.site.main, &["add", "-A"]);
    git(&r.site.main, &["commit", "-qm", "files"]);
    git(&r.site.main, &["branch", "-f", "staging"]);
    assert_eq!(waits("509 T01").as_deref(), Some("509 T02"));
    assert_eq!(waits("510 T01"), None);
    assert_eq!(waits("standalone S1").as_deref(), Some("standalone S12"));
    assert_eq!(waits("507 T05").as_deref(), Some("standalone S12"));
    assert_eq!(waits("standalone S11").as_deref(), Some("508 T03"));
    assert_eq!(waits("507 T02").as_deref(), Some("507 T04"));
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn nothing_is_started_with_no_shell_no_room_a_stop_or_a_wind_down() {
    let r = Runner::new("research-held", 0);
    let common = r.site.common();
    let shell = r.shell.to_string_lossy().into_owned();
    let named = |k: &str| (k == SHELL).then(|| shell.clone());
    let full = r.site.main.join("cg");
    put(&full, "memory.max", "1073741824\n");
    put(&full, "memory.stat", "anon 1073741824\n");
    let short = |k: &str| match k {
        CGROUP => Some(full.to_string_lossy().into_owned()),
        _ => named(k),
    };
    let proc = r.site.proc();
    let no = || false;
    assert!(super::sweep(&common, &|_| None, AT, &no).is_empty());
    assert!(swept(&common, &short, AT, &no, &proc).is_empty());
    assert!(swept(&common, &named, AT, &|| true, &proc).is_empty());
    let hold = l7r_lane::lane_hold::Hold {
        utc: AT.to_owned(),
        reason: "the GM's stop".to_owned(),
        who: "test".to_owned(),
        wind_down: true,
    };
    l7r_lane::lane_hold::write(&common, &hold).unwrap();
    assert!(swept(&common, &named, AT, &no, &proc).is_empty());
    l7r_lane::lane_hold::remove(&common).unwrap();
    assert_eq!(r.ran(), "");
    assert_eq!(moves(&swept(&common, &named, AT, &no, &proc)), [STARTED]);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_start_refused_is_made_again_after_ten_minutes() {
    let r = Runner::new("research-refused", 2);
    let made = r.sweep(AT);
    assert_eq!(moves(&made), [REFUSED]);
    assert_eq!(made[0]["why"], "no tree was taken");
    r.exits(0);
    assert!(r.sweep("2026-12-24T20:09:00Z").is_empty());
    assert_eq!(moves(&r.sweep("2026-12-24T20:10:00Z")), [STARTED]);
    // with no general brief nothing is run
    let r = Runner::new("research-no-brief", 0);
    std::fs::remove_file(r.site.tree(COORDINATOR).join(super::BRIEF)).unwrap();
    let made = r.sweep(AT);
    assert!(made[0]["why"].as_str().unwrap().starts_with("no brief at "));
    assert_eq!(r.ran(), "");
}

// Catches one piece of work given to session after session, and a session whose reply for GitHub nobody hears of.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_end_wakes_the_session_only_where_it_owes_something_and_work_is_given_up_after_two_tries() {
    let r = Runner::new("research-end", 0);
    let common = r.site.common();
    let pages = r.site.made("pages");
    commit(&pages);
    r.site.set(r#"{"research-trees": {"state": "1"}}"#);
    let head = |made: &[Value]| {
        (
            made[0]["line"].as_str().unwrap().to_owned(),
            made[0][INFO] == true,
        )
    };
    assert_eq!(moves(&r.sweep(AT)), [STARTED]);
    // nobody is in the tree and no report was written: said, and the same work started again
    let made = r.sweep(LATER);
    assert_eq!(moves(&made), [ENDED, STARTED]);
    let (line, info) = head(&made);
    assert!(line.contains("it wrote no report at") && !info, "{line}");
    r.report("pages", "LEFT the sources\nGITHUB: 33 /r/33.md\n");
    // a further commit, as each session makes, is no new work
    std::fs::write(pages.join("page.html"), "a second session's\n").unwrap();
    git(&pages, &["commit", "-qam", "a page again"]);
    // the tree is given up, and the one place, with no other tree, takes no task
    let made = r.sweep(LATER);
    assert_eq!(moves(&made), [ENDED, LEFT]);
    let (line, info) = head(&made);
    let asks = "LEFT the sources; GITHUB: 33 /r/33.md";
    assert!(line.contains(asks) && !info, "{line}");
    assert!(made[2]["line"]
        .as_str()
        .unwrap()
        .contains("was given to 2 sessions"));
    assert!(r.sweep(LATER).is_empty());
    // a second place takes a task, whose report asks for nothing
    r.site.set(r#"{"research-trees": {"state": "2"}}"#);
    assert_eq!(moves(&r.sweep(LATER)), [STARTED]);
    r.site.made("pages2");
    r.report("pages2", "DONE abc\n");
    let made = r.sweep(LATER);
    let (line, info) = head(&made);
    let nothing = "on 507 T05 ended: nothing owed";
    assert!(line.contains(nothing) && info, "{line}");
    assert_eq!(
        log::read(&common)
            .iter()
            .filter(|l| l["move"] == ENDED)
            .count(),
        3
    );
}
