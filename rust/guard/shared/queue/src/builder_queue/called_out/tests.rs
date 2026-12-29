// What the GM called out lately is read in a title, and named where it stands behind other work.

use karo_lane::pool_hold::run as pool_run;
use karo_os::tempdir::TempDir;
use karo_os::testkit::tasks;

use super::{behind, fresh, quoted};
use crate::builder_queue::policy::ranked;
use crate::testkit::{git, OPEN_SPEC};

// The epoch seconds of `utc`.
fn at(utc: &str) -> f64 {
    karo_os::iso::epoch(utc)
}

const NOW: &str = "2026-12-28T12:00:00Z";

// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn his_words_are_read_to_the_end_of_their_quote() {
    let title = "it goes (the GM 2026-12-22, in chat: 'that\u{27}s one we need'), as The GM, 2026-12-23, 2:30 PM ET: \"so\" says";
    let want = [("2026-12-22", "that's one we need"), ("2026-12-23", "so")];
    assert_eq!(quoted(title), want);
}

// Would catch: a sentence that opens on `The GM` passed over, a message named by its date missed, and a rule cited by an old word of his, or
// a date that is not of his words, taken for a thing he just called out.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_title_is_fresh_by_a_quote_or_a_named_message_of_the_last_seven_days() {
    let now = at(NOW);
    for title in [
        "it goes. The GM, 2026-12-28: \"why hide that?\"",
        "it goes (the GM, 2026-12-22: 'show it to me')",
        "it goes, by the GM's message of 2026-12-27",
        "it goes, by his second message, 2026-12-27",
        "it goes (the GM, 2026-12-27, 2:30 PM ET)",
        "an old word (the GM, 2026-09-22: 'one') and a new (the GM, 2026-12-27: 'two')",
        "the machine's clock behind his day (the GM, 2026-12-29: 'x')",
    ] {
        assert!(fresh(title, now).is_some(), "{title}");
    }
    for title in [
        "it goes (the GM, 2026-12-20: 'show it to me')",
        "it goes, by the GM's message of 2026-12-20",
        "a figure of 2026-12-27, by the GM's ruling",
        "the guard's message of 2026-12-27 is too long",
        "a date that is none (the GM, 2026-13-45: 'x')",
        "a plain one",
    ] {
        assert_eq!(fresh(title, now), None, "{title}");
    }
}

// Would catch: a task he called out waiting unnamed behind plain work, and one named that has its place, or that only blocking work and
// others he called out stand before.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn what_he_called_out_is_named_where_it_stands_behind_other_work() {
    let dir = TempDir::new("called-out");
    let clone = dir.join("c");
    let feature = clone.join("specs/open/features/462-x");
    std::fs::create_dir_all(&feature).unwrap();
    git(&clone, &["init", "-q"]);
    std::fs::write(feature.join("spec.md"), OPEN_SPEC).unwrap();
    tasks::put(&feature, "- [ ] T1 [blocking] all stands\n- [ ] T2 one (the GM, 2026-12-28: 'this')\n- [ ] T3 plain\n- [ ] T4 two (the GM, 2026-12-27: 'that')\n- [ ] T5 three (the GM, 2026-12-27: 'those')\n- [ ] T6 old (the GM, 2026-11-27: 'then')\n");
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&clone, &["add", "-A"]);
    git(&clone, &[&who[..], &["commit", "-qm", "x"]].concat());
    let said = || {
        let r = ranked(&clone, "");
        assert_eq!(r.work.len(), 6);
        let named = behind(&clone, &r, at(NOW)).into_iter();
        named
            .map(|(n, key, id)| format!("{n} {key} {id}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(said(), ["4 462 T4", "5 462 T5"]);
    // one put first is answered for, and the other alone is said
    pool_run::write_priority(&clone.join(".git"), &["462 T4".to_owned()], "u").unwrap();
    assert_eq!(said(), ["5 462 T5"]);
    // a run list's tasks are placed too
    let list = pool_run::parse("462 T3 T5 T4 T2 T1 T6").unwrap();
    pool_run::set(&clone.join(".git"), &list, ("a set", "u"), (false, 0, 0)).unwrap();
    assert!(said().is_empty());
}
