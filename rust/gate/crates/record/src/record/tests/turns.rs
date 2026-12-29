// Which of the record's verbs take turns on the machine and which do not. Those that do are the project's list `heavy-commands`: every one measured past
// about 150 MB, the bar of 511 T93 (a GUESS).

use karo_gate_places::{heavy, LIST};
use karo_project::Names;

// The record's verbs that hold no place, each with why: its peak in MB, measured 2026-12-23 on the whole record (`/usr/bin/time`), or
// what it reads where it was not run for this list.
const LIGHT: &[(&str, &str)] = &[
    ("access-tags", "33"),
    ("americanize", "not measured: the text it is given"),
    (
        "archive",
        "149 and 133 (find, at the bar and not past it); 91 archiving a PDF of 40 MB",
    ),
    ("attempts", "114"),
    ("canon", "9"),
    ("downloads", "11"),
    ("edit-route", "not measured: one edit"),
    ("footnote-census", "25"),
    ("fragment-move", "20"),
    ("glossary", "69"),
    ("merge-answers", "8, of two trees with no answers apart"),
    ("modal-owed", "36"),
    ("money-candidates", "32"),
    ("money-conversions", "8"),
    ("moved-only", "not measured: one edit"),
    ("quote-verbatim", "37"),
    ("record-prepass", "54"),
    ("reserve", "not measured: the registry's keys"),
    (
        "search",
        "34 by terms; its model has the archive searches' own places",
    ),
    (
        "semantic",
        "not measured: its model has the archive searches' own places",
    ),
    ("source-pages", "43, given a PDF of 40 MB"),
    ("source-tags-contract", "10"),
    ("sources", "67"),
    ("style-prepass", "under 70"),
    ("uncited", "75"),
];

// A verb added to the record's command line is measured and listed, or this fails (511 T93: four heavy ones stood outside the list).
// Asserts MEMORY_BOUGHT_WITH_TIME.record_takes_turns.
#[test]
fn every_verb_of_the_record_is_listed_as_heavy_or_as_light() {
    let settings = include_str!("../../../../../../../.settings/project/names.toml");
    let names = Names::read(settings).unwrap();
    let list = names.list_kept(LIST);
    let source = include_str!("../../record.rs");
    let body = source.split_once("pub fn cli(").unwrap().1;
    let arms = body.split_once("mod tests;").unwrap().0;
    // the quoted words of the arms, a usage line's own words left out
    let mut verbs: Vec<&str> = arms
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|w| !w.contains(' '))
        .collect();
    // the area's name and the paths the arms hand on are no verbs
    verbs.retain(|v| *v != "record" && *v != ".");
    verbs.sort_unstable();
    let mut listed: Vec<&str> = LIGHT.iter().map(|(verb, _)| *verb).collect();
    listed.extend(
        list.iter()
            .filter_map(|c| c.strip_prefix("record ")?.split(' ').next()),
    );
    listed.sort_unstable();
    assert_eq!(verbs, listed);
    let light = |verb: &str| heavy(&list, "record", &[verb.to_owned()]).is_none();
    assert!(LIGHT
        .iter()
        .all(|(verb, why)| light(verb) && !why.is_empty()));
    for command in &list {
        let words: Vec<String> = command.split(' ').map(str::to_owned).collect();
        assert_eq!(heavy(&list, &words[0], &words[1..]), Some(command.as_str()));
    }
    // a stamped check of another command, which may be a heavy one itself, holds none: that command takes its own
    let other = ["check", "site", "--inputs", "x", "--", "record", "site"].map(str::to_owned);
    assert!(heavy(&list, "record", &other).is_none());
}
