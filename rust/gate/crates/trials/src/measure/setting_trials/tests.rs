// A set opens its trial, the trials it falls into are shown and answered for, and the look judges each by its sheet, once.

use std::fmt::Write as _;
use std::path::PathBuf;

use karo_gate_core::ci::fixtures::{git, put};
use karo_lane_facts::watch_filing::waiting;
use karo_os::iso::epoch;
use serde_json::{json, Value};

use super::look::{verdict, Verdict};
use super::record::{lines, log};
use super::sheet::Sheet;
use super::{cli, Place};
use crate::checks::{scratch, TempDir};
use crate::measure::how_sure::known::Figure;
use crate::measure::how_sure::sums::Word;
use crate::measure::how_sure::{Compared, Loss};
use crate::{write_executable, Reply};

mod settled;

const RECORD: &str = karo_text::settings_file::SWITCHES;
const LIST: &str = ".settings/knobs.json";
const SET: &str = "2026-12-20T12:00:00Z";
// The look of a trial set at [`SET`], by the sheet's four hours.
const DUE: &str = "2026-12-20T16:00:00Z";

fn sheet(affects: &str) -> String {
    let of = |part: &str, name: &str, counts: &str| {
        format!("| {name} | {part} | `make tasks-landed SINCE=<from> UNTIL=<to>` | {counts} (GUESS) |\n")
    };
    let row = |name: &str, counts: &str| of("judged by", name, counts);
    let kept = |name: &str, counts: &str| of("must not get worse", name, counts);
    format!(
        "# a\n\n| figure | part | command | counts from |\n|---|---|---|---|\n{}{}{}{}{}{}{}| waits | explains | `make sampler-report SINCE=<from>`, for hours since | not measured |\n| both | explains | `make both A=<before> B=<after>` | not measured |\n\n## Span\n\nLook after: 4 hours (GUESS).\n\n## Other settings that do affect a trial of it\n\n{affects}\n## Past trials\n",
        row("tasks landed an hour, in all", "2 an hour"),
        row("compiled tasks landed an hour", "2 an hour"),
        row("documentation tasks landed an hour", "2 an hour"),
        row("research tasks landed an hour", "2 an hour"),
        row("middle minutes of a compiled task, take to hand-in", "20%"),
        kept("price of a finished task", "20%"),
        kept("reds of a hundred handed in", "5"),
    )
}

struct World {
    place: Place,
    // The directory lasts as long as the world does.
    _dir: TempDir,
}

impl World {
    // A clone whose coordinator's tree is itself: two settings with sheets, of which `places` affects `builders`, one judged by the general
    // sheet and one held never moved; and a shell that keeps each line it is given, and ends badly on one with `both` in it.
    fn new(tag: &str) -> Self {
        let dir = scratch(tag);
        let tree = dir.canonicalize().unwrap();
        git(&tree, &["init", "-q"]);
        let row = |place: &str| json!({"takes": "count", "default": "4", "sets": "a count", "place": place});
        let list = json!({"builders": row("sheet"), "places": row("sheet"), "plain": row("general"), "still": row("never moved: nobody asked")});
        put(&tree, LIST, &format!("{list:#}\n"));
        put(&tree, RECORD, "");
        put(
            &tree,
            ".settings/step-back.toml",
            "state = \"off\"\nutc = \"2026-10-21T10:27:04Z\"\n",
        );
        put(&tree, ".settings/CLAUDE.md", "- `step-back.toml` - the hour, `off` to suspend it.\n  Its place - never moved: a switch.\n- more\n");
        put(
            &tree,
            ".settings/sheets/builders.md",
            &sheet(
                "- `places`: they compile\n  side by side.\n\nLooked at and left off: `plain`.\n",
            ),
        );
        put(&tree, ".settings/sheets/places.md", &sheet("None.\n"));
        put(
            &tree,
            ".settings/sheets/general.md",
            &sheet("None is known.\n"),
        );
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-q", "-m", "settings"]);
        let common = tree.join(".git");
        let shell = common.join("shell");
        let ran = common.join("ran");
        write_executable(&shell, &format!("#!/bin/sh\necho \"$2\" >> '{}'\necho \"figures of $2\"\ncase \"$2\" in *both*) exit 1;; esac\n", ran.display()));
        Self {
            place: Place {
                tree,
                common,
                shell,
            },
            _dir: dir,
        }
    }

    fn put(&self, path: &str, text: &str) {
        put(&self.place.tree, path, text);
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.place.tree.join(path)).unwrap_or_default()
    }

    fn ask(&self, now: &str, words: &[&str]) -> Reply {
        let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        cli(&args, &self.place, epoch(now))
    }

    // `setting` set to `to` at `utc`, its trial opened with `first`, and committed.
    fn set(&self, setting: &str, to: &str, utc: &str, first: &str) -> Reply {
        let entry = json!({"state": to, "why": "to see", "who": "Tester", "utc": utc});
        let all = karo_text::settings_file::with(&self.read(RECORD), setting, entry.as_object());
        self.put(RECORD, &all.unwrap());
        let said = self.ask(utc, &["began", "--first", first]);
        git(&self.place.tree, &["add", "-A"]);
        git(&self.place.tree, &["commit", "-q", "-m", "set"]);
        said
    }

    fn rows(&self) -> Vec<Value> {
        lines(&log(&self.place.common))
    }

    fn kept(&self) -> Vec<Value> {
        lines(&super::record::kept(&self.place.tree))
    }

    fn ran(&self) -> String {
        std::fs::read_to_string(self.place.common.join("ran")).unwrap_or_default()
    }

    // A week of hand-ins, 6 compiled an hour, and from the set on 1 compiled and 5 documentation tasks: the total holds.
    fn squeezed(&self) {
        self.put("a.rs", "fn a() {}\n");
        git(&self.place.tree, &["add", "-A"]);
        git(&self.place.tree, &["commit", "-q", "-m", "compiled"]);
        let sha = git(&self.place.tree, &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let none = "0".repeat(40);
        let mut pool = String::new();
        let from = epoch(SET) - 8.0 * 86_400.0;
        for n in 0..=(8 * 24 * 6 + 24) {
            let at = from + 600.0 * f64::from(n) + 60.0;
            let commit = if at < epoch(SET) || n % 6 == 0 {
                &sha
            } else {
                &none
            };
            for (event, at) in [("take", at - 300.0), ("done", at)] {
                let utc = crate::measure::how_sure::stamp(at);
                let _ = writeln!(pool, "{{\"utc\":\"{utc}\",\"event\":\"{event}\",\"tree\":\"b1\",\"commit\":\"{commit}\"}}");
            }
        }
        std::fs::write(self.place.common.join("builder-pool.log"), pool).unwrap();
    }
}

// Catches a set that opens no trial, one opened twice, and a set held up or left unsaid.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_set_opens_its_trial_and_starts_the_figures_of_the_hours_before() {
    let w = World::new("trial-opened");
    let said = w.set("builders", "8", SET, "");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(said.stdout.contains("TRIAL: builders 4 to 8, looked at 2026-12-20T16:00:00Z by itself. No kind of task is put first"));
    let rows = w.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (&rows[0]["others"], &rows[0]["sheet"]),
        (&json!({"places": "4"}), &json!("builders"))
    );
    assert!(w
        .ran()
        .contains("make -s trial-figures SET='builders' AT='2026-12-20T12:00:00Z'"));
    // the step run again before a commit that failed opens nothing
    w.put(
        RECORD,
        &format!("[builders]\nstate = \"9\"\nutc = \"{SET}\"\n"),
    );
    assert_eq!(w.ask(SET, &["began"]).stdout, "\n");
    // the figures' own step keeps the page of the hours before, and leaves a command of both sides to the look
    let at = ["figures", "--set", "builders", "--at", SET];
    assert_eq!(
        w.ask(SET, &at).stdout,
        "builders 4 to 8: the figures of before are kept\n"
    );
    let page = std::fs::read_to_string(
        w.place
            .common
            .join("karo-lane/trials/builders-2026-12-20T120000Z-before.md"),
    )
    .unwrap();
    assert!(page.contains("figures of ulimit -v 1500000; timeout 600 make tasks-landed SINCE=2026-12-20T08:00:00Z UNTIL=2026-12-20T12:00:00Z 2>&1"), "{page}");
    assert!(!page.contains("make both"));
    assert_eq!(
        w.ask(SET, &["figures", "--set", "plain", "--at", SET]).code,
        1
    );
}

// Catches a set of another tree's copy, which nothing reads, taken for one; a set that cannot be read saying nothing; a wrong word of FIRST=.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_set_elsewhere_opens_nothing_and_one_that_cannot_be_opened_says_so() {
    let w = World::new("trial-elsewhere");
    let other = scratch("trial-elsewhere-2");
    let place = Place {
        tree: other.to_path_buf(),
        common: w.place.common.clone(),
        shell: w.place.shell.clone(),
    };
    assert_eq!(cli(&["began".to_owned()], &place, epoch(SET)).stdout, "");
    let said = w.set("builders", "8", SET, "maps, compiled");
    assert!(
        said.stdout.contains("FIRST= names no kind by maps")
            && said.stdout.contains("Put first: compiled")
    );
    w.put(".settings/sheets/places.md", "# nothing\n");
    let said = w.set("places", "6", SET, "");
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains(
            "places is set, and its trial was not opened: .settings/sheets/places.md: no line"
        ),
        "{}",
        said.stderr
    );
    // a shell that is not there starts no figures, and the look takes them
    let place = Place {
        shell: "/none".into(),
        ..Place::of(&w.place.tree)
    };
    w.put(
        RECORD,
        &format!("[plain]\nstate = \"9\"\nutc = \"{SET}\"\n"),
    );
    assert!(cli(&["began".to_owned()], &place, epoch(SET))
        .stdout
        .contains("could not be started: the look takes them"));
}

// Catches a setting left marked never moved once it was, and the task for a sheet filed at the first set, or twice.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_setting_with_no_sheet_is_told_so_and_owes_one_at_its_second_set() {
    let w = World::new("trial-general");
    let said = w.set("still", "5", SET, "").stdout;
    assert!(
        said.contains("still was held never to be moved: its place is the general sheet")
            && said.contains("This setting has no sheet")
    );
    let list: Value = serde_json::from_str(&w.read(LIST)).unwrap();
    assert_eq!(
        (&list["still"]["place"], &list["plain"]["place"]),
        (&json!("general"), &json!("general"))
    );
    assert!(waiting(&w.place.common).is_empty());
    let said = w.set("still", "6", "2026-12-20T13:00:00Z", "").stdout;
    assert!(said.contains("a task for a sheet of its own is filed by itself"));
    assert!(said.contains(
        "The trial of still 4 to 5 ends, not judged: still was set again after 60 minutes."
    ));
    let filed = waiting(&w.place.common);
    assert_eq!(
        filed.iter().map(|f| f.key.as_str()).collect::<Vec<_>>(),
        ["sheet-still"]
    );
    filed[0].done(&w.place.common);
    w.set("still", "7", "2026-12-20T14:00:00Z", "");
    assert!(waiting(&w.place.common).is_empty());
    // the step-back's record is a file of its own, and its place a line of the index
    w.put(
        ".settings/step-back.toml",
        &format!("state = \"on\"\nutc = \"{SET}\"\n"),
    );
    assert!(w
        .ask(SET, &["began"])
        .stdout
        .contains("TRIAL: step-back off to on"));
    assert!(w
        .read(".settings/CLAUDE.md")
        .contains("  Its place - general.\n- more\n"));
}

// Catches a running trial that a set does not show, an answer that does not count, one taken after the look or for a change never made.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_set_shows_the_running_trials_and_an_answer_stands_over_the_sheets() {
    let w = World::new("trial-answered");
    w.set("builders", "8", SET, "");
    let said = w.set("places", "6", "2026-12-20T13:00:00Z", "").stdout;
    assert!(
        said.contains("A TRIAL IS RUNNING: builders 4 to 8")
            && said.contains("Unanswered: spoils it (they compile side by side.)")
    );
    let said = w.set("plain", "6", "2026-12-20T13:10:00Z", "").stdout;
    assert!(said.contains("Unanswered: goes on (the sheet does not name it as affecting a trial)"));
    let ask = |now: &str, change: &str, is: &str, why: &str| {
        w.ask(
            now,
            &[
                "answer", "--set", "builders", "--change", change, "--is", is, "--why", why,
            ],
        )
    };
    let later = "2026-12-20T13:20:00Z";
    assert_eq!(
        ask(later, "places", "goes-on", " ").stderr,
        "trials: goes-on needs WHY=, the reason the change is not enough to matter\n"
    );
    assert!(ask(later, "places", "maybe", "")
        .stderr
        .contains("spoils, or goes-on"));
    assert!(ask(later, "still", "spoils", "")
        .stderr
        .contains("still was not set since"));
    assert!(ask(DUE, "places", "spoils", "")
        .stderr
        .contains("no trial of builders is running"));
    assert_eq!(ask(later, "places", "goes-on", "one place").code, 0);
    let listed = w.ask(later, &["list", "--set", "builders"]).stdout;
    assert!(listed.contains("- meanwhile places 4 to 6: goes on, answered (one place)"));
    assert!(listed.contains("- meanwhile plain 4 to 6: goes on, the sheet's own answer"));
    // a later change of the same setting is not covered by the earlier answer
    w.set("places", "9", "2026-12-20T14:00:00Z", "");
    assert!(w
        .ask(DUE, &["list"])
        .stdout
        .contains("- meanwhile places 6 to 9: spoils it, the sheet's own answer"));
    // the kinds put first, said after the set
    let first = |kinds: &str| w.ask(later, &["answer", "--set", "builders", "--first", kinds]);
    assert_eq!(
        first("compiled").stdout,
        "builders 4 to 8: put first, compiled\n"
    );
    assert_eq!(first("maps").code, 1);
}

// Catches a squeeze entered as a gain, one nobody hears of, one told though it was asked for, and figures that do not add up.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at, SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn the_look_judges_by_kind_names_what_else_moved_and_tells_a_squeeze_nobody_asked_for() {
    let w = World::new("trial-looked");
    w.squeezed();
    w.set("builders", "8", SET, "");
    w.set("plain", "6", "2026-12-20T13:00:00Z", "documentation");
    let step = json!({"utc": "2026-12-20T13:30:00Z", "event": "knob", "knob": "builders-auto", "from": "8", "to": "7"});
    std::fs::write(
        w.place.common.join("karo-lane/lane.jsonl"),
        format!("{step}\nno line-auto\"\n"),
    )
    .unwrap();
    assert_eq!(w.ask("2026-12-20T15:59:00Z", &["look"]).stdout, "");
    let said = w.ask(DUE, &["look"]);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let kept = w.kept();
    assert_eq!(kept.len(), 1);
    let line = &kept[0];
    let of = |kind: &str| {
        (
            line["figures"][kind]["before"].as_f64().unwrap(),
            line["figures"][kind]["after"].as_f64().unwrap(),
        )
    };
    // 21 hand-ins in the 3.5 hours looked at, 3 of them compiled (13:01, 14:01, 15:01)
    assert_eq!(
        (of("all"), of("compiled"), of("documentation")),
        ((6.0, 6.0), (6.0, 0.9), (0.0, 5.1))
    );
    assert!(line["word"]
        .as_str()
        .unwrap()
        .ends_with(", a squeeze of compiled work"));
    assert!(line["tell"]
        .as_str()
        .unwrap()
        .starts_with("the trial of builders 4 to 8, set 2026-12-20T12:00:00Z:"));
    assert_eq!(
        (&line["changes"][0]["is"], &line["changes"][0]["by"]),
        (&json!("goes-on"), &json!("the sheet: nobody answered"))
    );
    assert_eq!(line["steps"][0]["setting"], "builders-auto");
    let load = line["load"].as_str().unwrap();
    let told = line["tell"].as_str().unwrap();
    assert!(load.starts_with("The machine before: ") && told.ends_with(load));
    let both = "make both A=2026-12-20T08:00:00Z..2026-12-20T12:00:00Z B=2026-12-20T12:30:00Z..2026-12-20T16:00:00Z";
    assert_eq!(line["lacks"], json!([both]));
    // the trial that put documentation first has the same squeeze, and it is not told
    w.ask("2026-12-20T17:00:00Z", &["look"]);
    let line = &w.kept()[1];
    assert_eq!(
        (&line["first"], &line["tell"]),
        (&json!(["documentation"]), &Value::Null)
    );
    assert!(line["word"]
        .as_str()
        .unwrap()
        .contains("squeeze of compiled work"));
    let listed = w.ask("2026-12-20T17:00:00Z", &["list"]).stdout;
    assert!(listed.contains("Running:\n- none\n") && listed.contains(both));
    assert!(
        listed.contains("all 6.0 to 6.0") && listed.contains("builders-auto 8 to 7 by the sampler")
    );
}

// Catches a spoiled trial judged or told, and a look at the hours before that holds an older move of what affects it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_spoiled_trial_keeps_its_figures_is_not_judged_and_tells_nobody() {
    let w = World::new("trial-spoiled");
    w.squeezed();
    w.set("places", "5", "2026-12-20T09:00:00Z", "");
    w.set("builders", "8", SET, "");
    w.set("places", "6", "2026-12-20T13:10:00Z", "");
    w.ask(DUE, &["look"]);
    let kept = w.kept();
    let line = kept.iter().find(|l| l["setting"] == "builders").unwrap();
    assert_eq!(
        (&line["word"], &line["tell"]),
        (&json!("NOT JUDGED"), &Value::Null)
    );
    assert_eq!(
        line["why"],
        "spoiled by places 5 to 6: they compile side by side."
    );
    assert_eq!(line["before"], "2026-12-20T09:30:00Z..2026-12-20T12:00:00Z");
    assert!(line["figures"]["all"]["word"].is_string());
    let listed = w.ask(DUE, &["list", "--set", "builders"]).stdout;
    assert!(listed.contains("| NOT JUDGED: spoiled by places 5 to 6"));
}

// Catches a look that loses a trial it was cut short on, or writes one twice.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_look_cut_short_is_taken_again_and_none_is_taken_twice() {
    let w = World::new("trial-cut");
    w.squeezed();
    w.set("builders", "8", SET, "");
    // cut short between the line kept in the repository and the lane's log
    w.put(
        karo_text::logs_dir::SETTING_TRIALS,
        &format!(
            "{}\n",
            json!({"trial": "builders@2026-12-20T12:00:00Z", "setting": "builders"})
        ),
    );
    for _ in 0..2 {
        w.ask(DUE, &["look"]);
    }
    let looks = w.rows().iter().filter(|r| r["event"] == "look").count();
    assert_eq!((w.kept().len(), looks), (1, 1));
}

// The clone that the memory test's own process looks at.
const LOOKED_AT: &str = "KARO_TRIALS_LOOKED_AT";
// The bytes each log and the transcript are filled past, over the 25 MB of the pool log's largest day (2026-12-24), and the most memory a
// look may hold: under each of them, so that none can be held whole, and far under the 500 MB asked for.
const DAY: usize = 26 << 20;
const MOST_MB: usize = 25;

// `lines`, then the line `row` again and again until the file is past [`DAY`].
fn filled(file: &std::path::Path, lines: &str, row: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let rows = format!("{row}\n").repeat(DAY / row.len() + 1);
    std::fs::write(file, format!("{lines}{rows}")).unwrap();
}

// Catches a look that never ends, its memory growing, at a trial whose setting was set minutes before (S2673: 4.2 GB in 20 minutes), such
// a trial judged on no hours, and a log or a transcript of a day held whole.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_trial_with_no_hours_before_it_is_closed_unjudged_in_little_memory() {
    if let Some(tree) = std::env::var_os(LOOKED_AT) {
        let tree = PathBuf::from(tree);
        let (common, shell) = (tree.join(".git"), "true".into());
        let place = Place {
            tree,
            common,
            shell,
        };
        let said = cli(&["look".to_owned()], &place, epoch(DUE));
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        println!("{}", std::fs::read_to_string("/proc/self/status").unwrap());
        return;
    }
    let mut w = settled::still("trial-no-hours");
    w.place.common = w.place.tree.join(".git");
    w.put(".settings/sheets/places.md", &sheet("None.\n"));
    let common = &w.place.common;
    let set = |to: &str, utc: &str| json!({"event": "set", "trial": format!("places@{utc}"), "setting": "places", "utc": utc, "to": to, "look_at": DUE});
    let first = json!({"event": "look", "trial": "places@2026-12-20T11:52:00Z"});
    let rows = format!(
        "{}\n{first}\n{}\n",
        set("8", "2026-12-20T11:52:00Z"),
        set("12", SET)
    );
    put(common, "karo-lane/trials.jsonl", &rows);
    let pool: String = (0..8 * 24)
        .map(|h| crate::measure::how_sure::stamp(epoch(SET) - 3600.0 * f64::from(h)))
        .map(|utc| format!("{}\n", json!({"utc": utc, "event": "done", "tree": "b1"})))
        .collect();
    let words = "w".repeat(4000);
    let other = json!({"utc": SET, "event": "beat", "detail": words}).to_string();
    filled(&common.join("builder-pool.log"), &pool, &other);
    let (from, to) = ("2026-12-20T10:00:00Z", "2026-12-20T11:00:00Z");
    let session = format!(
        "{}\n{}\n",
        json!({"utc": from, "event": "move", "move": "research-started", "work": "S1", "tree": "/t/pages"}),
        json!({"utc": to, "event": "move", "move": "research-ended", "work": "S1", "started": from}),
    );
    filled(&common.join("karo-lane/lane.jsonl"), &session, &other);
    let call = json!({"type": "assistant", "timestamp": from, "message": {"id": "m1", "model": "claude-opus-5-5", "usage": {"input_tokens": 100}, "content": words}});
    let home = common.join("home");
    let transcript = home.join(".claude/projects/-t-pages/a.jsonl");
    filled(&transcript, "", &call.to_string());

    let name = "measure::setting_trials::tests::a_trial_with_no_hours_before_it_is_closed_unjudged_in_little_memory";
    let ran = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env(LOOKED_AT, &w.place.tree)
        .env("HOME", &home)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout) + String::from_utf8_lossy(&ran.stderr);
    let peak = said
        .lines()
        .filter_map(|l| l.strip_prefix("VmHWM:")?.trim().strip_suffix(" kB"))
        .find_map(|kb| Some(kb.trim().parse::<usize>().ok()? / 1024));
    let little = peak.is_some_and(|mb| mb <= MOST_MB);
    assert!(little, "{peak:?} MB: {said}");
    let kept = w.kept();
    let line = &kept[0];
    assert_eq!(line["before"], format!("{SET}..{SET}"));
    assert_eq!(
        (&line["word"], &line["tell"], &line["why"]),
        (
            &json!("NOT JUDGED"),
            &Value::Null,
            &json!("one side is 0 minutes long, under the 30 of a block")
        )
    );
    assert_eq!(line["figures"]["all"]["none"], line["why"]);
}

// Catches one bad sheet that stops every look, and a trial asked for ever.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn one_trial_that_cannot_be_read_keeps_no_other_from_its_look() {
    let w = World::new("trial-unread");
    w.squeezed();
    w.set("places", "8", SET, "");
    w.set("builders", "8", SET, "");
    w.put(".settings/sheets/places.md", "# nothing\n");
    let said = w.ask(DUE, &["look"]);
    assert_eq!(said.code, 1);
    assert!(said
        .stderr
        .contains("places 4 to 8 set 2026-12-20T12:00:00Z has no look"));
    assert_eq!(w.kept()[0]["setting"], "builders");
    assert!(w.ask(DUE, &["list"]).stdout.contains(
        "- places 4 to 8, set 2026-12-20T12:00:00Z, looked at 2026-12-20T16:00:00Z, due"
    ));
    w.ask("2026-12-21T17:00:00Z", &["look"]);
    assert_eq!(w.kept()[1]["word"], "NOT JUDGED");
    assert!(w
        .ask(DUE, &["list"])
        .stdout
        .contains("places 4 to 8 | none |  | nothing | NOT JUDGED: .settings/sheets/places.md"));
}

fn figures(
    all: Word,
    compiled: (Word, Loss),
    minutes: (Word, Loss),
) -> Vec<(Figure, Result<Compared, String>)> {
    let c = |(word, loss)| {
        Ok(Compared {
            word,
            before: 1.0,
            after: 1.0,
            low: 0.0,
            high: 0.0,
            loss,
        })
    };
    vec![
        (Figure::All, c((all, Loss::No))),
        (Figure::Compiled, c(compiled)),
        (Figure::Minutes, c(minutes)),
        (Figure::Research, Err("none".to_owned())),
    ]
}

// Which figure judges follows the kind put first; a squeeze is always written, and told where nobody asked for it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn the_kind_put_first_chooses_the_figure_that_judges() {
    let quiet = (Word::CannotTell, Loss::No);
    let likely = (Word::CannotTell, Loss::Possible);
    let sure = (Word::Worse, Loss::Sure);
    let same = (Word::Same, Loss::No);
    for (figs, first, word, tell) in [
        (figures(Word::Better, quiet, quiet), "", "BETTER", false),
        (
            figures(Word::Better, sure, quiet),
            "",
            "BETTER, a squeeze of compiled work",
            true,
        ),
        (
            figures(Word::CannotTell, quiet, likely),
            "",
            "CANNOT TELL, a possible squeeze of compiled work",
            true,
        ),
        (
            figures(Word::Better, sure, quiet),
            "research",
            "BETTER, a squeeze of compiled work",
            false,
        ),
        (
            figures(Word::Worse, sure, quiet),
            "documentation",
            "WORSE",
            true,
        ),
        (
            figures(Word::Better, sure, quiet),
            "compiled",
            "WORSE, a squeeze of compiled work",
            true,
        ),
        (
            figures(Word::Worse, same, same),
            "compiled",
            "THE SAME",
            false,
        ),
    ] {
        let first: Vec<String> = first.split_whitespace().map(str::to_owned).collect();
        assert_eq!(
            verdict(&figs, &first),
            Verdict {
                word: word.to_owned(),
                tell
            }
        );
    }
}

// Catches a trial counted as weighed whose sheet asks no price or no reds.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn the_looks_that_read_the_price_and_the_reds_are_counted() {
    let looks = [
        json!({"figures": {"price": {"after": 900.0}, "reds": {"after": 0.0}}}),
        json!({"figures": {"price": {"none": "no log"}, "reds": {"after": 0.0}}}),
        json!({"figures": {"all": {"after": 6.0}}}),
        json!({"word": "NOT JUDGED"}),
    ];
    let said = super::weighed(&looks);
    let counts = "PRICE AND REDS READ 1 NOT ASKED 1 NO FIGURES 1:";
    assert!(said.contains(counts), "{said}");
}

// Catches a value that lands more at a higher price, or with more put out, told as a plain gain.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind, NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated.
#[test]
fn a_gain_at_a_higher_price_or_with_more_reds_is_written_and_told_whatever_is_put_first() {
    let quiet = (Word::CannotTell, Loss::No);
    for (all, price, reds, first, word, tell) in [
        (Word::Better, Loss::No, Loss::No, "", "BETTER", false),
        (
            Word::Better,
            Loss::No,
            Loss::Possible,
            "",
            "BETTER, possibly more put out for a red",
            true,
        ),
        // unsure beside unsure is written and wakes nobody
        (
            Word::CannotTell,
            Loss::Possible,
            Loss::No,
            "",
            "CANNOT TELL, possibly a higher price a task",
            false,
        ),
        (
            Word::Better,
            Loss::Sure,
            Loss::No,
            "documentation",
            "BETTER, a higher price a task",
            true,
        ),
        (
            Word::Better,
            Loss::Possible,
            Loss::Sure,
            "",
            "BETTER, possibly a higher price a task, more put out for a red",
            true,
        ),
    ] {
        let mut figs = figures(all, quiet, quiet);
        for (figure, loss) in [(Figure::Price, price), (Figure::Reds, reds)] {
            let mut one = figs[0].1.clone().unwrap();
            one.loss = loss;
            figs.push((figure, Ok(one)));
        }
        let first: Vec<String> = first.split_whitespace().map(str::to_owned).collect();
        let word = word.to_owned();
        assert_eq!(verdict(&figs, &first), Verdict { word, tell });
    }
}

// Catches a cheaper model or effort judged by the tasks landed, which it hardly moves, or called a gain with no word of what it cost.
// Asserts SETTING_CHANGED_WITHOUT_TASK.judged_by_kind.
#[test]
fn a_sheet_with_no_tasks_landed_is_judged_by_the_price() {
    for (price, minutes, reds, word, tell) in [
        (Word::Better, Loss::No, Loss::No, "BETTER", false),
        (Word::Worse, Loss::No, Loss::No, "WORSE", true),
        (
            Word::Better,
            Loss::Possible,
            Loss::Sure,
            "BETTER, possibly longer minutes a compiled task, more put out for a red",
            true,
        ),
        (
            Word::CannotTell,
            Loss::Possible,
            Loss::No,
            "CANNOT TELL, possibly longer minutes a compiled task",
            false,
        ),
    ] {
        let quiet = (Word::CannotTell, Loss::No);
        let one = |word, loss| {
            let mut c = figures(word, quiet, quiet).remove(0).1.unwrap();
            c.loss = loss;
            Ok(c)
        };
        let figs = vec![
            (Figure::Price, one(price, Loss::No)),
            (Figure::Minutes, one(Word::CannotTell, minutes)),
            (Figure::Reds, one(Word::CannotTell, reds)),
        ];
        let word = word.to_owned();
        for first in [vec![], vec!["compiled".to_owned()]] {
            let word = word.clone();
            assert_eq!(verdict(&figs, &first), Verdict { word, tell });
        }
    }
}

// Catches a setting that shares a sheet judged by the general one.
// Asserts SETTING_CHANGED_WITHOUT_TASK.placed_when_added.
#[test]
fn a_setting_is_judged_by_the_sheet_it_shares() {
    let tree = scratch("trial-shared-sheet");
    let row = |place: &str| json!({"takes": "count", "default": "4", "place": place});
    let list = json!({"plain": row("sheet: both"), "places": row("sheet"), "still": row("never moved: nobody asked")});
    put(&tree, LIST, &list.to_string());
    for page in ["both", "places", "general"] {
        let at = format!(".settings/sheets/{page}.md");
        put(&tree, &at, &sheet("None.\n"));
    }
    let of = |setting| Sheet::of(&tree, setting).unwrap().0;
    assert_eq!(
        ["plain", "places", "still"].map(of),
        ["both", "places", "general"]
    );
}

// Catches a sheet the tool cannot read, which would cost its next trial its look.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn every_sheet_kept_can_be_read_by_the_tool() {
    let sheets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../.settings/sheets");
    let mut read = 0;
    for file in std::fs::read_dir(sheets)
        .unwrap()
        .map(|f| f.unwrap().path())
    {
        if file.extension().is_some_and(|e| e == "md") && !file.ends_with("CLAUDE.md") {
            let sheet = Sheet::read(&std::fs::read_to_string(&file).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            let total = sheet.judged.iter().any(|(f, _)| *f == Figure::All);
            let asked = if total { 7 } else { 3 };
            assert_eq!(sheet.judged.len(), asked, "{}", file.display());
            read += 1;
        }
    }
    assert!(read >= 6);
    let good = sheet("None.\n");
    for (from, to, why) in [
        ("| 2 an hour", "| some", "does not begin with a number"),
        ("`make both", "`both", "names no make command"),
        ("Look after: 4", "Look: 4", "no line"),
        ("judged by", "explains", "no row is"),
    ] {
        let said = Sheet::read(&good.replace(from, to)).unwrap_err();
        assert!(said.contains(why), "{said}");
    }
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_step_that_is_none_and_a_flag_that_is_none_are_refused() {
    let w = World::new("trial-usage");
    assert_eq!(w.ask(SET, &["nope"]).code, 2);
    assert_eq!(w.ask(SET, &["list", "--nope"]).code, 2);
    // a common directory that cannot be written
    let place = Place {
        common: w.place.tree.join(RECORD),
        ..Place::of(&w.place.tree)
    };
    let new = super::record::append(&log(&place.common), &json!({}));
    assert!(new.is_err());
}
