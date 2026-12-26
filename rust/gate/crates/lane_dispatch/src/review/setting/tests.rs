// A setting's record committed alone and filed onto `staging` by the command that made it, or committed alone off `staged`; each way it
// can stop, with the command that finishes it.

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::{git, put, settings_moved};
use l7r_gate_task_tree::told::repo;

use super::{LIST, RECORD};
use crate::dispatch::stand::{self, Stand};

const MSG: &str = "chore: tiers research-trees=1 - a loop";
const SAID: &str = "tiers research-trees=1 - a loop";

// A repository whose committed record holds 9, then written 1, beside another writer's uncommitted change; a stand-in gate binary
// exiting `code`.
fn world(tag: &str, code: i32) -> (Stand, PathBuf) {
    let dir = stand::over(repo(tag));
    put(&dir, RECORD, "{\"research-trees\": 9}\n");
    put(&dir, "notes.md", "a\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "the record"]);
    put(&dir, RECORD, "{\"research-trees\": 1}\n");
    put(&dir, "notes.md", "a draft\n");
    let gate = dir.join("gate.sh");
    let log = dir.join("gate.log");
    stand::script(
        &gate,
        &format!("#!/bin/sh\necho \"$* COMMITTED=$COMMITTED MSG=$MSG\" >> {}\necho 'file-staged: the stand-in ran'\nexit {code}\n", log.display()),
    );
    (dir, gate)
}

// HEAD's subject and the paths its commit changed.
fn head(dir: &Stand) -> (String, String) {
    let subject = git(dir, &["log", "-1", "--format=%s"]);
    let files = git(dir, &["show", "--name-only", "--format=", "HEAD"]);
    (subject.trim().to_owned(), files.trim().to_owned())
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_setting_is_committed_alone_and_filed_onto_staging_by_its_own_command() {
    let (dir, gate) = world("setting-filed", 0);
    let said = super::filed(&dir, MSG, true, &gate);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(head(&dir), (MSG.to_owned(), RECORD.to_owned()));
    let ran = std::fs::read_to_string(dir.join("gate.log")).unwrap();
    assert_eq!(ran.trim_end(), "land --file-staged COMMITTED=1 MSG=");
    let want = format!("\ncommitted: {SAID}\nfile-staged: the stand-in ran\n");
    assert_eq!(said.stdout, want);
}

// Off `staged` there is no `staging` line: the record is committed alone, nothing filed. The step's own entry reads that of the tree.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn off_staged_a_setting_is_committed_alone_and_nothing_is_filed() {
    let (dir, _) = world("setting-off", 0);
    let said = super::cli(&dir, Some(MSG), &[]);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(head(&dir), (MSG.to_owned(), RECORD.to_owned()));
    assert_eq!(said.stdout, format!("\ncommitted: {SAID}\n"));
}

// A filing that stops leaves the commit on HEAD and says the setting is in force there, with the command that files it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_filing_that_stops_says_the_setting_is_in_force_here_and_how_it_is_filed() {
    let (dir, gate) = world("setting-stopped", 1);
    let said = super::filed(&dir, MSG, true, &gate);
    assert_eq!(said.code, 1);
    assert_eq!(head(&dir).0, MSG);
    let want = "setting: it is in force here and is committed but NOT filed onto staging - run in ";
    assert!(said.stderr.contains(want), "{}", said.stderr);
    assert!(said.stderr.contains(": make file-staged COMMITTED=1"));
}

// No subject, a record that holds nothing new, at `staged` and off it, and no record at all: nothing committed, exit 1.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_setting_that_cannot_be_committed_is_said_with_the_command_that_does_it() {
    let (dir, gate) = world("setting-none", 0);
    let at = git(&dir, &["rev-parse", "HEAD"]);
    let refused = |message: &str, staged: bool, want: &str| {
        let said = super::filed(&dir, message, staged, &gate);
        assert_eq!(said.code, 1, "{want}");
        assert!(said.stderr.contains(want), "{}", said.stderr);
        assert!(said.stderr.contains("make file-staged MSG=\"<why>\""));
    };
    refused("", true, "NOT committed (MSG= names no subject)");
    put(&dir, RECORD, "{\"research-trees\": 9}\n");
    refused(MSG, true, "holds nothing HEAD lacks");
    refused(MSG, false, "git commit failed");
    std::fs::remove_file(dir.join(RECORD)).unwrap();
    refused(MSG, true, "docs/settings/switches.json: ");
    assert_eq!(git(&dir, &["rev-parse", "HEAD"]), at);
    assert!(!dir.join("gate.log").exists());
}

// The set that leaves `staged` is committed and not filed, and says so: its own commit is at risk until it is on main.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn the_set_that_leaves_staged_says_it_is_not_filed() {
    let (dir, gate) = world("setting-leaves", 0);
    let record = |base: &str| format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}\n");
    put(&dir, RECORD, &record("staged"));
    let first = super::filed(&dir, MSG, false, &gate);
    assert_eq!(first.stdout, format!("\ncommitted: {SAID}\n"));
    put(&dir, RECORD, &record("origin"));
    let said = super::filed(&dir, "chore: tiers origin - back", false, &gate);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let want = "\nsetting: not filed onto staging, which hand-in-base has just left - ";
    assert!(said.stdout.contains(want), "{}", said.stdout);
    assert!(!dir.join("gate.log").exists());
}

// Once the settings' folder has moved behind a link, git adds nothing by the old path: a set would be written and never committed.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_setting_is_committed_and_read_back_once_its_folder_has_moved() {
    let (dir, gate) = world("setting-moved", 0);
    git(&dir, &["checkout", "-q", "--", RECORD]);
    settings_moved(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-qm", "the folder moved"]);
    let at = ".settings/switches.json";
    for (n, staged) in [(1, true), (2, false)] {
        let text = format!("{{\"research-trees\": {n}}}\n");
        put(&dir, RECORD, &text);
        let said = super::filed(&dir, MSG, staged, &gate);
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        assert_eq!(head(&dir), (MSG.to_owned(), at.to_owned()));
        assert_eq!(super::committed(&dir, "HEAD", RECORD), Some(text));
    }
    // the commit from before the move is read by the name it holds
    let first = super::committed(&dir, "HEAD~3", RECORD);
    assert_eq!(first.as_deref(), Some("{\"research-trees\": 9}\n"));
    let said = super::filed(&dir, "", true, &gate);
    let command = format!("FILES=\"{at}\"");
    assert!(said.stderr.contains(&command), "{}", said.stderr);
}

// Catches a place changed by a set and left out of its commit, and somebody's other edit of the list taken into it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_place_that_a_set_made_general_goes_with_it_and_no_other_edit_of_the_list_does() {
    let (dir, gate) = world("setting-placed", 0);
    let list = |place: &str, sets: &str| {
        format!("{{\"a\": {{\"place\": \"{place}\", \"sets\": \"{sets}\"}}}}\n")
    };
    put(&dir, LIST, &list("never moved: a", "one"));
    git(&dir, &["add", "--", LIST]);
    git(&dir, &["commit", "-qm", "the list", "--", LIST]);
    put(&dir, LIST, &list("general", "one"));
    assert_eq!(super::filed(&dir, MSG, true, &gate).code, 0);
    assert_eq!(head(&dir).1, format!("{LIST}\n{RECORD}"));
    put(&dir, RECORD, "{\"research-trees\": 2}\n");
    put(&dir, LIST, &list("general", "two"));
    assert_eq!(super::filed(&dir, MSG, true, &gate).code, 0);
    assert_eq!(head(&dir).1, RECORD);
    // a list that does not read is no change of a place
    put(&dir, RECORD, "{\"research-trees\": 3}\n");
    put(&dir, LIST, "{\n");
    assert_eq!(super::filed(&dir, MSG, false, &gate).code, 0);
    assert_eq!(head(&dir).1, RECORD);
}

// Catches a look's line left uncommitted, the record taken into its commit, and a look with nothing new that fails.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_file_named_is_committed_in_the_records_place_and_nothing_new_is_no_failure() {
    let (dir, _) = world("setting-named", 0);
    let kept = "docs/settings/sheets/trials.jsonl";
    assert_eq!(super::cli(&dir, Some(MSG), &[kept]).stdout, "");
    put(&dir, kept, "{}\n");
    assert_eq!(super::cli(&dir, Some(MSG), &[kept]).code, 0);
    assert_eq!(head(&dir), (MSG.to_owned(), kept.to_owned()));
}
