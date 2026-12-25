// THE LOOKS AT HOW RIGHTLY NEW TASKS ARE LABELED: where they are kept, the commit the last one read up to, the task files added since, and
// their two settings. Read by the look itself (`measure_where`'s `filing_labels.rs`) and by the promotion's runner, which files the next
// one when it is due (`lane_tier`'s `snapshot/look.rs`).

use std::collections::HashSet;
use std::path::Path;

use l7r_lane_facts::knobs;
use serde_json::Value;

// One line of JSON a look, the oldest first; `base` is the commit it read up to.
pub const KEPT: &str = "docs/process/TASK_IS_ITS_OWN_FILE/measurements.jsonl";

// The settings (`make tiers`), each with what stands where the record does not read: how many filings bring the next look, and how many
// tasks a look reads. Both are GUESSES.
// PROCESS: TASK_IS_ITS_OWN_FILE.labels_looked_at
pub const EVERY: (&str, usize) = ("filing-look-every", 1000);
// PROCESS: TASK_IS_ITS_OWN_FILE.labels_looked_at
pub const SAMPLE: (&str, usize) = ("filing-look-sample", 100);

// The value of a setting in the repository holding `at`.
#[must_use]
pub fn setting(at: &Path, (name, unread): (&str, usize)) -> usize {
    knobs::common_of(at).map_or(unread, |common| knobs::count(&common, name, unread))
}

// The commit the last look of `kept`, the text of [`KEPT`], read up to.
#[must_use]
pub fn base(kept: &str) -> Option<String> {
    let lines = kept.lines().rev();
    let looks = lines.filter_map(|l| serde_json::from_str::<Value>(l).ok());
    let mut looks = looks.filter(|l| l["command"] == "make filing-labels");
    looks.find_map(|l| l["base"].as_str().map(str::to_owned))
}

// A task's file as a commit added it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    pub id: String,
    pub path: String,
    pub commit: String,
    pub subject: String,
}

// The id a task's file at `path` is named by.
fn id_at(path: &str) -> Option<&str> {
    let name = path.rsplit('/').next()?.strip_suffix(".md")?;
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let own = name.strip_prefix('S').is_some_and(number);
    let feature = name.strip_prefix('F').and_then(|r| r.split_once(".T"));
    (own || feature.is_some_and(|(f, t)| number(f) && number(t))).then_some(name)
}

// The task files added after `since` up to `to`, each at its first commit. A file moved to the closed folder was there before and is none.
// None at all where `git`, given its words, does not answer, as where `since` is no commit of the clone.
pub fn added(git: &dyn Fn(&[&str]) -> Option<String>, since: &str, to: &str) -> Vec<Added> {
    let had = git(&["ls-tree", "-r", "--name-only", since, "--", "specs/"]).unwrap_or_default();
    let mut seen: HashSet<&str> = had.lines().filter_map(id_at).collect();
    let span = format!("{since}..{to}");
    let words = [
        "log",
        "--reverse",
        "--no-renames",
        "--diff-filter=A",
        "--name-only",
        "--format=@@%H %s",
        &span,
        "--",
        "specs/",
    ];
    let log = git(&words).unwrap_or_default();
    let (mut commit, mut out) = (("", ""), Vec::new());
    for line in log.lines() {
        if let Some(said) = line.strip_prefix("@@") {
            commit = said.split_once(' ').unwrap_or((said, ""));
        } else if let Some(id) = id_at(line).filter(|id| seen.insert(id)) {
            out.push(Added {
                id: id.to_owned(),
                path: line.to_owned(),
                commit: commit.0.to_owned(),
                subject: commit.1.to_owned(),
            });
        }
    }
    out
}

// The text of the task a look is filed as.
pub const TEXT: &str = "---
look: filing-labels
---

### {T} (the look at how rightly new tasks are typed is due)

1. `make filing-labels > <file>`: read it with `docs/process/question-lists/types.md`, and open no task's file. Write your types.
2. `make filing-labels LABELS=<file>`: rule on each difference by the words of `types.md`.
3. `make filing-labels LABELS=<file> RULED=<file>`: writes the rows and the line of shares, which go in with your hand-in.
4. Set the shares beside the last look's. A cause seen twice changes what a filing is asked, `types.md` or a refusal: a change of words is
   made here, a change of code is filed. Say in `docs/process/TASK_IS_ITS_OWN_FILE/history.md` whether the last look's changes helped,
   and what this one took in minutes and tokens.
";

// The answers `make task-add` is given for a look at `new` tasks, as its recipe hands them on.
#[must_use]
pub fn answers(new: usize) -> Vec<(&'static str, String)> {
    let title = format!("the types of the {new} tasks filed since the last look are read again by a reader who does not see them (make filing-labels), and what goes wrong twice changes what a filing is asked");
    let rest = [
        ("TASK_KIND", "docs/tooling"),
        ("TASK_PRIORITY", "no"),
        ("TASK_RESEARCH", "rendering"),
        ("TASK_TYPE", "Measurement"),
        ("TASK_SORT", "one figure"),
        ("TASK_FIGURES", "the shares of types right, incomplete and wrong, by type and by who filed: the line `make filing-labels` adds to docs/process/TASK_IS_ITS_OWN_FILE/measurements.jsonl"),
        ("TASK_POPULATION", "the tasks filed since the last look's base; the setting filing-look-sample says how many are read, and `make filing-labels` chooses them"),
        ("TASK_BEFORE", "nothing waits for it, and it waited for the setting filing-look-every alone"),
    ];
    let rest = rest.map(|(k, v)| (k, v.to_owned()));
    [vec![("TASK_TITLE", title)], rest.to_vec()].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch the base read from a line that is no look, or from an older look than the last.
    // Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
    #[test]
    fn the_last_look_says_where_the_next_begins() {
        let look = |b: &str| format!("{{\"command\":\"make filing-labels\",\"base\":\"{b}\"}}\n");
        let other = "{\"command\":\"make guard-log\",\"base\":\"cc\"}\nnot json\n";
        let kept = format!("{}{}{other}", look("aa"), look("bb"));
        assert_eq!(base(&kept).as_deref(), Some("bb"));
        assert_eq!(base(other), None);
    }

    // Would catch a closed task counted as filed again, a task counted twice, and a file that is no task's.
    // Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
    #[test]
    fn a_task_is_filed_once_and_a_file_moved_is_no_filing() {
        let git = |args: &[&str]| {
            let said = if args[0] == "ls-tree" {
                "specs/open/standalone-tasks/S1.md\nspecs/x/spec.md\n"
            } else {
                assert!(args.contains(&"aa..staging"));
                "@@c1 S2 filed\n\nspecs/open/standalone-tasks/S2.md\nspecs/open/features/9-x/tasks/F9.T3.md\n@@c2 done\n\nspecs/closed/standalone-tasks/S1.md\nspecs/closed/standalone-tasks/S2.md\nspecs/x/Sx.md\nspecs/x/F9.md\n"
            };
            Some(said.to_owned())
        };
        let all = added(&git, "aa", "staging");
        let ids: Vec<(&str, &str)> = all
            .iter()
            .map(|a| (a.id.as_str(), a.commit.as_str()))
            .collect();
        assert_eq!(ids, [("S2", "c1"), ("F9.T3", "c1")]);
        assert_eq!(all[0].subject, "S2 filed");
        assert_eq!(added(&|_| None, "aa", "staging"), []);
    }

    // Would catch a look that is due at every filing where no setting can be read.
    // Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
    #[test]
    fn a_setting_outside_a_clone_is_its_default() {
        for given in [EVERY, SAMPLE] {
            assert_eq!(setting(Path::new("/no/such/tree"), given), given.1);
        }
    }
}
