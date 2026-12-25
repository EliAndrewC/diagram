// A memory step is given back. All may never be calm at once (build-slot waits seldom stay under their line for long, and a sampler
// that re-runs itself every few minutes loses a history it holds in memory), so a step given back only then can hold the count at
// the floor for hours while memory has room. A memory step a record still owes is given back once the limit has been whole for its
// window, whatever the other readings say.

use serde_json::json;

use super::super::{
    decide, decide_owed, Adjuster, Lines, Owed, Reason, Seen, HOST_UP_S, MEM_UP_S, SLOT_LINE,
};
use l7r_lane::builder_auto;

// The span these records' rows cover.
const WINDOW_S: u64 = 600;

// A sample with build-slot waits over their line but for one sample in ten: never held over for the down's window, never under for
// the up's.
fn roomy(at: u64) -> Seen {
    Seen {
        at,
        host300: Some(1.0),
        busy: Vec::new(),
        held: 2,
        slot: Some(if at % 100 == 0 { 0.0 } else { SLOT_LINE + 9.0 }),
        pids: None,
        mem: None,
    }
}

fn hist(end: u64, secs: u64, f: impl Fn(u64) -> Seen) -> Vec<Seen> {
    (0..=secs / 10).map(|i| f(end - secs + i * 10)).collect()
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_memory_step_is_given_back_on_its_own_window_whatever_the_all_calm_up_says() {
    let h = hist(10_000, MEM_UP_S, roomy);
    // the all-calm up never holds here, so with nothing owed the count stays at the floor
    assert_eq!(decide(&h, 2, 4, None, 10), None);
    // one memory step owed: given back, and owed no more
    let up = decide_owed(&h, 2, 4, None, 10, Owed::of(Reason::Mem, 1)).unwrap();
    assert_eq!((up.to, up.owed), (4, Owed::default()));
    assert_eq!(up.why, "a memory step given back: the memory limit whole for 10 min, no step-down reading held (1 owed)");
    // never past the ceiling, never within the gap
    assert_eq!(
        decide_owed(&h, 4, 4, None, 10, Owed::of(Reason::Mem, 1)),
        None
    );
    assert_eq!(
        decide_owed(&h, 2, 4, Some(10_000 - 10), 10, Owed::of(Reason::Mem, 1)),
        None
    );
    // a down reading now (another container busy): none
    let mut busy = h.clone();
    let n = busy.len();
    busy[n - 1].busy = vec![("442119b53894".to_owned(), 11.0, 0.1)];
    assert_eq!(
        decide_owed(&busy, 2, 4, None, 10, Owed::of(Reason::Mem, 1)),
        None
    );
    // the slot waits held over their line for their window: that rule's own down reading, so no up
    let hot = hist(10_000, HOST_UP_S, |at| Seen {
        slot: Some(SLOT_LINE + 9.0),
        ..roomy(at)
    });
    assert_eq!(
        decide_owed(&hot, 2, 4, None, 10, Owed::of(Reason::Mem, 1)),
        None
    );
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn another_reading_s_step_is_owed_to_it_beside_a_memory_step_still_owed() {
    let busy = hist(10_000, 30, |at| Seen {
        busy: vec![("442119b53894".to_owned(), 11.0, 0.1)],
        ..roomy(at)
    });
    // another reading's step is owed to that reading
    let owed = decide_owed(&busy, 4, 4, None, 10, Owed::of(Reason::Mem, 1))
        .unwrap()
        .owed;
    assert_eq!((owed.get(Reason::Mem), owed.get(Reason::Busy)), (1, 1));
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_record_carries_what_memory_is_owed_and_an_older_record_reads_it_from_its_why() {
    let dir = l7r_base::tempdir::TempDir::new("adjust-mirror");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    // a record with no `owed` or `mem_owed`: its why names the shared cap, so one step is owed
    let at0: u64 = 1_796_183_915;
    std::fs::write(
        builder_auto::path(&common),
        json!({"count": 2, "ceiling": 4, "at": at0, "from": 3, "why": "the containers' shared memory cap: 7.38 of 10.00 GiB in use (anon + kernel), 2.62 GiB of room, under a compile's peak 2.54 + margin 0.5 GiB"}).to_string(),
    )
    .unwrap();
    let mut a = Adjuster::new();
    let mut said = None;
    let end = at0 + 3600;
    // the host's io between its lines, so that the all-calm up does not hold
    for at in (end - WINDOW_S..=end).step_by(10) {
        let mut row = json!({"host": {"io_full": [0.0, 0.0, 4.0]}, "others": [], "shared": {"max": 10_737_418_240_u64, "used": 2_791_728_742_u64}});
        said = a.after(&common, &mut row, at, 4, 10).or(said);
    }
    let said = said.unwrap();
    assert!(
        said.contains("builders 2 -> 4 (ceiling 4): a memory step given back"),
        "{said}"
    );
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(
        (rec["count"].as_u64(), rec["mem_owed"].as_u64()),
        (Some(4), Some(0))
    );
}

// A record with no `mem_owed` whose step down was on the handout's memory reading owes that step back too, as one on the shared cap
// does.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn an_older_record_stepped_on_the_handout_s_reading_is_given_its_step_back() {
    let dir = l7r_base::tempdir::TempDir::new("adjust-mirror-line");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let at0: u64 = 1_796_183_915;
    std::fs::write(
        builder_auto::path(&common),
        json!({"count": 2, "ceiling": 4, "at": at0, "from": 3, "why": "the handout's memory reading past its line for 5 min: 6.1 of a 5.6 GiB line"}).to_string(),
    )
    .unwrap();
    let mut a = Adjuster::new();
    let end = at0 + 3600;
    for at in (end - WINDOW_S..=end).step_by(10) {
        let mut row = json!({"host": {"io_full": [0.0, 0.0, 0.5]}, "others": [], "shared": {"max": 10_737_418_240_u64, "used": 2_791_728_742_u64}});
        let _ = a.after(&common, &mut row, at, 4, 10);
    }
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(rec["count"].as_u64(), Some(4));
}

#[test]
fn a_sampler_re_run_takes_its_history_back_from_its_own_samples_file() {
    let dir = l7r_base::tempdir::TempDir::new("adjust-seed");
    let file = dir.join("mem-samples.jsonl");
    let end: u64 = 1_796_200_000;
    let mut text = String::from("{\"utc\": \"a partial line\"\n");
    // a row older than the longest window is left; a row without a time is skipped
    for at in (end - HOST_UP_S - 600..end).step_by(10) {
        let utc = super::super::super::utc(at);
        text +=
            &json!({"utc": utc, "host": {"io_full": [0.0, 0.0, 0.5]}, "others": [], "held": ["a"]})
                .to_string();
        text.push('\n');
    }
    text += "{\"host\": {}}\nnot json\n";
    std::fs::write(&file, text).unwrap();
    let a = Adjuster::seeded(&file, end, 10, &Lines::UNSET);
    assert_eq!(a.hist.first().map(|s| s.at), Some(end - HOST_UP_S - 10));
    assert_eq!(a.hist.last().map(|s| s.at), Some(end - 10));
    assert_eq!(a.hist[0].held, 1);
    // a fresh adjuster has none, so without the seed the all-calm up would wait its 10 minutes after every re-run
    assert!(Adjuster::new().hist.is_empty());
    // a missing file seeds nothing
    assert!(Adjuster::seeded(&dir.join("none"), end, 10, &Lines::UNSET)
        .hist
        .is_empty());
}
