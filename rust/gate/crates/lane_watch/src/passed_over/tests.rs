use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::past::Asks;
use super::{cli, cli_in, Reply};

const SINCE: &str = "2026-12-28T00:00:00Z";
const UNTIL: &str = "2026-12-28T10:00:00Z";

// A clone described by its files: those at the stretch's start, the changes after it, each at an hour of the day, and those of today.
#[derive(Default)]
struct Repo {
    first: Vec<(&'static str, String)>,
    later: Vec<(u32, &'static str, Option<String>)>,
    today: Vec<(&'static str, String)>,
    steps: String,
}

fn epoch(hour: u32) -> f64 {
    karo_os::iso::epoch(&format!("2026-12-28T{hour:02}:00:00Z"))
}

impl Repo {
    // every content, its place in the list its id
    fn contents(&self) -> Vec<&String> {
        let later = self.later.iter().filter_map(|(_, _, t)| t.as_ref());
        self.first.iter().map(|(_, t)| t).chain(later).collect()
    }
    fn id(&self, text: &String) -> String {
        let at = self.contents().iter().position(|t| *t == text).unwrap();
        format!("{:040}", at + 1)
    }
}

impl Asks for Repo {
    fn git(&self, args: &[&str]) -> Option<String> {
        let last = *args.last().unwrap();
        match args[0] {
            "rev-list" => Some("c1\n".to_owned()),
            "ls-tree" => Some(
                self.first
                    .iter()
                    .map(|(p, t)| format!("100644 blob {}\t{p}\n", self.id(t)))
                    .collect(),
            ),
            "log" if args.contains(&"--raw") => Some(
                self.later
                    .iter()
                    .map(|(h, p, t)| {
                        let id = t.as_ref().map_or_else(|| "0".repeat(40), |t| self.id(t));
                        format!("C {}\n\n:1 1 {} {id} M\t{p}\n", epoch(*h), "0".repeat(40))
                    })
                    .collect(),
            ),
            // the filing of a file that stood there already: moved a day before, filed two days before
            "log" => Some(format!(
                "C {}\n\n{last}\nC {}\n\n{last}\n",
                epoch(0) - 86_400.0,
                epoch(0) - 172_800.0
            )),
            "show" if last.ends_with("task-map.tsv") => None,
            _ => Some(self.steps.clone()),
        }
    }
    fn batch(&self, names: String) -> Option<Vec<u8>> {
        let contents = self.contents();
        let of = |name: &str| {
            let today = self.today.iter().find(|(p, _)| name.ends_with(p));
            let by_id = || contents.get(name.parse::<usize>().ok()? - 1).copied();
            today.map(|(_, t)| t).or_else(by_id)
        };
        let said = names.lines().map(|n| {
            of(n).map_or_else(
                || format!("{n} missing\n"),
                |t| format!("{n} blob {}\n{t}\n", t.len()),
            )
        });
        Some(said.collect::<String>().into_bytes())
    }
}

fn task(id: &str, fields: &str, title: &str) -> String {
    format!("---\nid: {id}\ntitle: {title}\ntype: Check\n{fields}---\n")
}

// `repo` counted over the pool's log of `briefs`, each an hour and what it started.
fn asked(repo: &Repo, briefs: &[(u32, &str)], hold: Option<(&str, &str)>) -> String {
    let dir = TempDir::new("passed-over");
    let log: String = briefs
        .iter()
        .enumerate()
        .map(|(n, (h, d))| {
            let row = json!({"utc": format!("2026-12-28T{h:02}:30:00Z"), "event": "brief", "tree": format!("b{n}"), "detail": d});
            format!("{row}\n")
        })
        .collect();
    std::fs::write(dir.join("builder-pool.log"), log).unwrap();
    if let Some((name, reason)) = hold {
        let row =
            json!({"tasks": [{"name": name, "reason": reason, "utc": SINCE, "on": ["session"]}]});
        std::fs::write(dir.join("pool-hold.json"), row.to_string()).unwrap();
    }
    let said: Reply = cli_in(&dir, (SINCE, UNTIL), "", repo);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    said.stdout
}

fn number(said: &str) -> &str {
    said.lines().last().unwrap()
}

const S1: &str = "specs/open/standalone-tasks/S1.md";
const S2: &str = "specs/open/standalone-tasks/S2.md";
const S3: &str = "specs/open/standalone-tasks/S3.md";

fn plain() -> Vec<(&'static str, String)> {
    vec![
        (S1, task("S1", "", "small")),
        (S2, task("S2", "", "small too")),
    ]
}

// Catches a weightier task that waits seen by its benefit alone: with none, its title, or the row of the step it takes out, tells it. A
// start before its filing passed nothing over, and with no such task waiting none is bad.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_start_is_bad_where_a_weightier_task_stood_free_at_that_moment() {
    let briefs = [(1, "standalone S1"), (4, "standalone S2")];
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 0.0 WORK 2");
    assert!(
        said.contains("\n0 of the 2 tasks started") && said.starts_with("2 of the 2 tasks open")
    );
    repo.later = vec![(2, S3, Some(task("S3", "", "took 60 minutes on 2026-12-26")))];
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 50.0 WORK 2");
    let line = "standalone S3: 60 min/day (its title: 60 min over 1.0 days); filed 2026-12-28T02:00:00Z, not started by 2026-12-28T10:00:00Z, 8.0 h of waiting; 1 starts went before it, 1 of them laid to it\n";
    assert!(said.starts_with(line));
    // told by nothing in its text, but by the row of a refused step
    repo.later = vec![(2, S3, Some(task("S3", "", "a step taken out")))];
    repo.steps =
        json!({"steps": [{"task": "S3", "minutes_day": 58.6, "judged": {"verdict": "refuse"}}]})
            .to_string();
    let said = asked(&repo, &briefs, None);
    assert!(said.starts_with("standalone S3: 59 min/day (the refused steps that name it)"));
    // closed again before the second start
    repo.later.push((3, S3, None));
    assert_eq!(number(&asked(&repo, &briefs, None)), "NUMBER 0.0 WORK 2");
}

// Catches a worth found out after the filing not held of the task, the weightiest not named first, and a start that is a repair, or is the
// weightier task itself, counted bad.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_start_is_laid_to_the_weightiest_task_alone() {
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    repo.first.push((S3, task("S3", "", "a step taken out")));
    repo.first.push((
        "specs/502-x/tasks.md",
        "- [ ] T4 [blocking] stops all\n".to_owned(),
    ));
    repo.today = vec![(
        "open/standalone-tasks/S3.md",
        task("S3", "benefit: 90 min/day, GUESS\n", "a step taken out"),
    )];
    let briefs = [
        (1, "main r7"),
        (2, "standalone S1"),
        (3, "502 T4"),
        (4, "standalone S2"),
        (5, "standalone S3"),
    ];
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 40.0 WORK 5");
    assert!(said.contains("\nNUMBER 40.0 ± 18.70, with its standard error\n"));
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "standalone S3: 90 min/day (its benefit, GUESS); filed 2026-12-26T00:00:00Z, started 2026-12-28T05:30:00Z, 53.5 h of waiting; 2 starts went before it, 1 of them laid to it");
    assert_eq!(lines[1], "502 T4: it blocks other work; filed before 2026-12-28T00:00:00Z, started 2026-12-28T03:30:00Z, over 3.5 h of waiting; 1 starts went before it, 1 of them laid to it");
}

// Catches a bad start that was a bug nobody weighed, or a measurement, left unsaid: the number alone would read them as disorder.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_bad_starts_that_were_bugs_or_measurements_are_counted_apart() {
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    repo.first[0].1 = task("S1", "bugfix: yes\n", "two names are lost");
    // its type is read from its file as it is now
    let typed = task("S2", "", "a count").replace("type: Check", "type: Hook, Measurement");
    repo.today = vec![("open/standalone-tasks/S2.md", typed)];
    repo.first
        .push((S3, task("S3", "benefit: 90 min/day, GUESS\n", "a")));
    let briefs = [(1, "standalone S1"), (4, "standalone S2")];
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 100.0 WORK 2");
    assert!(said.contains("\n1 of them are bugs with no word of their harm, so one that loses work is not seen as passed over; 1 of the bad starts were such a bug\n1 of the bad starts were measurements, "), "{said}");
}

// Catches a hold of the session's own that makes the figure good, and a task that could not start left unsaid.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_that_could_not_start_is_told_apart() {
    let mut repo = Repo {
        first: plain(),
        ..Repo::default()
    };
    repo.first[0].1 = task("S1", "touches: scripts/make/lane.mk\n", "small");
    repo.first.push((
        S3,
        task(
            "S3",
            "touches: scripts/make/lane.mk\nbenefit: 90 min/day, GUESS\n",
            "a",
        ),
    ));
    let briefs = [(1, "standalone S1"), (4, "standalone S2")];
    // free at the first start, its file in that builder's tree at the second
    let said = asked(&repo, &briefs, None);
    assert_eq!(number(&said), "NUMBER 50.0 WORK 2");
    assert!(said.contains("not counted: standalone S3 at 1 starts, a builder held its files\n"));
    let said = asked(
        &repo,
        &briefs,
        Some(("standalone S3", "the desk is not ready")),
    );
    assert_eq!(number(&said), "NUMBER 50.0 WORK 2");
    assert!(said.contains("h of waiting, held by the session;"));
    let said = asked(
        &repo,
        &briefs,
        Some(("standalone S3", "the GM, 2026-12-27: not now")),
    );
    assert_eq!(number(&said), "NUMBER 0.0 WORK 2");
    assert!(said.contains("not counted: standalone S3 at 2 starts, the GM had put it off\n"));
}

// Catches a stretch that cannot be read answered with a figure.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_cannot_be_read_is_refused_and_never_counted() {
    let dir = TempDir::new("passed-over-refused");
    let at: &Path = &dir;
    let refused = |since: &str, until: &str, why: &str| {
        let said = cli(at, (since, until), UNTIL);
        assert_eq!((said.code, said.stdout.as_str()), (2, ""));
        assert!(said.stderr.contains(why), "{}", said.stderr);
    };
    refused("", "", "is no stretch of time");
    refused(UNTIL, SINCE, "is no stretch of time");
    refused(SINCE, "", "builder-pool.log could not be read");
    std::fs::write(at.join("builder-pool.log"), "").unwrap();
    refused(SINCE, "", "staging could not be read");
    // git's own answer to a name, asked of a directory that is no repository
    assert!(super::Clone(at).batch("x\n".to_owned()).is_none());
}
