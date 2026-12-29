// A category's hold: which tasks it takes, what stands, what is recorded, and what the lists say of it.

use super::*;
use crate::pool_hold;
use karo_os::tempdir::TempDir;

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The settings of the clone at `root`: the research switch and the map's knob at these states.
fn switched(root: &Path, research: &str, map: &str) {
    let v = json!({
        "research": {"state": research, "why": "the GM's words", "utc": "2026-12-25T19:17:29Z"},
        "map-work": {"state": map, "why": "tooling first", "utc": "2026-12-17T00:00:00Z"},
    });
    karo_os::testkit::knobs::write(root, &v.to_string());
}

fn task(root: &Path, id: &str, fields: &str) {
    let dir = match id.strip_prefix('F').and_then(|i| i.split_once('.')) {
        Some((f, _)) => format!("specs/open/features/{f}-x/tasks"),
        None => "specs/open/standalone-tasks".to_owned(),
    };
    let text = format!("---\nid: {id}\ntitle: the work\n{fields}---\n");
    put(root, &format!("{dir}/{id}.md"), &text);
}

// A clone with a task of each sort, both switches open, and its common directory.
fn clone(tag: &str) -> (TempDir, std::path::PathBuf) {
    let root = TempDir::new(&format!("category-{tag}"));
    let common = root.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    switched(&root, "open", "on");
    task(
        &root,
        "S1",
        "type: Research\nkind: docs/tooling\nresearch: sources\n",
    );
    task(
        &root,
        "S2",
        "type: Research\nkind: local/tooling\nresearch: rendering\n",
    );
    task(
        &root,
        "S3",
        "type: Research, Map\nkind: docs/map\nresearch: rendering\n",
    );
    task(
        &root,
        "S4",
        "type: Lane, Map\nkind: local/map\nresearch: physical\n",
    );
    task(
        &root,
        "F417.T5",
        "type: Rule text, Map\nresearch: physical, sources\n",
    );
    task(&root, "F417.T6", "type: Map\n");
    task(&root, "S7", "type: Check, Map\nkind: local/tooling\n");
    (root, common)
}

fn named(name: &str) -> Category {
    Category {
        name: name.to_owned(),
        reason: "tokens cost".to_owned(),
        utc: "t".to_owned(),
        goes_on: false,
    }
}

fn covered(common: &Path, name: &str) -> Vec<String> {
    let all = held(common);
    let of = all.iter().find(|h| h.name == name);
    let covers = of.and_then(|h| h.covers.as_ref());
    covers.map_or_else(Vec::new, |c| c.tasks.iter().cloned().collect())
}

// Catches a switch that holds no task, a fix of the research tools or work on the record (S3) held with either, a search taken by the
// map's hold, and a task filed after the throw left out.
// Asserts RESEARCH_WAITS_ON_SWITCH.tasks_passed_over.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn each_switch_holds_its_own_tasks_and_one_filed_later() {
    let (root, common) = clone("switches");
    assert_eq!(pool_hold::read(&common), []);
    switched(&root, "deferred", "off");
    let research = ["417 T5", "standalone S1"];
    assert_eq!(covered(&common, RESEARCH), research);
    assert_eq!(covered(&common, MAP), ["417 T6", "standalone S4"]);
    task(&root, "S8", "type: Research\nresearch: sources\n");
    let all = pool_hold::read(&common);
    let hold = pool_hold::holding(&all, "standalone S8").unwrap();
    assert_eq!(
        hold.said("held", ""),
        "the category research is on hold (the GM's words; make research-open REASON= lifts it)"
    );
    assert!(pool_hold::holding(&all, "standalone S2").is_none());
    assert_eq!(
        waiting(&common),
        [(RESEARCH.to_owned(), 3), (MAP.to_owned(), 2)]
    );
    // a hold of its own is said before its category's, and nothing is written for the category
    let own = ["standalone S8".to_owned()];
    pool_hold::set(&common, &own, "its own reason", "t").unwrap();
    let all = pool_hold::read(&common);
    let hold = pool_hold::holding(&all, "standalone S8").unwrap();
    assert_eq!(hold.reason, "its own reason");
    assert_eq!(pool_hold::recorded(&common).len(), 1);
    switched(&root, "open", "on");
    assert_eq!(pool_hold::read(&common).len(), 1);
}

// Catches research held by an entry of another state or by a record that does not read or is gone, each of which leaves it open.
// Asserts RESEARCH_WAITS_ON_SWITCH.tasks_passed_over.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn research_is_held_by_its_switch_put_off_alone() {
    let (root, common) = clone("states");
    switched(&root, "deferred", "on");
    let all = standing(&common);
    let said = (
        all[0].name.as_str(),
        all[0].reason.as_str(),
        all[0].utc.as_str(),
    );
    assert_eq!(said, (RESEARCH, "the GM's words", "2026-12-25T19:17:29Z"));
    switched(&root, "later", "on");
    assert_eq!(standing(&common), []);
    karo_os::testkit::knobs::write(&root, "not a table");
    assert_eq!(standing(&common), []);
    std::fs::remove_file(root.join(karo_text::settings_file::SWITCHES)).unwrap();
    assert_eq!(standing(&common), []);
}

// Catches a category that takes the wrong tasks, one held twice standing twice, and a lift that leaves it or takes another.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn a_recorded_category_holds_its_type_domain_or_feature_until_it_is_lifted() {
    let (_root, common) = clone("recorded");
    let all = ["type:Lane", "/tooling", "F417"].map(named);
    set(&common, &all).unwrap();
    assert_eq!(covered(&common, "type:Lane"), ["standalone S4"]);
    let tools = ["standalone S1", "standalone S2", "standalone S7"];
    assert_eq!(covered(&common, "/tooling"), tools);
    assert_eq!(covered(&common, "F417"), ["417 T5", "417 T6"]);
    let again = Category {
        reason: "a later reason".to_owned(),
        goes_on: true,
        ..named("F417")
    };
    set(&common, std::slice::from_ref(&again)).unwrap();
    assert_eq!(recorded(&common).len(), 3);
    assert_eq!(recorded(&common)[2], again);
    // its work at hand goes on, so a tree held for it is not kept back
    let at_work = pool_hold::read_at_work(&common);
    assert!(pool_hold::holding(&at_work, "417 T5").is_none());
    assert!(pool_hold::holding(&at_work, "standalone S4").is_some());
    let words = |w: &[&str]| w.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    assert_eq!(clear(&common, &words(&["/map"])).unwrap(), words(&[]));
    let lifted = clear(&common, &words(&["/tooling", "F417"])).unwrap();
    assert_eq!(lifted, ["/tooling", "F417"]);
    clear(&common, &words(&["type:Lane"])).unwrap();
    assert!(!common.join(FILE).exists());
    std::fs::write(common.join(FILE), "{torn").unwrap();
    assert_eq!(standing(&common), []);
    let gone = common.join("no/such");
    assert!(set(&gone, &all).unwrap_err().contains(FILE));
}

// Catches a word read as a category it does not name, and a switch's own category given a second record.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn a_category_is_named_by_its_type_its_domain_or_its_feature() {
    assert_eq!(
        parse("type:rule-text, type:speed-up /map F417 F417").unwrap(),
        ["type:Rule text", "type:Speed-up", "/map", "F417"]
    );
    let no = |w: &str| parse(w).unwrap_err();
    assert!(no("research").contains("make research-deferred"));
    assert!(no("map").contains("SET=map-work=off"));
    assert!(no("type:Nothing").contains("is no type of work"));
    assert!(no("/no").contains("/no is no category: give type:<type>"));
    assert!(no("417").contains("417 is no category"));
    assert!(no(" ").contains("no category named"));
}

// Catches a hold that says nothing of the builder at work on one of its tasks, and a long reason that fills the screen.
// Asserts RESEARCH_WAITS_ON_SWITCH.work_ends_at_its_page.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn the_lines_say_the_count_the_lift_and_what_is_at_work() {
    let (root, common) = clone("lines");
    let tree = |name: &str, feature: &str, task: &str| builder_pool::Tree {
        tree: root.join(name),
        feature: feature.to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    let trees = [tree("b1", "standalone", "S1"), tree("b2", "417-x", "T6")];
    builder_pool::write(&common, &trees).unwrap();
    switched(&root, "deferred", "on");
    let long = Category {
        reason: "word ".repeat(60),
        goes_on: true,
        ..named("F417")
    };
    set(&common, &[long]).unwrap();
    let said = lines(&common, &held(&common));
    let expected = format!(
        "on hold: research since 2026-12-25T19:17:29Z, 2 open tasks wait, one filed later too - the GM's words (make research-open REASON= lifts it)\n  \
         at work: b1 (standalone S1) - finishes and hands in, and is not started again where it stops short\n  \
         a page session that searches ends its page and hands in; its queue starts no other\n\
         on hold: F417 since t, 2 open tasks wait, one filed later too - {}... (make pool-hold CLEAR=1 CATEGORY=F417 lifts it)\n  \
         at work: b2 (417-x T6) - goes on, started again where it stops short\n",
        "word ".repeat(32).trim_end()
    );
    assert_eq!(said, expected);
}

// Catches a reading kept past its commit, and one that misses a task filed on `staging` alone.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
// Asserts RESEARCH_WAITS_ON_SWITCH.tasks_passed_over.
#[test]
fn the_open_tasks_are_read_at_staging_and_kept_for_its_commit() {
    let (root, common) = clone("staging");
    std::fs::remove_dir(&common).unwrap();
    let git = |words: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let mut cmd = std::process::Command::new("git");
        let done = cmd.arg("-C").arg(&*root).args(who).args(words).output();
        assert!(done.unwrap().status.success(), "{words:?}");
    };
    let filed = |id: &str| {
        task(&root, id, "type: Lane\n");
        git(&["add", "-A"]);
        git(&["commit", "-qm", id]);
        git(&["branch", "-f", "staging"]);
        std::fs::remove_file(root.join(format!("specs/open/standalone-tasks/{id}.md"))).unwrap();
        git(&["commit", "-qam", "gone"]);
    };
    git(&["init", "-q", "-b", "main"]);
    filed("S20");
    let names = || -> Vec<String> { open_tasks(&common).into_iter().map(|w| w.name).collect() };
    let first = names();
    assert!(first.contains(&"standalone S20".to_owned()), "{first:?}");
    // served from the kept reading while `staging` stands
    let file = common.join(KEPT);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("standalone S20", "standalone S99")).unwrap();
    assert!(names().contains(&"standalone S99".to_owned()));
    // Would catch: each reader of the holds in a ranking asking git for itself where `staging` stands
    let ranking = karo_os::ref_tips::Reading::begin();
    assert_eq!(names(), names());
    filed("S21");
    assert!(names().contains(&"standalone S99".to_owned()));
    drop(ranking);
    let next = names();
    assert!(next.contains(&"standalone S21".to_owned()), "{next:?}");
    assert!(!next.contains(&"standalone S99".to_owned()));
}
