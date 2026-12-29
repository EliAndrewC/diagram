// What a start may say it works on, and the claims made for a tree.

use std::path::PathBuf;

use karo_text::layout::Layout;
use karo_text::names::lane_dir;

use super::{claim, claimed, read, work, Work};

const TAKEN: &str = "taken.txt";

fn briefs(of: &[&str]) -> Vec<String> {
    of.iter().map(|b| (*b).to_owned()).collect()
}

// Catches a form of naming a task that the record would hold under another name than the runner's.
// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn tasks_are_read_in_every_form_they_are_written_in() {
    let read = |t: &str| work(t, &briefs(&["a.md"]));
    let two = Ok(Work::Tasks(briefs(&["521 T03", "521 T04a"])));
    for form in [
        "521 T03 T04a",
        "521 T03, 521 T04a",
        "F521.T03 F521.T04a",
        "521:T03,T04a",
    ] {
        assert_eq!(read(form), two, "{form}");
    }
    let of_two = Ok(Work::Tasks(briefs(&[
        "521 T03",
        "518 T09",
        "standalone S118",
    ])));
    assert_eq!(read("521 T03, 518 T09, S118"), of_two);
    for form in ["T03", "521", "521 T", "the reply", ","] {
        let refused = read(form).unwrap_err().contains("names no tasks");
        assert!(refused, "{form}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_start_on_no_task_gives_its_reason_and_a_resumed_one_alone_says_nothing() {
    let read = |t: &str, b: &[&str]| work(t, &briefs(b));
    assert_eq!(
        read("none: a trial of the judge", &["a.md"]),
        Ok(Work::Tasks(Vec::new()))
    );
    for short in ["none", "none:", "none: trial"] {
        assert!(read(short, &["a.md"])
            .unwrap_err()
            .contains("needs its reason"));
    }
    assert_eq!(read("", &["resume:s:a.md"]), Ok(Work::Resumed));
    for unsaid in [&["a.md"][..], &["resume:s:a.md", "b.md"], &[]] {
        assert!(read(" ", unsaid).unwrap_err().contains("say which tasks"));
    }
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_line_that_is_no_claim_is_none() {
    assert_eq!(
        claimed("521 T03 pages8 x"),
        Some(("521 T03".to_owned(), "pages8"))
    );
    assert_eq!(claimed("521 T03"), None);
}

// A clone's record in a scratch folder, and the starts made on it.
struct Site(karo_os::tempdir::TempDir);

impl Site {
    // The tree `tree` asked for on `work`, `live` the trees at work, `filed` whether its own work is all on `staging`.
    fn starts(
        &self,
        tree: &str,
        work: &Work,
        live: &[&str],
        filed: bool,
    ) -> Result<PathBuf, String> {
        let layout = Layout::of(&self.0).unwrap();
        let live = || live.iter().map(PathBuf::from).collect();
        let take = || Ok((PathBuf::from(tree), String::new()));
        claim(&layout, TAKEN, work, "now", &live, &take, &|_| filed).map(|(t, _)| t)
    }

    fn claims(&self) -> String {
        read(&self.0.join(".git"), TAKEN)
    }
}

fn site(tag: &str) -> Site {
    let dir = karo_os::tempdir::TempDir::new(tag);
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    Site(dir)
}

fn on(tasks: &[&str]) -> Work {
    Work::Tasks(briefs(tasks))
}

// Catches a task given to two live trees, and a claim lost or kept wrongly as its tree takes further work.
// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_task_is_one_live_tree_s_and_a_filed_tree_s_old_claims_go() {
    let s = site("taken-claims");
    assert_eq!(s.claims(), "");
    s.starts("/w/a", &on(&["521 T03", "521 T04"]), &[], true)
        .unwrap();
    let said = s
        .starts("/w/b", &on(&["521 T04"]), &["/w/a"], true)
        .unwrap_err();
    let held = said.contains("not on staging yet: 521 T04 (a) - leave");
    assert!(held, "{said}");
    // its tree still holds unfiled work: what it had stands beside the new, each once
    s.starts("/w/a", &on(&["521 T04"]), &["/w/a"], false)
        .unwrap();
    assert_eq!(s.claims(), "521 T03 a now\n521 T04 a now\n");
    // a resumed session writes nothing, and is refused where a live tree has taken its task since
    s.starts("/w/a", &Work::Resumed, &["/w/a"], true).unwrap();
    s.starts("/w/b", &on(&["521 T03"]), &[], true).unwrap();
    assert!(s.starts("/w/a", &Work::Resumed, &["/w/b"], true).is_err());
    s.starts("/w/a", &on(&[]), &[], true).unwrap();
    assert_eq!(s.claims(), "521 T03 b now\n");
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn no_tree_is_given_where_the_record_cannot_be_written_or_none_is_to_be_had() {
    let s = site("taken-unwritten");
    let layout = Layout::of(&s.0).unwrap();
    let none = || Err("no tree".to_owned());
    let got = claim(&layout, TAKEN, &on(&[]), "now", &Vec::new, &none, &|_| true);
    assert_eq!(got.unwrap_err(), "no tree");
    let lane = lane_dir(&s.0.join(".git"));
    std::fs::create_dir_all(lane.join(TAKEN)).unwrap();
    let said = s.starts("/w/a", &on(&["521 T03"]), &[], true).unwrap_err();
    assert!(said.contains(TAKEN), "{said}");
}
