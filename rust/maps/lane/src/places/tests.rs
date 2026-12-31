// What a free research place would take, over a real repository of the develop branch layout and a described process table.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put, scratch};
use karo_text::builder_pool::{write, Tree, COORDINATOR};

use super::{look, name, queue, waits, Look, Work};

mod designated;

pub(crate) struct Site {
    dir: karo_os::tempdir::TempDir,
    pub(crate) main: PathBuf,
}

impl Site {
    // The repository, its coordinator's tree and `tasks` (`507-dues`, its lines) on `staging`.
    pub(crate) fn new(tag: &str, tasks: &[(&str, &[&str])]) -> Self {
        let dir = scratch(tag);
        let main = std::fs::canonicalize(&*dir).unwrap().join("repo");
        put(&main, ".gitignore", ".worktrees/\n");
        put(&main, "page.html", "one\n");
        for (feature, open) in tasks {
            // a finished task beside the open ones, never offered
            let home = format!("specs/open/features/{feature}");
            karo_gate_core::ci::fixtures::tasks(&main, &home, open);
            karo_gate_core::ci::fixtures::tasks_done(&main, &home, &["T90 [kind: docs/map] done"]);
            for (own, on) in open.iter().filter_map(|t| t.split_once(", after ")) {
                waits_on(&main, &home, own.split(' ').next().unwrap(), on);
            }
            put(
                &main,
                &format!("specs/open/features/{feature}/spec.md"),
                "**Status**: open\n",
            );
        }
        git(&main, &["init", "-q"]);
        git(&main, &["add", "-A"]);
        git(&main, &["commit", "-qm", "base"]);
        git(&main, &["branch", "staging"]);
        let s = Self { dir, main };
        let at = s.tree(COORDINATOR);
        s.made(COORDINATOR);
        let coordinator = Tree {
            tree: at,
            feature: String::new(),
            tasks: vec![COORDINATOR.to_owned()],
            since: String::new(),
        };
        write(&s.common(), &[coordinator]).unwrap();
        s.set(r#"{"research": {"state": "open"}, "research-trees": {"state": "2"}}"#);
        std::fs::create_dir_all(karo_text::names::lane_dir(&s.common())).unwrap();
        s
    }

    pub(crate) fn common(&self) -> PathBuf {
        self.main.join(".git")
    }

    pub(crate) fn tree(&self, role: &str) -> PathBuf {
        self.main.join(".worktrees").join(role)
    }

    pub(crate) fn made(&self, role: &str) -> PathBuf {
        let at = self.tree(role);
        let path = at.to_string_lossy();
        git(
            &self.main,
            &["worktree", "add", "-q", "--detach", &path, "staging"],
        );
        at
    }

    pub(crate) fn set(&self, record: &str) {
        karo_os::testkit::knobs::write(&self.tree(COORDINATOR), &record);
    }

    // A session standing in the tree of `role`.
    pub(crate) fn session(&self, pid: u32, role: &str) {
        let at = self.proc().join(pid.to_string());
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("comm"), "claude\n").unwrap();
        std::os::unix::fs::symlink(self.tree(role), at.join("cwd")).unwrap();
    }

    pub(crate) fn proc(&self) -> PathBuf {
        self.dir.join("proc")
    }

    pub(crate) fn takes(&self, lines: &str) {
        let at = karo_text::names::lane_dir(&self.common()).join(l7r_gate_pages::trees::TAKEN);
        std::fs::write(at, lines).unwrap();
    }

    fn look(&self) -> Option<Look> {
        look(&self.common(), &self.proc())
    }

    // The tasks offered, by name.
    fn tasks(&self) -> Vec<String> {
        let work = self.look().map(|l| l.work).unwrap_or_default();
        work.into_iter()
            .filter_map(|w| match w {
                Work::Task(t) => Some(t),
                Work::Unfiled(_) => None,
            })
            .collect()
    }
}

pub(crate) fn commit(tree: &Path) {
    put(tree, "page.html", "a session's\n");
    git(tree, &["commit", "-qam", "a page"]);
}

// The task `id` of the feature directory `home` waiting on its task `on`, as a filing's `WAITS=` leaves its header.
pub(crate) fn waits_on(root: &Path, home: &str, id: &str, on: &str) {
    let own = root.join(karo_gate_core::ci::fixtures::task_file(home, on));
    let on = own.file_stem().unwrap().to_string_lossy().into_owned();
    let path = root.join(karo_gate_core::ci::fixtures::task_file(home, id));
    karo_records::features::task_view::set_field(&path, "waits-on", &on).unwrap();
}

const DUES: &[&str] = &[
    "T02 [kind: docs/map] The reply",
    "T03 [kind: local/map] the engine's",
    "T04 [kind: docs/map] what waited, after T02",
    "T05 [bugfix] [kind: docs/map] a correction",
    "T06 no kind",
];

// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_free_place_is_offered_unfiled_work_first_then_the_open_tasks_in_the_policy_s_order() {
    let s = Site::new(
        "research-look",
        &[
            ("507-dues", DUES),
            ("508-boats", &["T01 [kind: docs/map] boats"]),
        ],
    );
    let tasks = ["507 T05", "507 T02", "508 T01"].map(str::to_owned);
    assert_eq!(s.tasks(), tasks);
    // a label the GM gave the weight `next` brings its task ahead of a bug
    let set = s.common().join(karo_lane::class_tags::labels::FILE);
    let boats = r#"{"label": "boats", "names": ["boats"], "weight": "next", "words": "2026-12-31: the boats first"}"#;
    std::fs::write(&set, boats).unwrap();
    assert_eq!(s.tasks(), ["508 T01", "507 T05", "507 T02"]);
    std::fs::remove_file(&set).unwrap();
    let pages = s.made("pages");
    commit(&pages);
    let mut work = vec![Work::Unfiled(pages.clone())];
    work.extend(tasks.map(Work::Task));
    assert_eq!(
        s.look(),
        Some(Look {
            live: 0,
            count: 2,
            work,
            waiter: None
        })
    );
    assert_eq!(name(&pages), "pages");
    // with a session in it the tree is at work, and at the count nothing is looked for
    s.session(1, "pages");
    assert_eq!(s.look().map(|l| (l.live, l.work.len())), Some((1, 3)));
    s.made("pages2");
    s.session(2, "pages2");
    assert_eq!(s.look(), None);
}

// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_task_taken_held_or_closed_is_not_offered_and_a_claim_lapses_with_its_tree() {
    let s = Site::new(
        "research-taken",
        &[
            ("507-dues", DUES),
            ("508-boats", &["T01 [kind: docs/map] boats"]),
        ],
    );
    let pages = s.made("pages");
    s.takes("507 T05 pages 2026-12-24T20:58:54Z\nx\n507 T02 pages2\n");
    // its tree is empty and filed, so it is free again
    assert_eq!(s.tasks(), ["507 T05", "507 T02", "508 T01"]);
    commit(&pages);
    assert_eq!(s.tasks(), ["507 T02", "508 T01"]);
    // a session that took several holds them all
    s.takes("508 T01 pages x\n507 T05 pages x\n");
    assert_eq!(s.tasks(), ["507 T02"]);
    s.takes("507 T05 pages x\n");
    let held = ["507 T02".to_owned()];
    karo_lane::pool_hold::set(
        &s.common(),
        &held,
        "the GM holds it",
        "2026-12-24T20:00:00Z",
    )
    .unwrap();
    assert_eq!(s.tasks(), ["508 T01"]);
    // and a whole feature held as a category
    let own = karo_lane::pool_hold::category::Category {
        name: "F508".to_owned(),
        reason: "the GM holds it".to_owned(),
        utc: "2026-12-24T20:00:00Z".to_owned(),
        goes_on: false,
    };
    karo_lane::pool_hold::category::set(&s.common(), &[own]).unwrap();
    assert_eq!(s.tasks(), Vec::<String>::new());
    karo_lane::pool_hold::category::clear(&s.common(), &["F508".to_owned()]).unwrap();
    assert_eq!(s.tasks(), ["508 T01"]);
    put(
        &s.tree(COORDINATOR),
        "specs/open/features/508-boats/spec.md",
        "**Status**: done\n",
    );
    assert_eq!(s.tasks(), Vec::<String>::new());
}

// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_search_waits_while_research_is_put_off_and_nothing_is_looked_for_under_a_pause() {
    let s = Site::new("research-off", &[("507-dues", DUES)]);
    let reply = karo_gate_core::ci::fixtures::task_file("specs/open/features/507-dues", "T02");
    karo_records::features::task_view::set_field(&s.main.join(reply), "research", "sources")
        .unwrap();
    git(&s.main, &["commit", "-qam", "it searches"]);
    git(&s.main, &["branch", "-f", "staging"]);
    assert_eq!(s.tasks(), ["507 T05", "507 T02"]);
    s.set(r#"{"research": {"state": "deferred", "why": "w", "who": "E", "utc": "u"}}"#);
    assert_eq!(s.tasks(), ["507 T05"]);
    s.set("{}");
    assert!(s.look().is_some());
    karo_lane::pool_hold::pause(&s.common(), "the GM's stop", "2026-12-24T20:00:00Z").unwrap();
    assert_eq!(s.look(), None);
    assert_eq!(Site::new("research-none", &[]).look(), None);
}

// Catches a finished answer kept from the reader of its issue while other research takes the free places (S1428): the reply is ready the
// moment its queues land, and then goes ahead of every other task but one of the priority's.
// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_reply_whose_queues_have_landed_is_offered_before_other_research() {
    // the fixtures' T90 is done, and T01 open where it is given
    let reply = |on: &str| format!("T02 [kind: docs/map] The reply on diagram#50, after {on}");
    let site = |tag: &str, debts: &[&str]| {
        let other = [
            "T01 [bugfix] [kind: docs/map] a correction",
            "T02 [kind: docs/map] what the reply on dues left",
        ];
        Site::new(tag, &[("507-dues", &other), ("514-debts", debts)])
    };
    let landed = site("research-reply", &[&reply("T90")]);
    assert_eq!(landed.tasks(), ["514 T02", "507 T01", "507 T02"]);
    karo_lane::pool_hold::run::write_priority(&landed.common(), &["507 T02".to_owned()], "u")
        .unwrap();
    assert_eq!(landed.tasks(), ["507 T02", "514 T02", "507 T01"]);
    let writing = "T01 [kind: docs/map] S1+C1, queue A: interest";
    let waiting = site("research-reply-waits", &[writing, &reply("T01")]);
    assert_eq!(waiting.tasks(), ["507 T01", "507 T02", "514 T01"]);
}

// The forms the money features' lines are written in, each against the boxes open beside it.
// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_line_waits_on_the_tasks_and_queues_its_words_name_while_they_are_open() {
    let boxes: Vec<(String, String)> = [
        ("T02", "S2+C2, queue B: hired carriers, once T01 has landed"),
        ("T06", "What of diagram#60 waited"),
    ]
    .map(|(i, t)| (i.to_owned(), t.to_owned()))
    .to_vec();
    let on = |title: &str| waits(("T09", title), &boxes);
    for waiting in [
        "The reply, after T01 and T06: each part",
        "The reply on diagram#33, after queue B lands: each part",
        "The reply, after queues A and B land: each part",
        "The close, once all three queues have landed: joined",
        "The close, once the three queues, T04 and T06 have landed, with none owed",
        "Once T02 has landed: x",
    ] {
        assert!(on(waiting), "{waiting}");
    }
    for free in [
        "The reply, after T01: each part",
        "The reply on diagram#33, after queue A lands: each part",
        "queue C, in a free page tree, after 488's queue B has landed",
        "a note, after 480 T06 landed",
        "What queue B left on its pages",
        "as each page is next edited, once it is found",
    ] {
        assert!(!on(free), "{free}");
    }
    assert!(!waits(("T02", &boxes[0].1), &boxes));
    assert_eq!(queue("P1+S1+C1, queue A, a day"), Some("A"));
    assert_eq!(queue("What queue B left"), None);
}

// Catches a research task that has a file of its own passed over, so that a free place stood empty and nothing said so (S1817).
// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_task_with_a_file_of_its_own_is_offered_as_a_line_is() {
    let s = Site::new("research-files", &[("507-dues", DUES)]);
    let file = |at: &str, id: &str, fields: &str| {
        let text =
            format!("---\nid: {id}\ntitle: what the record lacks\ntype: Research\n{fields}---\n");
        put(&s.main, &format!("specs/open/{at}/{id}.md"), &text);
    };
    let alone = "standalone-tasks";
    file(alone, "S2", "kind: docs/map\nresearch: sources\n");
    file(alone, "S3", "kind: local/map\n");
    file(alone, "S4", "kind: docs/map\nwaits-on: S3\n");
    file(alone, "S10", "kind: docs/map\nresearch: rendering\n");
    file("features/508-x/tasks", "F508.T01", "kind: docs/map\n");
    file(
        "features/508-x/tasks",
        "F508.T02",
        "kind: docs/map\nwaits-on: F508.T01\n",
    );
    file(
        "features/508-x/tasks/closed",
        "F508.T03",
        "kind: docs/map\n",
    );
    git(&s.main, &["add", "-A"]);
    git(&s.main, &["commit", "-qm", "files"]);
    git(&s.main, &["branch", "-f", "staging"]);
    let mut offered = s.tasks();
    offered.sort();
    let all = [
        "507 T02",
        "507 T05",
        "508 T01",
        "standalone S10",
        "standalone S2",
    ];
    assert_eq!(offered, all);
    // a claim takes one, and the research switch holds the one that searches
    let pages = s.made("pages");
    commit(&pages);
    s.takes("standalone S10 pages x\n");
    assert!(!s.tasks().contains(&"standalone S10".to_owned()));
    s.takes("");
    s.set(r#"{"research": {"state": "deferred", "why": "w", "who": "E", "utc": "u"}}"#);
    let held = s.tasks();
    assert!(!held.contains(&"standalone S2".to_owned()));
    assert!(held.contains(&"standalone S10".to_owned()));
}
