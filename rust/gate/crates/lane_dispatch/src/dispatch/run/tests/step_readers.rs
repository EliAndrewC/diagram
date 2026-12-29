// A builder's step that lands on `staging` is read by a reader the runner starts, and its verdict filed, with nobody woken.

use std::path::{Path, PathBuf};

use karo_gate_checks::checks::builder_steps::readers::{key_of, ASKED, JUDGED, PATH, TRIES};
use karo_lane::tiers::{set, RUN_DISPATCH};
use serde_json::{json, Value};

use super::super::restart::At;
use super::super::step_readers::{in_flight, sweep, AGENT, SETTLED};
use super::{moves_named, repo, stand, Stand, BY};
use crate::dispatch::builder::SHELL;
use crate::dispatch::reap::REAP;
use crate::dispatch::PROGRAM;
use crate::log;

struct World {
    t: Stand,
    common: PathBuf,
}

fn listed(minutes: u32) -> String {
    let faults = json!({"what": "w", "count": 4, "days": 1, "when": "caught", "min_each": 2.5, "from": "counted.md"});
    json!({"steps": [{"step": "it's one", "minutes_day": minutes, "faults": faults}]}).to_string()
}

impl World {
    // A clone whose `develop` states 2 minutes for a step and whose `staging` states 3; its reader runs `reader`, its shell `shell`.
    fn new(tag: &str, reader: &str, shell: &str) -> Self {
        let (t, common) = repo(tag);
        set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
        let w = Self { t, common };
        w.commit(2);
        w.branch("develop");
        w.commit(3);
        w.branch("staging");
        stand::script(&w.t.path().join("stub"), reader);
        let ran = w.t.path().join("ran");
        let shell = format!("#!/bin/sh\necho \"$2\" >> '{}'\n{shell}", ran.display());
        stand::script(&w.t.path().join("shell"), &shell);
        w
    }

    fn commit(&self, minutes: u32) {
        let at = self.t.path().join(PATH);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, listed(minutes)).unwrap();
        std::fs::write(self.t.path().join("counted.md"), "4 of 2.5").unwrap();
        stand::git(self.t.path(), &["add", "-A"]);
        stand::git(self.t.path(), &["commit", "-qm", "the list"]);
    }

    fn branch(&self, name: &str) {
        let name = format!("refs/heads/{name}");
        stand::git(self.t.path(), &["update-ref", &name, "HEAD"]);
    }

    fn at(&self, now: &str) -> Vec<Value> {
        let of = |name: &str| Some(self.t.path().join(name).to_string_lossy().into_owned());
        let env = |k: &str| match k {
            PROGRAM => of("stub"),
            SHELL => of("shell"),
            _ => None,
        };
        let at = At {
            common: &self.common,
            env: &env,
            now,
        };
        sweep(at, &self.t.proc())
    }

    fn ran(&self) -> String {
        std::fs::read_to_string(self.t.path().join("ran")).unwrap_or_default()
    }

    fn living(&self) -> bool {
        in_flight(&log::read(&self.common), &self.t.proc())
    }

    fn count(&self, m: &str) -> usize {
        moves_named(&self.common, m).len()
    }

    // How many tasks wait to be filed.
    fn filings(&self) -> usize {
        let dir = karo_text::names::lane_dir(&self.common).join("to-file");
        std::fs::read_dir(dir).map_or(0, Iterator::count)
    }
}

const ADOPTS: &str = "#!/bin/sh\necho \"ADOPT it's one\"\n";
// It answers only where it was given the row itself.
const READS: &str = "#!/bin/sh\ncase \"$*\" in *'What their rows say'*'\"count\":4'*) echo \"ADOPT it's one\"; echo \"NOTE it's one: FEW - x\";; esac\n";

// Would catch a row left for promotion to find, a second reader of one row, and a verdict not filed or filed on other answers.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn a_row_that_lands_is_read_once_and_its_verdict_filed() {
    let w = World::new("step-readers", READS, "");
    let made = w.at("2026-12-28T13:00:00Z");
    assert_eq!((made.len(), &made[0]["move"]), (1, &json!(ASKED)));
    assert_eq!(made[0]["marker"], AGENT);
    let key = key_of(&listed(3), "it's one").unwrap();
    assert_eq!(made[0]["rows"], json!([{"step": "it's one", "key": key}]));
    assert!(!w.living());
    let made = w.at("2026-12-28T13:05:00Z");
    assert_eq!((made.len(), &made[0]["move"]), (1, &json!(JUDGED)));
    assert_eq!(made[0]["rows"][0]["verdict"], "adopt");
    // Asserts BUILDER_STEP_WEIGHED.reader_notes_filed.
    assert_eq!(made[0]["rows"][0]["notes"], json!(["FEW - x"]));
    assert_eq!(w.filings(), 1);
    let ran = w.ran();
    assert!(
        ran.starts_with(
            "make builder-step-judged STEP='it'\\''s one' VERDICT=adopt BY=builder-step-check-"
        ),
        "{ran}"
    );
    assert!(ran.ends_with(&format!(" KEY={key}\n")), "{ran}");
    assert!(w.at("2026-12-28T15:00:00Z").is_empty());
    // adopted, so nothing is filed for it once develop takes the row
    w.branch("develop");
    assert!(w.at("2026-12-28T15:01:00Z").is_empty());
}

// Would catch a step refused after a promotion took it, left to run in every builder with no task, and a task filed twice or before that.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn a_step_refused_after_develop_took_it_is_filed_as_a_task_once() {
    let refuses = "#!/bin/sh\necho \"REFUSE it's one\"\n";
    let w = World::new("step-readers-refused", refuses, "");
    w.at("2026-12-28T13:00:00Z");
    assert_eq!(w.at("2026-12-28T13:05:00Z").len(), 1);
    assert_eq!(w.filings(), 0);
    w.branch("develop");
    let made = w.at("2026-12-28T13:06:00Z");
    assert_eq!((made.len(), &made[0]["move"]), (1, &json!(SETTLED)));
    assert_eq!(w.filings(), 1);
    // Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
    let filed = karo_lane_facts::watch_filing::waiting(&w.common);
    assert!(filed[0].saves_tokens);
    assert!(w.at("2026-12-28T13:07:00Z").is_empty());
}

// Would catch a reader that fails asked for again at each poll or for ever, a verdict that could not be filed taken for given, and a row nobody read
// forgotten once `develop` holds it.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn a_reader_that_fails_is_asked_again_a_few_times_and_then_a_task_is_filed() {
    let w = World::new("step-readers-again", ADOPTS, "echo 'not filed'\nexit 1\n");
    for hour in 1..=TRIES {
        assert_eq!(w.at(&format!("2026-12-28T1{hour}:00:00Z")).len(), 1);
        let ended = w.at(&format!("2026-12-28T1{hour}:01:00Z"));
        let row = &ended[0]["rows"][0];
        assert_eq!(
            (&row["verdict"], &row["refused"]),
            (&Value::Null, &json!("not filed"))
        );
        assert!(w.at(&format!("2026-12-28T1{hour}:01:30Z")).is_empty());
        // develop may take the row between two readers
        if hour == 1 {
            w.branch("develop");
        }
        if hour + 1 == TRIES {
            assert_eq!(w.filings(), 0);
        }
    }
    assert_eq!(
        (w.count(ASKED), w.count(SETTLED), w.filings()),
        (TRIES, 1, 1)
    );
}

// Would catch a reader that hangs left to run, one started where the runner starts none, and a sweep that runs beside another.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn a_reader_that_hangs_is_ended_and_none_is_started_where_the_runner_starts_none() {
    let w = World::new("step-readers-hang", "#!/bin/sh\nsleep 300\n", "");
    w.at("2030-12-28T13:00:00Z");
    assert!(w.living());
    assert!(w.at("2030-12-28T13:24:00Z").is_empty());
    assert_eq!(w.at("2030-12-28T13:26:00Z")[0]["move"], REAP);
    assert!(!w.living());
    let w = World::new("step-readers-off", ADOPTS, "");
    let none = |_: &str| None;
    let at = At {
        common: &w.common,
        env: &none,
        now: "2026-12-28T13:00:00Z",
    };
    assert!(sweep(at, Path::new("/proc")).is_empty());
    set(w.t.path(), RUN_DISPATCH, "session", BY).unwrap();
    assert!(w.at("2026-12-28T13:00:00Z").is_empty());
}
