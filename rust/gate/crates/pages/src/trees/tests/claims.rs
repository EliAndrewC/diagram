// The tasks a start claims for the tree it is given, over the trees' own site.

use super::super::TAKEN;
use super::{commit, Site};

impl Site {
    // A start on `tasks`, its briefs and flags `rest`: the tree or the refusal, and what stderr says.
    fn starts(&self, tasks: &str, rest: &[&str]) -> (Result<String, i32>, String) {
        self.asks(&[&["--tasks", tasks][..], rest].concat())
    }

    // The claims recorded, `<feature> <task> <tree>` a line.
    fn claims(&self) -> Vec<String> {
        karo_lane::tasks_taken::read(&self.main.join(".git"), TAKEN)
            .lines()
            .map(|l| l.rsplit_once(' ').unwrap().0.to_owned())
            .collect()
    }
}

// What went wrong on 2026-12-24: a session started by hand left no claim, and its tasks were given to two others.
// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_start_claims_its_tasks_and_one_naming_a_live_tree_s_is_refused() {
    let s = Site::new("claims-live");
    assert_eq!(s.starts("521 T03 T04", &["a.md"]).0.as_deref(), Ok("pages"));
    let both = ["521 T03 pages", "521 T04 pages"];
    assert_eq!(s.claims(), both);
    s.runs("pages", 1);
    let (got, said) = s.starts("521 T04, 521 T05", &["a.md"]);
    assert_eq!(got, Err(2));
    assert!(
        said.contains("not on staging yet: 521 T04 (pages) - leave"),
        "{said}"
    );
    assert_eq!(s.claims(), both);
    // its queue ended and its work unfiled, the claim still stands
    s.ended(1);
    commit(&s.tree("pages"), "a session's\n");
    assert_eq!(s.starts("521 T04", &["--tree", "pages2"]).0, Err(2));
    // that tree's own next session has the task still, claimed once, and keeps the claims of the work it holds
    let own = s.starts("521 T04", &["--tree", "pages", "a.md"]).0;
    assert_eq!(own.as_deref(), Ok("pages"));
    assert_eq!(s.claims(), both);
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn an_idle_filed_tree_s_claim_is_free_and_goes_as_the_tree_is_given_other_work() {
    let s = Site::new("claims-lapsed");
    let _ = s.starts("521 T03", &["--tree", "pages"]);
    let taken = s.starts("521 T03", &["--tree", "pages2"]).0;
    assert_eq!(taken.as_deref(), Ok("pages2"));
    let _ = s.starts("none: a trial of the judge", &["--tree", "pages"]);
    assert_eq!(s.claims(), ["521 T03 pages2"]);
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_resumed_session_stands_by_its_tree_s_claims_unless_another_took_them_since() {
    let s = Site::new("claims-resumed");
    let _ = s.starts("521 T03", &["--tree", "pages"]);
    s.ran_in("pages", "sid-3");
    let resume = ["resume:sid-3:/b.md"];
    assert_eq!(s.asks(&resume).0.as_deref(), Ok("pages"));
    assert_eq!(s.claims(), ["521 T03 pages"]);
    let _ = s.starts("521 T03", &["--tree", "pages2"]);
    s.runs("pages2", 2);
    let (got, said) = s.asks(&resume);
    assert_eq!(got, Err(2));
    assert!(said.contains("521 T03 (pages2)"), "{said}");
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_record_that_cannot_be_written_starts_nothing() {
    let s = Site::new("claims-unwritten");
    let lane = karo_text::names::lane_dir(&s.main.join(".git"));
    std::fs::create_dir_all(lane.join(TAKEN)).unwrap();
    let (got, said) = s.starts("521 T03", &[]);
    assert_eq!(got, Err(2));
    assert!(said.contains(TAKEN), "{said}");
}
