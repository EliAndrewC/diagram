// The stand-in readings the reviews' tests hand in, read from the world's own files under `.git/` with no process started, and the one
// test of the commands [`Readings::of`] runs (491 T44).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::json;

use super::super::owed::Unit;
use super::super::tests::{commit, feature, hamlet, put, repo};
use super::Readings;

// The figure pattern the `tools` stub prints, as [`super::super::prereq::figure_pattern`] builds it.
static FIGURE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"(?<![\w\p{N}.])\d[\d,]*(?:\.\d+)?\s*(?:px|s)(?![\w\p{N}-])").unwrap()
});

pub(in crate::reviews) fn unit(check: &str, subject: &str, on: &str) -> Unit {
    Unit {
        check: check.to_owned(),
        subject: subject.to_owned(),
        on: on.to_owned(),
        occasion: "x".to_owned(),
    }
}

// The readings of a world by its files: each `check subject on` line of `.git/owed` a unit owed, the gate by `.git/green`,
// `.git/probe-dead` and `.git/live`, the engine key `.git/key`, a sheet's versions `.git/history.json`, a feature open while a box of
// its tasks is; never reopened, no user.
pub(in crate::reviews) fn stub(root: &Path) -> Readings<'_> {
    let read = move |f: &str| std::fs::read_to_string(root.join(".git").join(f));
    Readings {
        owed: Box::new(move || {
            read("owed")
                .unwrap_or_default()
                .lines()
                .map(|l| {
                    let w: Vec<&str> = l.split(' ').collect();
                    unit(w[0], w[1], w[2])
                })
                .collect()
        }),
        state: Box::new(|dir| {
            let tasks = std::fs::read_to_string(dir.join("tasks.md")).unwrap_or_default();
            let open = tasks.contains("- [ ]");
            (if open { "open" } else { "closed" }).to_owned()
        }),
        reopened: Box::new(|_, _| None),
        gate: Box::new(
            move || match (read("green"), read("probe-dead"), read("live")) {
                (Ok(_), _, _) => "green",
                (_, Ok(_), _) => super::super::prereq::PROBE_FAILED,
                (_, _, Ok(_)) => "running",
                _ => "red",
            },
        ),
        figure: Box::new(|| Ok(FIGURE.clone())),
        key: Box::new(move || read("key").unwrap_or_default()),
        history: Box::new(move |_| {
            read("history.json")
                .map(|t| serde_json::from_str(&t).unwrap())
                .unwrap_or_default()
        }),
        user: Box::new(String::new),
    }
}

// Hamlet `m`'s two units, as `all_owed` names them for a new map holding a well.
pub(in crate::reviews) const HAMLET: &str = "settlement-review m m\nglyph-check well m\n";

// The tests kept on the real program (491 plan D4), each saying why no value stands in for it.
mod e2e {
    use super::*;

    // KEPT ON REAL COMMANDS (`kept-slow/T44.tsv`): the one test that every reading asks what its decisions' tests stand in for.
    #[test]
    fn each_reading_asks_the_tree_by_command() {
        let r = repo("readings");
        let by = Readings::of(&r);
        hamlet(&r, "m", &["well"]);
        let slugs: Vec<String> = (by.owed)().iter().map(Unit::slug).collect();
        let stood: Vec<String> = HAMLET
            .lines()
            .map(|l| l.split(' ').collect::<Vec<_>>())
            .map(|w| unit(w[0], w[1], w[2]).slug())
            .collect();
        assert_eq!(slugs, stood);
        feature(&r, "900-x", "- [ ] T1\n");
        feature(&r, "901-y", "- [x] T1\n");
        let state = |f: &str| (by.state)(&r.join("specs").join(f));
        assert_eq!(
            (state("900-x"), state("901-y")),
            ("planned".to_owned(), "closed".to_owned())
        );
        assert_eq!((by.reopened)("900-x", 0.0), None);
        assert_eq!((by.gate)(), "red");
        assert_eq!((by.figure)().unwrap().as_str(), FIGURE.as_str());
        put(&r, ".git/key", "K");
        assert_eq!((by.key)(), "K");
        assert_eq!((by.user)(), "T Tester");
        let paths = ["s.svg".to_owned(), "s.md".to_owned()];
        put(&r, "s.svg", "one");
        commit(&r, "one");
        put(&r, "s.svg", "two");
        put(&r, "s.md", "notes");
        commit(&r, "two");
        let versions = (by.history)(&paths);
        assert_eq!(json!(versions), json!([["two", "notes"], ["one", ""]]));
    }
}
