// `l7r-gate task-move` (489 T05): the fill (SC-005), the gather (D8), the rewrite (D6, D7) and a whole move (SC-002's half that is
// the move's: the task's line, section, review record, queue entry, run-list place and map line under its new reference).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_shared::plan_text::task_sections;
use l7r_shared::speckit::archive::request;
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::fill::{assign, limit, units};
use super::rewrite::{self, Moved};
use super::{further_slug, gather, mapped, run, Settings};

fn ids(n: usize) -> Vec<String> {
    (1..=n).map(|k| format!("T{k}")).collect()
}

fn singles(n: usize) -> Vec<Vec<String>> {
    ids(n).into_iter().map(|t| vec![t]).collect()
}

// How many tasks each successor takes.
fn sizes(units: &[Vec<String>], held: &[usize], limit: usize) -> Vec<usize> {
    assign(units, held, limit)
        .unwrap()
        .iter()
        .map(|s| s.iter().map(|u| units[*u].len()).sum())
        .collect()
}

// SC-005: 120 open tasks into a successor holding 10 leave it at 50 and claim further ones holding 50 and 30.
#[test]
fn a_hundred_and_twenty_fill_a_successor_of_ten_to_fifty_then_fifty_and_thirty() {
    assert_eq!(sizes(&singles(120), &[10], limit(50, 100)), [40, 50, 30]);
}

// SC-005: a successor already holding 50 receives none.
#[test]
fn a_successor_holding_fifty_receives_none() {
    assert_eq!(sizes(&singles(120), &[50], limit(50, 100)), [0, 50, 50, 20]);
}

// SC-005, FR-012: with the fill at 150 the cap holds - the successor stops at 99 and a further one takes 31.
#[test]
fn a_fill_past_the_cap_stops_at_the_task_before_it() {
    assert_eq!(limit(150, 100), 99);
    assert_eq!(sizes(&singles(120), &[10], limit(150, 100)), [89, 31]);
}

// D8: a queue entry is one unit, carried whole - a successor stops short of the fill by its size.
#[test]
fn a_queue_entry_moves_whole_into_one_successor() {
    let u = vec![
        vec!["T1".to_owned()],
        vec!["T2".to_owned(), "T3".to_owned()],
        vec!["T4".to_owned()],
    ];
    assert_eq!(sizes(&u, &[0], 2), [1, 2, 1]);
    let big = vec![ids(3)];
    assert!(assign(&big, &[0], 2).unwrap_err().contains("T1,T2,T3"));
}

// D8: the lane's order - the run list's, the queue's, then the boxes' - each task once, an entry's tasks together, only open ones.
#[test]
fn units_come_in_the_lane_s_order() {
    let open = ids(5);
    let run = vec!["T4".to_owned(), "T9".to_owned()];
    let queue = vec![vec!["T2".to_owned(), "T5".to_owned(), "T8".to_owned()]];
    let got = units(&open, &run, &queue);
    let want: Vec<Vec<&str>> = vec![vec!["T4"], vec!["T2", "T5"], vec!["T1"], vec!["T3"]];
    assert_eq!(
        got,
        want.iter()
            .map(|u| u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
            .collect::<Vec<_>>()
    );
}

// D9: a further successor's slug follows the first's number, or starts at 2.
#[test]
fn a_further_successor_s_slug_counts_on_from_the_first() {
    let first = Path::new("specs/489-lane-builder-followups-2");
    assert_eq!(further_slug(first, 1), "lane-builder-followups-3");
    assert_eq!(further_slug(first, 2), "lane-builder-followups-4");
    assert_eq!(
        further_slug(Path::new("specs/490-procedures"), 1),
        "procedures-2"
    );
}

fn moved(pairs: &[(&str, &str, &str)]) -> Moved {
    pairs
        .iter()
        .map(|(o, f, n)| ((*o).to_owned(), ((*f).to_owned(), (*n).to_owned())))
        .collect()
}

// D6: a bare reference that moved reads as its new one, one that did not as the closing feature's; qualified ones and decision ids
// stay; a line from an earlier move reads its bare references in its origin.
#[test]
fn bare_references_are_qualified() {
    let m = moved(&[("T5", "489", "T07")]);
    let got = rewrite::qualify(
        "after T5 and T6, not 470 T5 nor 470:T5 nor T5-D1",
        "477",
        "477",
        &m,
    );
    assert_eq!(
        got,
        "after 489 T07 and 477 T6, not 470 T5 nor 470:T5 nor T5-D1"
    );
    assert_eq!(rewrite::qualify("T5", "470", "477", &m), "470 T5");
    assert_eq!(rewrite::origin("- [ ] T9 (470 T86) title", "477"), "470");
    assert_eq!(rewrite::origin("- [ ] T9 title (470 T86)", "477"), "477");
    let line = rewrite::box_line(
        "- [ ] T9 [kind: local/tooling] after T5\n      research: rendering\n",
        "T9",
        "T08",
        "477",
        &m,
    );
    assert_eq!(line, "- [ ] T08 (moved from 477 T9) [kind: local/tooling] after 489 T07\n      research: rendering\n");
}

// D4: a section's headings renumbered, its body's references qualified.
#[test]
fn a_section_s_headings_are_renumbered() {
    let m = moved(&[("T5", "489", "T07")]);
    let sec = "### T5 (why: T6)\n\nbody names T5 and T6\n\n### T5 Approach (checklist part A)\n\nT50 stays bare-qualified\n";
    let got = rewrite::section(sec, "T5", "T07", "477", "477", &m);
    let want = "### T07 (why: 477 T6)\n\nbody names 489 T07 and 477 T6\n\n### T07 Approach (checklist part A)\n\n477 T50 stays bare-qualified\n";
    assert_eq!(got, want);
}

// D7: a current review moves to the new digest with its decisions renumbered; a stale one keeps its old digest.
#[test]
fn a_review_record_moves_with_its_task() {
    let entry = json!({"section_sha256": "old", "verdict": "CLEAR", "decisions": [{"id": "T5-D1"}, {"id": "T50-D2"}]});
    let r = rewrite::record(&entry, "477 T5", "T5", "T07", "old", "new");
    assert_eq!(r["section_sha256"], "new");
    assert_eq!(r["decisions"][0]["id"], "T07-D1");
    assert_eq!(r["decisions"][1]["id"], "T50-D2");
    assert_eq!(
        r["moved_from"],
        json!({"task": "477 T5", "section_sha256": "old"})
    );
    let stale = rewrite::record(&entry, "477 T5", "T5", "T07", "other", "new");
    assert_eq!(stale["section_sha256"], "old");
    assert_eq!(stale["decisions"][0]["id"], "T5-D1");
}

// D6: a queue entry's tasks renumbered, its waits qualified (bare in the same successor), a done wait dropped and said.
#[test]
fn a_queue_entry_is_rewritten() {
    let m = moved(&[
        ("T5", "489", "T07"),
        ("T6", "489", "T08"),
        ("T7", "500", "T01"),
    ]);
    let got = rewrite::queue_entry(
        "T5,T6 build crates=- files=- waits=T7,T3,GM,T6 note=after T7",
        "489",
        "477",
        &m,
    );
    assert_eq!(got, "T07,T08 build crates=- files=- waits=500:T01,GM,T08 note=after 500 T01; waits on 477 T3 dropped: done at the move");
    let got = rewrite::queue_entry("T5 build waits=T3", "489", "477", &m);
    assert_eq!(
        got,
        "T07 build note=waits on 477 T3 dropped: done at the move"
    );
}

// D5: the map refuses a line that would close a loop.
#[test]
fn the_map_refuses_a_loop() {
    let map = "489 T07\t477 T5\t2026-12-16\n";
    assert!(
        mapped(map, &[("477 T5".to_owned(), "489 T07".to_owned())], "d")
            .unwrap_err()
            .contains("loop")
    );
    let ok = mapped(
        "",
        &[("477 T5".to_owned(), "489 T07".to_owned())],
        "2026-12-17",
    )
    .unwrap();
    assert_eq!(ok, "477 T5\t489 T07\t2026-12-17\n");
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

const SPLIT: &str = "<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->\n";

// D8: every part file read - a duplicate box carried once, a box whose copies differ refused by name, an open box in an unlisted part
// whose task is archived refused, the GM review box no task.
#[test]
fn the_gather_reads_every_part_and_refuses_what_it_cannot_place() {
    let dir = TempDir::new("task-move-gather");
    let d = dir.join("specs/9001-x");
    put(
        &d.join("tasks/01-t01.md"),
        "- [ ] T01 one\n      research: rendering\n",
    );
    put(
        &d.join("tasks/02-stale.md"),
        "- [ ] T01 one\n      research: rendering\n- [ ] T03 three\n",
    );
    let index = format!("# Tasks\n\n{SPLIT}- `tasks/01-t01.md`\n<!-- the open tasks' parts end here: a task below it was filed since the last split -->\n\n- [ ] T02 two\n- [ ] GM review\n");
    put(&d.join("tasks.md"), &index);
    let found = gather::gather(&d, "");
    let open: Vec<&str> = found.open.iter().map(|b| b.id.as_str()).collect();
    assert!(found.refused.is_empty());
    assert!(open.contains(&"T01") && open.contains(&"T02") && open.contains(&"T03"));
    assert_eq!(open.iter().filter(|t| **t == "T01").count(), 1);
    assert_eq!(found.copies["T1"].len(), 2);
    let archived = gather::gather(&d, "- [x] T03 three\n");
    assert!(archived
        .refused
        .iter()
        .any(|r| r.contains("tasks/02-stale.md:3 T03")));
    put(&d.join("tasks/02-stale.md"), "- [ ] T01 one, edited\n");
    let differs = gather::gather(&d, "");
    assert!(differs
        .refused
        .iter()
        .any(|r| r.contains("tasks/02-stale.md:1 T01") && r.contains("differs")));
}

// A split request's index (477 T294), its two parts beside it in `request/`.
const REQUEST_INDEX: &str = "# Request\n\n<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->\n\n- `request/01-a.md` (30 bytes)\n- `request/02-b.md` (30 bytes)\n\n<!-- the index ends here: a section below it was added since the last split and follows every part -->\n";

const SECTION: &str = "## T02 (why: after T01)\n\nThe approach, naming T01 and T03.\n\n";

// A closing feature 9001 of five open tasks, T02 with a filled section and a current review, T03 and T04 one queue entry, T05 on
// the run list and held, T02 after it; its successor 9002 holding two.
fn world(dir: &TempDir) -> (PathBuf, PathBuf, PathBuf) {
    let root = dir.join("repo");
    let d = root.join("specs/9001-x");
    let to = root.join("specs/9002-y-2");
    put(
        &d.join("tasks.md"),
        "# Tasks\n\n- [x] T01 done\n- [ ] T02 [kind: local/tooling] two, after T01\n      research: rendering\n- [ ] T03 three\n- [ ] T04 four\n- [ ] T05 five\n- [ ] T06 six\n- [ ] GM review\n",
    );
    let plan = format!("# Plan\n\n{SECTION}");
    put(&d.join("plan.md"), &plan);
    let sha = l7r_shared::sha256::hex(task_sections(&plan)["T02"].as_bytes());
    let body = &l7r_shared::plan_text::blocks(&plan)[1].1;
    let block = json!({"sha256": l7r_shared::sha256::hex(body.as_bytes()), "verdict": "CLEAR"});
    let blocks = json!({"# Plan": {"sha256": "x"}, "## T02 (why: after T01)": block});
    let tasks = json!({"T02": {"section_sha256": sha, "verdict": "CLEAR", "decisions": [{"id": "T02-D1"}]}});
    let review = json!({"feature": "9001-x", "tasks": tasks, "blocks": blocks});
    put(&d.join("plan-review.json"), &review.to_string());
    put(
        &d.join("queue.txt"),
        "# the queue\nT03,T04 build crates=- files=- waits=T01,T02\n",
    );
    put(
        &to.join("tasks.md"),
        "# Tasks\n\n- [x] T01 a\n- [ ] T02 b\n- [ ] GM review\n",
    );
    put(&to.join("request.md"), REQUEST_INDEX);
    put(
        &to.join("request/01-a.md"),
        "<!-- Part 1 -->\n\n## A\n\n> a\n",
    );
    put(
        &to.join("request/02-b.md"),
        "<!-- Part 2 -->\n\n## B\n\n> b\n",
    );
    put(&to.join("queue.txt"), "# its queue");
    let common = dir.join("common");
    let hold = json!({"tasks": [{"name": "9001 T05", "reason": "r", "utc": "u"}], "cap": 3, "run": {"tasks": ["9001 T05:2", "9001 T02", "9002 T02"], "kind": {"9001 T05": "local"}}});
    put(&common.join("pool-hold.json"), &hold.to_string());
    (root, d, common)
}

// SC-002's move half and SC-005 in a whole move: the run list's task first, the queue entry whole, the fill (4) met then a further
// successor claimed; each task's line, section, review, queue entry, hold and map line under its new reference; every old box
// ticked; the plan gate's digest found for the moved section.
#[test]
fn a_closing_feature_moves_into_its_successor_and_a_claimed_one() {
    let dir = TempDir::new("task-move-run");
    let (root, d, common) = world(&dir);
    let to = root.join("specs/9002-y-2");
    let claimed: std::cell::RefCell<Vec<String>> = std::cell::RefCell::default();
    let claim = |slug: &str| {
        claimed.borrow_mut().push(slug.to_owned());
        let p = root.join(format!("specs/9003-{slug}"));
        std::fs::create_dir_all(&p).unwrap();
        Ok(p)
    };
    let s = Settings {
        fill: 4,
        cap: 100,
        date: "2026-12-17".into(),
        common: Some(common.clone()),
        open_repairs: Vec::new(),
        claim: &claim,
    };
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    assert_eq!(*claimed.borrow(), ["y-3"]);
    let further = root.join("specs/9003-y-3");
    // 9002 held 2: the run list's T05 and T02 fill it to 4; the queue entry T03,T04 and T06 go to 9003
    assert!(out.contains("9001 T05 -> 9002 T03") && out.contains("9001 T02 -> 9002 T04"));
    assert!(
        out.contains("9001 T03 -> 9003 T01")
            && out.contains("9001 T04 -> 9003 T02")
            && out.contains("9001 T06 -> 9003 T03")
    );
    let tasks = read(&to.join("tasks.md"));
    assert!(
        tasks.contains("- [ ] T04 (moved from 9001 T02) [kind: local/tooling] two, after 9001 T01\n      research: rendering\n- [ ] GM review")
    );
    let plan = read(&to.join("plan.md"));
    let sec = &task_sections(&plan)["T04"];
    let want = "## T04 (why: after 9001 T01)\n\nThe approach, naming 9001 T01 and 9003 T01.\n\n";
    assert_eq!(sec, want);
    let rec: Value = serde_json::from_str(&read(&to.join("plan-review.json"))).unwrap();
    assert_eq!(
        rec["tasks"]["T04"]["section_sha256"],
        l7r_shared::sha256::hex(sec.as_bytes())
    );
    assert_eq!(rec["tasks"]["T04"]["decisions"][0]["id"], "T04-D1");
    let block = &rec["blocks"]["## T04 (why: after 9001 T01)"];
    let body = &l7r_shared::plan_text::blocks(&plan)
        .into_iter()
        .find(|b| b.0.starts_with("## T04"))
        .unwrap()
        .1;
    assert_eq!(block["sha256"], l7r_shared::sha256::hex(body.as_bytes()));
    assert_eq!(block["moved_from"]["task"], "9001 T02");
    // the request whole: the index and every part it names (489 T51)
    assert_eq!(read(&further.join("request.md")), REQUEST_INDEX);
    assert_eq!(request::parts(&further).len(), 2);
    assert_eq!(request::full(&further), request::full(&to));
    assert!(request::full(&further).contains("> a\n## B\n\n> b\n"));
    assert_eq!(read(&further.join("queue.txt")), "T01,T02 build crates=- files=- waits=9002:T04 note=waits on 9001 T01 dropped: done at the move\n");
    assert!(read(&further.join("tasks.md")).contains("- [ ] T03 (moved from 9001 T06) six\n"));
    let old = read(&d.join("tasks.md"));
    assert!(old.contains(
        "- [x] T02 [kind: local/tooling] two, after T01 Withdrawn 2026-12-17: moved to 9002 T04\n"
    ));
    assert!(old.contains("- [ ] GM review") && !old.contains("- [ ] T0"));
    assert_eq!(read(&d.join("queue.txt")), "# the queue\n");
    let hold: Value = serde_json::from_str(&read(&common.join("pool-hold.json"))).unwrap();
    assert_eq!(hold["tasks"][0]["name"], "9002 T03");
    assert_eq!(hold["cap"], 3);
    assert_eq!(
        hold["run"]["tasks"],
        json!(["9002 T03:2", "9002 T04", "9002 T02"])
    );
    assert_eq!(hold["run"]["kind"], json!({"9002 T03": "local"}));
    let map = read(&root.join(super::MAP));
    assert!(map.starts_with("9001 T05\t9002 T03\t2026-12-17\n"), "{map}");
    assert_eq!(map.lines().count(), 5);
}

// 489 T51: a request part that cannot be copied (a directory under a part's name) fails the move, the part named.
#[test]
fn a_request_part_that_cannot_be_copied_is_named() {
    let dir = TempDir::new("task-move-part");
    let (first, further) = (dir.join("specs/9002-y-2"), dir.join("specs/9003-y-3"));
    put(&first.join("request/01-a.md/held"), "x");
    std::fs::create_dir_all(&further).unwrap();
    let e = super::started(&further, &first).unwrap_err();
    assert!(e.contains("specs/9002-y-2/request/01-a.md: "), "{e}");
}

// D8: a box the move cannot place refuses the whole move, nothing written.
#[test]
fn a_refused_move_writes_nothing() {
    let dir = TempDir::new("task-move-refused");
    let (root, d, common) = world(&dir);
    put(&d.join("tasks/09-stale.md"), "- [ ] T01 done\n");
    let before = read(&d.join("tasks.md"));
    let claim = |_: &str| -> Result<PathBuf, String> { Err("no claim".into()) };
    assert!(claim("y-3").is_err());
    let s = Settings {
        fill: 50,
        cap: 100,
        date: "d".into(),
        common: Some(common),
        open_repairs: Vec::new(),
        claim: &claim,
    };
    let err = run(&root, &d, &[root.join("specs/9002-y-2")], &s).unwrap_err();
    assert!(err.contains("tasks/09-stale.md:1 T01"), "{err}");
    assert_eq!(read(&d.join("tasks.md")), before);
    assert!(!root.join(super::MAP).exists());
}

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// The command: its usage, a feature or successor it cannot find, a feature naming none, and a move into the successors the
// closing spec's `**Successors**:` line names.
#[test]
fn the_command_reads_its_successors_from_the_spec() {
    let dir = crate::tests::repo("move-cli");
    let root = crate::tests::root_of(&dir);
    let env = crate::tests::env_of(&[]);
    let cli = |a: &[&str]| super::cli_with(&words(a), &root, &env);
    assert_eq!(cli(&[]).code, 2);
    assert!(cli(&["9404"]).stderr.contains("no single specs/9404*"));
    assert!(cli(&["9001"]).stderr.contains("names no successor"));
    assert!(cli(&["9001", "9405"])
        .stderr
        .contains("for the successor 9405"));
    put(
        &root.join("specs/9002-y/tasks.md"),
        "# Tasks\n\n- [ ] GM review\n",
    );
    let spec = read(&root.join("specs/9001-x/spec.md"));
    put(
        &root.join("specs/9001-x/spec.md"),
        &format!("{spec}\n**Successors**: 9002\n"),
    );
    let moved = cli(&["9001"]);
    assert_eq!(moved.code, 0, "{}", moved.stderr);
    assert!(moved.stdout.contains("-> 9002 T01"), "{}", moved.stdout);
    assert!(read(&root.join(super::MAP)).contains("\t9002 T01\t"));
    put(
        &root.join("specs/9001-x/tasks/01-stale.md"),
        "- [ ] T77 a\n- [ ] T77 b\n",
    );
    assert!(cli(&["9001", "9002"])
        .stderr
        .contains("refused, nothing written"));
    // a successor whose tasks cannot be read raises
    std::fs::remove_file(root.join("specs/9001-x/tasks/01-stale.md")).unwrap();
    put(
        &root.join("specs/9001-x/tasks.md"),
        "# Tasks\n\n- [ ] T90 more\n",
    );
    std::fs::create_dir_all(root.join("specs/9003-w/tasks.md")).unwrap();
    assert_ne!(cli(&["9001", "9003"]).code, 0);
    // a further successor to claim, through the tree's gate - which this fixture lacks, so the claim raises
    let full = (1..=49)
        .map(|n| format!("- [ ] T{n:02} t\n"))
        .collect::<Vec<_>>()
        .concat();
    put(
        &root.join("specs/9006-v/tasks.md"),
        &format!("# Tasks\n\n{full}"),
    );
    put(
        &root.join("specs/9001-x/tasks.md"),
        "# Tasks\n\n- [ ] T90 more\n- [ ] T91 more\n",
    );
    assert!(cli(&["9001", "9006"]).stderr.contains("l7r-gate.sh"));
    // another filing of the feature holding its lock refuses the move
    let wait = crate::tests::env_of(&[("L7R_TASK_ADD_LOCK_WAIT", "0.2")]);
    let held = crate::task_add::lock(&root, &root.join("specs/9001-x"), &env).ok();
    assert!(held.is_some());
    let refused = super::cli_with(&words(&["9001", "9006"]), &root, &wait);
    assert!(refused.stderr.contains("still holds"), "{}", refused.stderr);
    drop(held);
    assert_eq!(super::cli(&[], &root).code, 2);
    assert_ne!(super::cli(&words(&["9001", "9006"]), &root).code, 0);
}

// D9: a further successor claimed through the tree's `l7r-gate.sh claim`, the directory it made found; a claim that made none said.
#[test]
fn a_further_successor_is_claimed_through_the_gate() {
    let dir = TempDir::new("task-move-claim");
    let root = dir.join("repo");
    let gate = root.join("scripts/gates/l7r-gate.sh");
    put(&gate, "#!/bin/sh\n[ \"$3\" = none ] && { echo nothing >&2; exit 2; }\nmkdir -p \"specs/9100-$3\"\n");
    std::process::Command::new("chmod")
        .arg("+x")
        .arg(&gate)
        .status()
        .unwrap();
    std::fs::create_dir_all(root.join("specs")).unwrap();
    assert_eq!(
        super::claim_in(&root, "z-3").unwrap(),
        root.join("specs/9100-z-3")
    );
    assert!(super::claim_in(&root, "none")
        .unwrap_err()
        .contains("made no directory: nothing"));
    assert!(super::claim_in(&dir.join("nowhere"), "z").is_err());
}

// The fill's edges: a named successor left empty still has its list; a review entry with no decisions moves; a done task of a
// moved entry is dropped from it; a map line whose new reference already leads on, but not back, is no loop; the box and the
// section placed in a file with no GM review box and no last newline.
#[test]
fn the_edges_of_the_fill_and_the_rewrite() {
    assert_eq!(assign(&singles(1), &[0, 0], 5).unwrap(), [vec![0], vec![]]);
    let r = rewrite::record(
        &json!({"section_sha256": "old"}),
        "477 T5",
        "T5",
        "T07",
        "old",
        "new",
    );
    assert_eq!(r["section_sha256"], "new");
    let m = moved(&[("T5", "489", "T07")]);
    assert_eq!(
        rewrite::queue_entry("T5,T3 build", "489", "477", &m),
        "T07 build"
    );
    let chain = mapped(
        "489 T07\t490 T01\t2026-12-16\n",
        &[("477 T5".to_owned(), "489 T07".to_owned())],
        "d",
    );
    assert!(chain.unwrap().ends_with("477 T5\t489 T07\td\n"));
    assert_eq!(
        super::with_boxes("# Tasks", "- [ ] T1 a\n"),
        "# Tasks\n- [ ] T1 a\n"
    );
    let joined: Vec<String> = ["", "a\n\n", "a\n", "a"]
        .iter()
        .map(|p| super::appended(p, "S"))
        .collect();
    assert_eq!(joined, ["S", "a\n\nS", "a\n\nS", "a\n\nS"]);
}

// SC-005 in a whole move: a successor already at the fill receives none, every task going to further successors claimed in turn;
// a queue entry larger than the fill refused, nothing written; no hold file, so no run list - the queue's entry first.
#[test]
fn a_full_successor_receives_none_and_an_oversized_entry_is_refused() {
    let dir = TempDir::new("task-move-full");
    let (root, d, _) = world(&dir);
    let common = dir.join("bare-common");
    let to = root.join("specs/9002-y-2");
    let claim = |slug: &str| {
        let p = root.join(format!("specs/9100-{slug}"));
        std::fs::create_dir_all(&p).unwrap();
        Ok(p)
    };
    let one = Settings {
        fill: 1,
        cap: 100,
        date: "d".into(),
        common: Some(common),
        open_repairs: Vec::new(),
        claim: &claim,
    };
    let err = run(&root, &d, &[to.clone()], &one).unwrap_err();
    let want = "task-move: refused, nothing written - the queue entry of T03,T04";
    assert!(err.starts_with(want), "{err}");
    let s = Settings {
        fill: 2,
        cap: 100,
        date: "d".into(),
        common: None,
        open_repairs: Vec::new(),
        claim: &claim,
    };
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    assert!(!out.contains("-> 9002"), "{out}");
    let (first, last) = (
        out.contains("9001 T03 -> 9100 T01"),
        out.contains("9001 T06 -> 9100 T01"),
    );
    assert!(first && last, "{out}");
    assert_eq!(
        read(&to.join("tasks.md")),
        "# Tasks\n\n- [x] T01 a\n- [ ] T02 b\n- [ ] GM review\n"
    );
    assert!(root.join("specs/9100-y-5/tasks.md").is_file());
}

// D6 over the references a record or a trigger writes (T05's closing half): `477-T5` (an ask's trigger) and `plan:477-x#T5` (a
// plan unit) are qualified already; an earlier move's old reference read after the line's leading tags too.
#[test]
fn a_trigger_s_and_a_unit_s_references_are_not_bare() {
    let m = moved(&[("T5", "489", "T07")]);
    let got = rewrite::qualify("ask:tier-477-T5-stuck plan:477-x#T5 T5", "477", "477", &m);
    assert_eq!(got, "ask:tier-477-T5-stuck plan:477-x#T5 489 T07");
    // a number that ends a word is no feature: the second of `T4 T5` and of `T04-T05` bare too (before, left unqualified)
    let got = rewrite::qualify("T4 T5, T04-T05, 477 T5, x7 T5", "477", "477", &m);
    assert_eq!(got, "477 T4 489 T07, 477 T04-489 T07, 477 T5, x7 489 T07");
    assert_eq!(
        rewrite::origin("- [ ] T9 [bugfix] (470 T86) title", "477"),
        "470"
    );
    assert_eq!(
        rewrite::origin("- [ ] T9 [bugfix] title (470 T86)", "477"),
        "477"
    );
}

// D5 through the map's reader (489 T04's note): a map that does not read refuses the move before anything is written, and so does
// a line that would close a loop.
#[test]
fn a_map_that_does_not_read_or_would_loop_refuses_the_move_before_any_write() {
    let dir = TempDir::new("task-move-map-refused");
    let (root, d, common) = world(&dir);
    let to = root.join("specs/9002-y-2");
    let before = (read(&d.join("tasks.md")), read(&to.join("tasks.md")));
    let claim = |_: &str| -> Result<PathBuf, String> { Err("no claim".into()) };
    assert!(claim("y-3").is_err());
    let s = Settings {
        fill: 50,
        cap: 100,
        date: "d".into(),
        common: Some(common),
        open_repairs: Vec::new(),
        claim: &claim,
    };
    put(&root.join(super::MAP), "not a map line\n");
    let err = run(&root, &d, &[to.clone()], &s).unwrap_err();
    let refused =
        err.starts_with("task-move: refused, nothing written - specs/task-map.tsv line 1");
    assert!(refused, "{err}");
    // 9002's next id is T03 and 9001 T05 goes there first: a map line 9002 T03 -> 9001 T05 closes a loop
    put(&root.join(super::MAP), "9002 T03\t9001 T05\t2026-12-01\n");
    let err = run(&root, &d, &[to.clone()], &s).unwrap_err();
    let looped = err.contains("9001 T05 -> 9002 T03 would close a loop");
    assert!(looped, "{err}");
    assert_eq!(
        (read(&d.join("tasks.md")), read(&to.join("tasks.md"))),
        before
    );
    assert_eq!(
        read(&root.join(super::MAP)),
        "9002 T03\t9001 T05\t2026-12-01\n"
    );
    assert!(mapped("x", &[], "d").is_err());
    assert_eq!(
        mapped("9002 T03\t9001 T05\td", &[], "d").unwrap(),
        "9002 T03\t9001 T05\td\n"
    );
}

// D7's last paragraph and D10(a) in a whole move: the rulings and reviews naming a moved task copied into each successor holding
// one, bare references qualified and a `moved_from` added, the old lines kept; a line naming no moved task left; the open repair
// entries naming a moved task renamed to its successor, an answered one, another feature's and one naming none left.
#[test]
fn a_moved_task_s_rulings_reviews_and_open_repairs_go_with_it() {
    let dir = TempDir::new("task-move-records");
    let (root, d, common) = world(&dir);
    let to = root.join("specs/9002-y-2");
    let arbiter = [
        json!({"unit": "spec-fidelity|plan:9001-x#T02", "ruling": "continue", "why": "T02 waits on T01", "tags": ["T02", 3]}),
        json!({"trigger": "ask:tier-9001-T03-stuck", "why": "and 9001 T05 too"}),
        json!({"fix_of": "ask:x", "task": "9001 T01", "note": "done work"}),
    ];
    let lines = arbiter
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<Vec<_>>()
        .concat();
    put(
        &d.join("arbiter.jsonl"),
        &format!("{lines}not json\n[\"T02\"]\n"),
    );
    put(
        &d.join("gm-review.jsonl"),
        &format!("{}\n", json!({"question": "hold T06?", "status": "kept"})),
    );
    put(&to.join("arbiter.jsonl"), "{\"own\": 1}");
    let repairs = [
        json!({"repair": "r1", "feature": "9001-x", "tasks": ["T02", "T03", "T01", "9001:T05", "7:T1"]}),
        json!({"repair": "r2", "feature": "9001-x", "tasks": ["T02"]}),
        json!({"repair": "r3", "feature": "9005-z", "tasks": ["T02"]}),
        json!({"repair": "r4", "feature": "9001-x", "tasks": ["T01"]}),
    ];
    let text = repairs
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<Vec<_>>()
        .concat();
    put(&common.join("l7r-lane/repairs.jsonl"), &text);
    let claim = |slug: &str| {
        let p = root.join(format!("specs/9003-{slug}"));
        std::fs::create_dir_all(&p).unwrap();
        Ok(p)
    };
    let s = Settings {
        fill: 4,
        cap: 100,
        date: "2026-12-17".into(),
        common: Some(common.clone()),
        open_repairs: ["r1", "r3", "r4"]
            .map(|id| l7r_shared::builder_queue::repairs::Repair {
                id: id.into(),
                ..Default::default()
            })
            .into(),
        claim: &claim,
    };
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    let said = out.contains("4 ruling and review lines copied, 1 open repairs renamed");
    assert!(said, "{out}");
    let rows = |p: &Path| -> Vec<Value> {
        read(p)
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    };
    let further = root.join("specs/9003-y-3");
    // 9002 took T05 (T03) and T02 (T04); 9003 T03 (T01), T04 (T02) and T06 (T03)
    let ours = rows(&to.join("arbiter.jsonl"));
    assert_eq!(ours.len(), 3, "{ours:?}");
    assert_eq!(ours[0], json!({"own": 1}));
    assert_eq!(ours[1]["unit"], "spec-fidelity|plan:9001-x#T02");
    assert_eq!(ours[1]["why"], "9002 T04 waits on 9001 T01");
    assert_eq!(ours[1]["tags"], json!(["9002 T04", 3]));
    assert_eq!(
        ours[1]["moved_from"],
        json!({"feature": "9001-x", "tasks": ["9001 T02"]})
    );
    assert_eq!(
        ours[2]["moved_from"]["tasks"],
        json!(["9001 T03", "9001 T05"])
    );
    let theirs = rows(&further.join("arbiter.jsonl"));
    assert_eq!(theirs.len(), 1);
    assert_eq!(theirs[0]["trigger"], "ask:tier-9001-T03-stuck");
    let reviews = rows(&further.join("gm-review.jsonl"));
    assert_eq!(reviews[0]["question"], "hold 9003 T03?");
    // 489 T27: a GM question's copy names its old row, which a `waits=GM:<old>#<row>` reads it by
    assert_eq!(reviews[0]["moved_from"]["row"], 0);
    assert!(!to.join("gm-review.jsonl").exists());
    assert_eq!(read(&d.join("arbiter.jsonl")).lines().count(), 5);
    let after = rows(&common.join("l7r-lane/repairs.jsonl"));
    assert_eq!(after[0]["feature"], "9002-y-2");
    assert_eq!(
        after[0]["tasks"],
        json!(["T04", "9003:T01", "9001:T01", "T03", "7:T1"])
    );
    assert_eq!(after[0]["moved_from"]["feature"], "9001-x");
    assert_eq!(&after[1..], &repairs[1..]);
}

// 489 T36 (SC-003's clone): a round arbiter's tooling fix made before the move stands made in the successor its ruling is copied into,
// the closing feature's directory gone - its done row named no moved task and stayed behind, so 489 and 490 read two fixes of 477
// and 485 as open and the scheduler held 18 of their tasks. A fix pending on a task ticked in the closing feature is done there
// too; one open at the move stays open.
#[test]
fn a_fix_made_before_the_move_stands_made_in_the_successor() {
    use l7r_gate_reviews::reviews::closing::open_fixes;
    let dir = TempDir::new("task-move-fixes");
    let (root, d, _) = world(&dir);
    let to = root.join("specs/9002-y-2");
    let ruling = |t: &str| json!({"trigger": t, "why": "T02 is held", "tooling_fix": "mend it", "fix": "open"});
    let rows = [
        ruling("ask:made"),
        json!({"fix_of": "ask:made", "status": "done", "note": "mended"}),
        ruling("ask:ticked"),
        json!({"fix_of": "ask:ticked", "status": "pending", "note": "mended", "task": "9001 T01"}),
        ruling("ask:open"),
        json!({"trigger": "ask:left", "why": "no task named", "tooling_fix": "mend it", "fix": "open"}),
        json!({"fix_of": "ask:left", "status": "done"}),
    ];
    let lines: String = rows.iter().fold(String::new(), |mut folded, v| {
        let _ = writeln!(folded, "{v}");
        folded
    });
    put(&d.join("arbiter.jsonl"), &lines);
    let open = |d: &Path| -> Vec<String> { open_fixes(d).into_iter().map(|(t, _)| t).collect() };
    assert_eq!(open(&d), ["ask:open"]);
    let s = Settings {
        fill: 50,
        cap: 100,
        date: "2026-12-18".into(),
        common: None,
        open_repairs: Vec::new(),
        claim: &|_: &str| Err("no further successor".to_owned()),
    };
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    assert!((s.claim)("x").is_err());
    std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(open(&to), ["ask:open"], "{out}");
    assert!(!read(&to.join("arbiter.jsonl")).contains("ask:left"));
}
