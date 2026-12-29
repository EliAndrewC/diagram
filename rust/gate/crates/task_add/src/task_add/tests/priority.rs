// Each filing says whether the GM's words call it a priority (`PRIORITY=`), and its task takes its place on the list as it is filed.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_tree::told::Told;
use karo_lane::pool_hold::{self, run};

use super::super::cli_kind_with;
use super::env_of;
use super::{common_of, landed, quick_repo, words};
use crate::Reply;

// The filing world: feature 9001 with one open box, and the names its list holds.
struct World {
    _dir: Told,
    root: PathBuf,
}

impl World {
    fn new(name: &str) -> Self {
        let (dir, root) = quick_repo(name);
        task_files(&root.join("specs/open/features/9001-x"), "# Tasks\n");
        let own = "---\nid: F9001.T01\ntitle: an open one\nresearch: rendering\n---\n";
        put(&root, "specs/open/features/9001-x/tasks/F9001.T01.md", own);
        put(&root, "specs/open/features/9001-x/plan.md", "");
        landed(&root);
        Self { _dir: dir, root }
    }

    fn add(&self, args: &[&str], title: &str, more: &[(&str, &str)]) -> Reply {
        let code = ("TASK_LANDS_CODE", "the gate's code");
        let env = [
            &[
                ("TASK_KIND", KIND),
                ("TASK_RESEARCH", "rendering"),
                code,
                ("TASK_DOCS_MINUTES", "0"),
            ],
            more,
        ]
        .concat();
        cli_kind_with(&words(args), &self.root, title, &env_of(&env))
    }

    fn filed(&self, title: &str, priority: &str) -> Reply {
        self.add(&["9001"], title, &[("TASK_PRIORITY", priority)])
    }

    fn list(&self) -> Vec<String> {
        run::standing_priority(&common_of(&self.root))
    }

    fn refused(&self, r: &Reply, word: &str) {
        assert_eq!(r.code, 2, "{}", r.stdout);
        assert!(r.stderr.contains(word), "{}", r.stderr);
        let tasks = super::listed(&self.root);
        assert!(!tasks.contains("T02"), "{tasks}");
        assert!(self.list().is_empty());
    }
}

const KIND: &str = "mechanism/tooling";
const HIS: &str =
    "the watchdog names it (the GM, 2026-12-22: 'hopefully that one can be like a high priority to fix')";

fn ok(r: &Reply) {
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
}

// 502 T26's own line, its opening: filed from the words of [`HIS`], with nothing of them on it.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_filing_that_says_nothing_of_its_priority_is_refused() {
    let w = World::new("priority-unsaid");
    let title = "our own tools give memory back while they wait: at 11:58 AM ET on 2026-12-22, over 40 s, 4 hand-ins held 0.74 GiB of their own";
    for (more, word) in [
        (&[][..], "PRIORITY=first (the head"),
        (&[("TASK_PRIORITY", "yes")][..], "PRIORITY=first (the head"),
        (
            &[("TASK_PRIORITY", "no: not one")][..],
            "PRIORITY=first (the head",
        ),
    ] {
        w.refused(&w.add(&["9001"], title, more), word);
    }
    ok(&w.filed("a plain one", "no"));
    assert!(w.list().is_empty());
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn no_is_refused_where_his_quoted_words_call_it_a_priority() {
    let w = World::new("priority-his-words");
    w.refused(&w.filed(HIS, "no"), "words it quotes hold `priorit`");
    // a quote with an apostrophe in it is read to its end
    let late = "a fix (the GM 2026-12-22, in chat: 'that\u{27}s one we need as soon as possible')";
    w.refused(&w.filed(late, "no"), "`as soon as possible`");
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn no_is_taken_where_the_word_stands_outside_his_quote() {
    let w = World::new("priority-outside");
    let title =
        "the priority's list, its critical build (the GM, 2026-09-22: 'show it to me'), urgent";
    let r = w.filed(title, "no");
    ok(&r);
    assert!(r
        .stdout
        .contains("given no place on the priority's list (PRIORITY=no)"));
}

// Would catch: what the GM called out today filed as plain work, his words holding none of the priority words.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn no_is_refused_where_the_title_holds_what_he_called_out_lately() {
    let w = World::new("priority-called-out");
    let now = karo_gate_core::record::repo::utc_now();
    let today = now.get(..10).unwrap();
    let quote = format!("the line goes. The GM, {today}: \"why do we hide that stuff?\"");
    let word =
        format!("holds what the GM called out on {today}: PRIORITY=first; or, where he put it off");
    w.refused(&w.filed(&quote, "no"), &word);
    let message = format!("the line goes, by the GM's message of {today}");
    w.refused(&w.filed(&message, "no"), &word);
    ok(&w.filed(&quote, "last: 'not this week', he said"));
    ok(&w.filed(&message, "first"));
    assert_eq!(w.list(), ["9001 T03", "9001 T02"]);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn first_and_last_place_the_task_as_it_is_filed() {
    let w = World::new("priority-places");
    let r = w.filed("one after T01", "first");
    ok(&r);
    // what it waits on ahead of it, read from its line, which no branch holds yet
    assert_eq!(w.list(), ["9001 T01", "9001 T02"]);
    assert!(r
        .stdout
        .contains("task-add: its place - prioritize: 9001 T02 put first"));
    ok(&w.filed("another", "last: his word is of the lane"));
    ok(&w.filed("a third", "first"));
    assert_eq!(w.list(), ["9001 T04", "9001 T01", "9001 T02", "9001 T03"]);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn last_without_its_reason_is_refused_and_with_one_the_output_says_it() {
    let w = World::new("priority-last");
    w.refused(&w.filed(HIS, "last"), "PRIORITY=last gives its reason");
    let r = w.filed(HIS, "last: he says it of the status line");
    ok(&r);
    let said =
        "its place (last: he says it of the status line) - prioritize: 9001 T02 stands at place 1";
    assert!(r.stdout.contains(said), "{}", r.stdout);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_fold_is_asked_too_and_its_answer_places_the_box_it_goes_under() {
    let w = World::new("priority-fold");
    let into = |priority: &str| {
        let more = [("TASK_FOLD_INTO", "T01"), ("TASK_PRIORITY", priority)];
        w.add(&["9001"], &format!("a note {priority}"), &more)
    };
    w.refused(&into(""), "PRIORITY=first (the head");
    ok(&into("first"));
    assert_eq!(w.list(), ["9001 T01"]);
    ok(&w.filed("one behind it", "last: a word of something else"));
    // the box a later note says `last` of keeps its place
    ok(&into("last: not of this"));
    assert_eq!(w.list(), ["9001 T01", "9001 T02"]);
}

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_file_of_its_own_takes_its_place_too() {
    let w = World::new("priority-file");
    let form = &["9001", "--form", "file"];
    let more = |p| [("TASK_PRIORITY", p)];
    w.refused(&w.add(form, "one", &[]), "PRIORITY=first (the head");
    ok(&w.add(form, "one", &more("no")));
    assert!(w.list().is_empty());
    ok(&w.add(form, "two", &more("first")));
    assert_eq!(w.list(), ["9001 T03"]);
}

// A close-out's fix round is its close-out's to brief: asked nothing, and given no place.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_close_out_s_fix_round_is_asked_nothing_and_takes_no_place() {
    let env = |p: &'static str| {
        move |k: &str| match k {
            "TASK_CLOSE_OUT" => Some("T01".to_owned()),
            "TASK_PRIORITY" => Some(p.to_owned()),
            _ => None,
        }
    };
    use super::super::priority::{asked, Place};
    for p in ["", "no"] {
        assert_eq!(asked(HIS, &env(p), true).unwrap(), Place::Unasked);
    }
    let refused = asked(HIS, &env("first"), true).unwrap_err();
    assert!(refused
        .stderr
        .contains("gives a close-out's fix round no place"));
    // nor is the lane's own carry
    assert_eq!(asked(HIS, &|_| None, false).unwrap(), Place::Unasked);
}

// A list that cannot be written costs the place alone: the filing stands, and the command that places it is named.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_place_that_cannot_be_written_leaves_the_filing_standing() {
    let w = World::new("priority-unwritten");
    let scratch = format!("{}.{}.tmp", run::PRIORITY_FILE, std::process::id());
    std::fs::create_dir(common_of(&w.root).join(scratch)).unwrap();
    for (priority, id) in [("first", "T02"), ("last: a reason", "T03")] {
        let r = w.filed("one", priority);
        ok(&r);
        let named = format!("make prioritize T={id} F=9001 puts it first");
        assert!(r.stderr.contains(&named), "{}", r.stderr);
    }
    // and a refused filing takes no place
    let r = super::super::priority::put(
        (&w.root, Path::new("specs/open/features/9001-x")),
        ("T09", "x"),
        &super::super::priority::Place::First,
        crate::reply(String::new(), "refused\n".to_owned(), 2),
    );
    assert_eq!((r.code, r.stderr.as_str()), (2, "refused\n"));
}

// A place given is the go: a task held as it was filed under a hold on filings is let go.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_task_given_a_place_is_held_no_longer() {
    let w = World::new("priority-held");
    let common = common_of(&w.root);
    pool_hold::filings_on(&common, "a pause of filing", "u").unwrap();
    ok(&w.filed("held", "no"));
    ok(&w.filed("first", "first"));
    ok(&w.filed("last", "last: a reason"));
    let held: Vec<String> = pool_hold::read(&common)
        .into_iter()
        .map(|h| h.name)
        .collect();
    assert_eq!(held, ["9001 T02"]);
}

// Under a run list the place is on that list's own priority, the one every wait reads while it stands.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn under_a_run_list_the_place_is_on_its_own_priority() {
    let w = World::new("priority-run");
    let common = common_of(&w.root);
    let listed = run::parse("9001 T01").unwrap();
    run::set(&common, &listed, ("a set", "u"), (false, 0, 0)).unwrap();
    ok(&w.filed("one", "first"));
    ok(&w.filed("another", "last: a reason"));
    assert_eq!(pool_hold::first::names(&common), ["9001 T02", "9001 T03"]);
    assert_eq!(
        run::read(&common).unwrap().tasks,
        ["9001 T02", "9001 T03", "9001 T01"]
    );
}
