//! A MEMORY STEP IS GIVEN BACK (470 T61): on 2026-12-02 the sampler stepped 3 to 2 at 03:58:35Z on the shared cap (7.38 of 10.00
//! GiB in use) and held 2 for nine hours while memory had room - the all-calm up never held (build-slot waits under their line in 31
//! of 2,977 samples), and its 20-minute host window never filled (the sampler re-ran itself 111 times, a median 7.6 min apart).

use serde_json::json;

use super::super::{
    decide, decide_owed, Adjuster, Owed, Reason, Seen, HOST_UP_S, MEM_UP_S, SLOT_LINE,
};
use l7r_shared::builder_auto;

/// A sample with room in the shared cap (2.6 of 10 GiB) and build-slot waits over their line but for one sample in ten (the
/// 2026-12-02 shape: never held over for the down's window, never under for the up's).
fn roomy(at: u64) -> Seen {
    Seen {
        at,
        host300: Some(1.0),
        busy: Vec::new(),
        held: 2,
        slot: Some(if at % 100 == 0 { 0.0 } else { SLOT_LINE + 9.0 }),
        mem: Some((2.6, 10.0)),
        pids: None,
        line: None,
    }
}

fn hist(end: u64, secs: u64, f: impl Fn(u64) -> Seen) -> Vec<Seen> {
    (0..=secs / 10).map(|i| f(end - secs + i * 10)).collect()
}

#[test]
fn a_memory_step_is_given_back_once_its_room_has_held_whatever_the_all_calm_up_says() {
    let h = hist(10_000, MEM_UP_S, roomy);
    // RED FIRST (the old rule): the all-calm up never holds here, so the count stays at the floor
    assert_eq!(decide(&h, 2, 4, None, 10), None);
    // one memory step owed: given back, and owed no more
    let up = decide_owed(&h, 2, 4, None, 10, Owed::of(Reason::Mem, 1)).unwrap();
    assert_eq!((up.to, up.owed), (3, Owed::default()));
    assert!(up.why.starts_with("a memory step given back (470 T61): shared memory room over 3.04 GiB and the handout's reading under its line for 10 min (7.40 GiB now), no step-down reading held"), "{}", up.why);
    // never past the ceiling, never within the gap
    assert_eq!(
        decide_owed(&h, 4, 4, None, 10, Owed::of(Reason::Mem, 1)),
        None
    );
    assert_eq!(
        decide_owed(&h, 2, 4, Some(10_000 - 10), 10, Owed::of(Reason::Mem, 1)),
        None
    );
    // room short inside the window, or a down reading now (another container busy): none
    let mut tight = h.clone();
    tight[3].mem = Some((9.0, 10.0));
    assert_eq!(
        decide_owed(&tight, 2, 4, None, 10, Owed::of(Reason::Mem, 1)),
        None
    );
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
    // a history short of the memory window: none
    assert_eq!(
        decide_owed(&h[3..], 2, 4, None, 10, Owed::of(Reason::Mem, 1)),
        None
    );
}

#[test]
fn a_step_down_on_memory_owes_one_back_and_another_reading_s_owes_its_own() {
    let full = hist(10_000, 30, |at| Seen {
        mem: Some((9.8, 10.0)),
        ..roomy(at)
    });
    assert_eq!(
        decide_owed(&full, 4, 4, None, 10, Owed::of(Reason::Mem, 1))
            .unwrap()
            .owed,
        Owed::of(Reason::Mem, 2)
    );
    let busy = hist(10_000, 30, |at| Seen {
        busy: vec![("442119b53894".to_owned(), 11.0, 0.1)],
        ..roomy(at)
    });
    // 470 T62: another reading's step is owed to that reading
    let owed = decide_owed(&busy, 4, 4, None, 10, Owed::of(Reason::Mem, 1))
        .unwrap()
        .owed;
    assert_eq!((owed.get(Reason::Mem), owed.get(Reason::Busy)), (1, 1));
}

#[test]
fn the_record_carries_what_memory_is_owed_and_an_older_record_reads_it_from_its_why() {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-mirror");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    // the stuck record of 2026-12-02 (no mem_owed): its why names the shared cap, so one step is owed
    let at0: u64 = 1_796_183_915;
    std::fs::write(
        builder_auto::path(&common),
        json!({"count": 2, "ceiling": 4, "at": at0, "from": 3, "why": "the containers' shared memory cap: 7.38 of 10.00 GiB in use (anon + kernel), 2.62 GiB of room, under a compile's peak 2.54 + margin 0.5 GiB"}).to_string(),
    )
    .unwrap();
    let mut a = Adjuster::new();
    let mut said = None;
    let end = at0 + 3600;
    for at in (end - MEM_UP_S..=end).step_by(10) {
        let mut row = json!({"host": {"io_full": [0.0, 0.0, 0.5]}, "others": [], "shared": {"max": 10_737_418_240_u64, "used": 2_791_728_742_u64}});
        said = a.after(&common, &mut row, at, 4, 10).or(said);
    }
    let said = said.unwrap();
    assert!(
        said.contains("builders 2 -> 3 (ceiling 4): a memory step given back"),
        "{said}"
    );
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(
        (rec["count"].as_u64(), rec["mem_owed"].as_u64()),
        (Some(3), Some(0))
    );
}

/// An older record whose step down was on the handout's memory reading (no `mem_owed`) owes that step back too, as one on the
/// shared cap does.
#[test]
fn an_older_record_stepped_on_the_handout_s_reading_is_given_its_step_back() {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-mirror-line");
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
    for at in (end - MEM_UP_S..=end).step_by(10) {
        let mut row = json!({"host": {"io_full": [0.0, 0.0, 0.5]}, "others": [], "shared": {"max": 10_737_418_240_u64, "used": 2_791_728_742_u64}});
        let _ = a.after(&common, &mut row, at, 4, 10);
    }
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(rec["count"].as_u64(), Some(3));
}

#[test]
fn a_sampler_re_run_takes_its_history_back_from_its_own_samples_file() {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-seed");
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
    let a = Adjuster::seeded(&file, end, 10);
    assert_eq!(a.hist.first().map(|s| s.at), Some(end - HOST_UP_S - 10));
    assert_eq!(a.hist.last().map(|s| s.at), Some(end - 10));
    assert_eq!(a.hist[0].held, 1);
    // RED FIRST: a fresh adjuster has none, so the all-calm up waits its 20 minutes after every re-run
    assert!(Adjuster::new().hist.is_empty());
    // a missing file seeds nothing
    assert!(Adjuster::seeded(&dir.join("none"), end, 10).hist.is_empty());
}
