// A page's edits and flags kept in its own file: what a call on the page is given, and what a round's reset leaves there.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{lists_path, take_lists, PAGE_LISTS};
use crate::checks::handle::handle;
use crate::checks::store::save_state;
use crate::checks::{load, save};
use l7r_os::tempdir::{Held, TempDir};

const NOTE: &str = "0105.drawing#bath";
const PAGE: &str = "research/questions/0105-x.html";

fn pages(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| (*s).to_owned()).collect()
}

// Would catch a list left in the state, a page given another's, a reset or a passed footnote that the file brings back, and what an
// earlier build's state still holds taking the place of all its page's file says.
#[test]
fn a_pages_lists_stand_in_its_own_file_and_are_replaced_whole() {
    let held = TempDir::new("lists-moved");
    let path = held.path().join("checks-open.json");
    let old = json!({"rounds": {"u": 1}, "edits": {"q:0105": [["p", "a", "b"]], "q:0106": []},
        "flags": {NOTE: {"n": 1}, "0105#sauna": {"n": 2}, "0107#x": {"n": 1}}, "dispatches": {}});
    save_state(&path, &mut old.clone(), 0.0).unwrap();
    assert_eq!(load(&path), json!({"rounds": {"u": 1}, "dispatches": {}}));
    let file = lists_path(&path, "q:0105");
    let whole = json!({"edits": {"q:0105": [["p", "a", "b"]]}, "flags": {NOTE: {"n": 1}, "0105#sauna": {"n": 2}}});
    assert_eq!(load(&file), whole);
    assert_eq!(
        load(&lists_path(&path, "q:0107")),
        json!({"flags": {"0107#x": {"n": 1}}})
    );
    // a call on the page resets its edits and drops a flag; asking for the page again does not bring them back
    let mut state = load(&path);
    take_lists(&path, &mut state, &pages(&["q:0105", "q:none"]));
    assert_eq!(state["flags"], whole["flags"]);
    state["edits"]["q:0105"] = json!([]);
    state["flags"].as_object_mut().unwrap().shift_remove(NOTE);
    take_lists(&path, &mut state, &pages(&["q:0105"]));
    save_state(&path, &mut state, 0.0).unwrap();
    assert_eq!(load(&path), json!({"rounds": {"u": 1}, "dispatches": {}}));
    let left = json!({"edits": {"q:0105": []}, "flags": {"0105#sauna": {"n": 2}}});
    assert_eq!(load(&file), left);
    assert!(!lists_path(&path, "q:none").exists());
    // an older guard, which sees no lists, adds a flag of its own
    let mut older = json!({"flags": {NOTE: {"n": 1}}});
    save_state(&path, &mut older, 0.0).unwrap();
    assert_eq!(load(&file), whole_with(&left, NOTE));
}

fn whole_with(lists: &Value, note: &str) -> Value {
    let mut all = lists.clone();
    all["flags"][note] = json!({"n": 1});
    all
}

// Would catch a page's file written again by a call that changed nothing of it: an exchanged file is a new one.
#[test]
fn a_page_whose_lists_stand_is_not_written() {
    use std::os::unix::fs::MetadataExt as _;
    let held = TempDir::new("lists-same");
    let path = held.path().join("checks-open.json");
    save_state(&path, &mut json!({"flags": {NOTE: {"n": 1}}}), 0.0).unwrap();
    let file = lists_path(&path, "q:0105");
    // held open, so that its inode is not given to a new file
    let kept = std::fs::File::open(&file).unwrap();
    let mut state = json!({});
    take_lists(&path, &mut state, &pages(&["q:0105"]));
    save_state(&path, &mut state, 0.0).unwrap();
    assert_eq!(
        std::fs::metadata(&file).unwrap().ino(),
        kept.metadata().unwrap().ino()
    );
}

// Would catch a list lost where its page's file cannot be written, and the note of the pages taken reaching the disk.
#[test]
fn a_list_that_cannot_be_filed_stays_in_the_state() {
    let held = TempDir::new("lists-unwritable");
    let path = held.path().join("checks-open.json");
    std::fs::write(
        held.path().join(PAGE_LISTS),
        "a file where the directory goes",
    )
    .unwrap();
    let mut state = json!({"edits": {"q:0105": [["p", "a", "b"]]}});
    take_lists(&path, &mut state, &pages(&["q:0105"]));
    save_state(&path, &mut state, 0.0).unwrap();
    assert_eq!(
        load(&path),
        json!({"edits": {"q:0105": [["p", "a", "b"]]}, "dispatches": {}})
    );
}

struct World {
    root: Held<PathBuf>,
    prompt: String,
}

impl World {
    fn new(name: &str) -> Self {
        l7r_os::log::quiet();
        let root = l7r_os::testkit::memory_clone_at(name);
        let manifest = root.join("MANIFEST.md");
        std::fs::write(&manifest, "unit: quote-check:0105.drawing#bath abc\n").unwrap();
        let prompt = format!("Read {}", manifest.display());
        Self { root, prompt }
    }
    fn state(&self) -> PathBuf {
        self.root.join(".git/checks-open.json")
    }
    fn lists(&self) -> Value {
        load(&lists_path(&self.state(), "q:0105"))
    }
    fn send(&self, tid: &str) {
        let ask = json!({"cwd": *self.root, "tool_name": "Agent", "tool_use_id": tid,
            "tool_input": {"subagent_type": "quote-check", "prompt": self.prompt}});
        assert_eq!(handle("dispatch", &ask, Some(1000.0)), "");
    }
    fn launch(&self, tid: &str) {
        let done = json!({"cwd": *self.root, "tool_name": "Agent", "tool_use_id": tid, "tool_input": {},
            "tool_response": {"status": "async_launched", "agentId": format!("ag-{tid}")}});
        assert_eq!(handle("launched", &done, Some(1000.0)), "");
    }
    fn end(&self, agent: &str, transcript: &Path, reply: &str) {
        let stop = json!({"cwd": *self.root, "agent_id": agent, "agent_type": "quote-check",
            "agent_transcript_path": transcript, "last_assistant_message": reply});
        assert_eq!(handle("returned", &stop, Some(1001.0)), "");
    }
    fn edit(&self, old: &str, new: &str) -> String {
        let path = self.root.join(PAGE);
        let ask = json!({"cwd": *self.root, "tool_name": "Edit",
            "tool_input": {"file_path": path, "old_string": old, "new_string": new}});
        handle("edit", &ask, Some(1002.0))
    }
}

fn block(old: &str, new: &str) -> String {
    format!("Findings\nbath: DIFFERS\nEDIT {PAGE}\n<<<\n{old}\n===\n{new}\n>>>\n")
}

// Would catch a return that files no edit or flag, an Edit or `make apply-edits` judged without the page's file, a launch that leaves the
// round before in it, and a refused dispatch that saves flags nothing moved.
#[test]
fn a_round_is_judged_by_its_pages_file() {
    let w = World::new("lists-round");
    w.send("t1");
    w.launch("t1");
    let reply = block("one", "two");
    w.end("ag-t1", Path::new(""), &reply);
    assert_eq!(
        w.lists()["edits"],
        json!({"q:0105": [[PAGE, "one", "two"]]})
    );
    assert_eq!(w.lists()["flags"][NOTE]["n"], json!(1));
    let state = load(&w.state());
    assert!(state.get("edits").is_none() && state.get("flags").is_none());
    assert_eq!(w.edit("one", "two"), "");
    assert!(w.edit("one", "three").contains("none of the 1 edit(s)"));
    let from = w.root.join("reply.md");
    let apply = |text: &str| {
        std::fs::write(&from, text).unwrap();
        let command = format!("make apply-edits FROM={}", from.display());
        let ask = json!({"cwd": *w.root, "tool_name": "Bash", "tool_input": {"command": command}});
        handle("edit", &ask, Some(1002.0))
    };
    assert_eq!(apply(&reply), "");
    assert!(apply(&block("one", "three")).contains("not one its round"));
    // a reply no page can be read from is judged by the state too, though it names no page
    let unread = json!({"cwd": *w.root, "tool_name": "Bash", "tool_input": {"command": "make apply-edits FROM=$(ls)"}});
    assert!(handle("edit", &unread, Some(1002.0)).contains("cannot be read"));
    // a file a machine's stop left empty holds no edit: the page is refused, never let through
    let file = lists_path(&w.state(), "q:0105");
    let kept = load(&file);
    std::fs::write(&file, "").unwrap();
    assert!(w.edit("one", "two").contains("returned no edit to apply"));
    save(&file, &kept).unwrap();
    // the round answered, the next one's launch resets its edits and keeps its flags
    crate::checks::rounds::record_answer(
        &w.root,
        "quote-check",
        &["quote-check:0105#bath".to_owned()],
    );
    w.send("t2");
    w.launch("t2");
    assert_eq!(w.lists()["edits"], json!({"q:0105": []}));
    assert_eq!(w.lists()["flags"][NOTE]["n"], json!(1));
    w.end("ag-t2", Path::new(""), "Findings\nbath: all HOLD");
    assert!(w.lists().get("flags").is_none());
}

// Would catch a wave's agent, which no launch names, returning without its page's lists: its fresh round's reset would then join the
// earlier round's edits instead of ending them.
#[test]
fn a_waves_return_takes_its_rows_pages() {
    let w = World::new("lists-wave");
    let file = lists_path(&w.state(), "q:0105");
    save(&file, &json!({"edits": {"q:0105": [[PAGE, "stale", "x"]]}, "flags": {NOTE: {"n": 1, "fp": "old", "lines": ["l"]}}})).unwrap();
    w.send("wave:r1:a");
    let transcript = w.root.join("agent.jsonl");
    let said = json!({"message": {"role": "user", "content": w.prompt}});
    std::fs::write(&transcript, format!("{said}\n")).unwrap();
    w.end("ag-w", &transcript, &block("one", "two"));
    assert_eq!(
        w.lists()["edits"],
        json!({"q:0105": [[PAGE, "one", "two"]]})
    );
    assert_eq!(w.lists()["flags"][NOTE]["n"], json!(2));
}
