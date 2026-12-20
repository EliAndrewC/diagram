// Which tasks a light builder takes (497 T07): by the line's tags alone, and never one turned back.

use super::{line, Lights};
use l7r_base::tempdir::TempDir;

fn ids(tasks: &[&str]) -> Vec<String> {
    tasks.iter().map(|t| (*t).to_owned()).collect()
}

#[test]
fn a_line_is_light_by_its_tags_and_never_by_its_prose() {
    assert!(line("- [ ] T1 [kind: docs/tooling] reword the guide"));
    assert!(line(
        "- [ ] T2 [procedure: process-decision-conversion] convert `X`"
    ));
    for heavy in [
        "- [ ] T3 [kind: mechanism/tooling] a guard",
        "- [ ] T4 docs only, no Rust code",
        "- [ ] T5 [procedure: verdict-apply] apply it",
        "- [ ] T6 [kind: nonsense] docs",
    ] {
        assert!(!line(heavy), "{heavy}");
    }
}

#[test]
fn a_bundle_is_light_where_every_task_is_and_none_was_turned_back() {
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "2");
    let dir = TempDir::new("queue-light");
    let common = dir.join(".git");
    let spec = dir.join("specs/497-x");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::create_dir_all(&spec).unwrap();
    std::fs::write(
        spec.join("tasks.md"),
        "# Tasks\n\n- [ ] T1 [kind: docs/tooling] a\n- [ ] T2 [kind: docs/tooling] b\n- [ ] T3 [kind: local/tooling] c\n",
    )
    .unwrap();
    let read = || Lights::new(dir.path(), &common);
    assert!(read().takes("497", &ids(&["T1", "T2"])));
    // at a light count of 0 no task is light
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "0");
    assert!(!read().takes("497", &ids(&["T1", "T2"])));
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "2");
    assert!(!read().takes("497", &ids(&["T1", "T3"])));
    assert!(!read().takes("497", &ids(&["T9"])));
    assert!(!read().takes("498", &ids(&["T1"])));
    assert!(!read().takes("497", &[]));
    // a repair spanning features names each task with its feature's key, and is light as a bundle is
    assert!(read().takes("main", &ids(&["497:T1", "497:T2"])));
    assert!(!read().takes("main", &ids(&["497:T1", "497:T3"])));
    assert!(!read().takes("497", &ids(&["498:T1"])));
    std::fs::write(
        common.join(l7r_base::names::POOL_LOG),
        "{\"event\": \"light-back\", \"feature\": \"497\", \"tasks\": [\"T2\"]}\n",
    )
    .unwrap();
    assert!(read().takes("497", &ids(&["T1"])));
    assert!(!read().takes("497", &ids(&["T2"])));
}

// 497 T09: the conversion's tag alone is a conversion, in a bundle or a repair's name of another feature too, at a count of 0.
#[test]
fn a_conversion_is_told_by_its_procedure_tag_at_any_count() {
    let dir = l7r_base::tempdir::TempDir::new("queue-light-converts");
    let spec = dir.path().join("specs/9001-x");
    std::fs::create_dir_all(&spec).unwrap();
    std::fs::write(spec.join("tasks.md"), "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T02 [kind: docs/tooling] [procedure: process-decision-conversion] convert `X`\n").unwrap();
    let lights = Lights::at(dir.path(), dir.path(), 0);
    let asks = |key: &str, t: &[&str]| {
        let t: Vec<String> = t.iter().map(|t| (*t).to_owned()).collect();
        lights.converts(key, &t)
    };
    assert!(asks("9001", &["T01", "T02"]) && asks("main", &["9001:T02"]));
    assert!(!asks("9001", &["T01"]) && !asks("9001", &["T09"]));
}
