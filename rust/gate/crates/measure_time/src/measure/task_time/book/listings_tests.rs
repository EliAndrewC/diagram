// The batches' listings, read once, give every (feature number, task) the batches that [`Batch::listed`] finds, in their order,
// each by the name it lists the task by.

use super::tier::{listings, Batch};

fn batch(feature: &str, tasks: &[&str]) -> Batch {
    Batch {
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        ..Batch::default()
    }
}

#[test]
fn the_listings_find_what_a_scan_of_every_batch_finds() {
    let batches = [
        batch("451-x", &["T1", "T2"]),
        // a batch of several features' tasks: its own plain, another feature's as `<f>:T<n>`, one task named both ways
        batch("464-tier", &["462:T5", "T1", "451:T2", "464:T1"]),
        batch("451-y", &["T2", "451:T2"]),
        batch("", &["T9"]),
    ];
    let ix = listings(&batches);
    for number in ["451", "462", "464", "", "999"] {
        for task in ["T1", "T2", "T5", "T9", "462:T5", "T3"] {
            let scan: Vec<(usize, &str)> = batches
                .iter()
                .enumerate()
                .filter_map(|(b, x)| Some((b, x.listed(number, task)?)))
                .collect();
            let got = ix.get(&(number, task)).cloned().unwrap_or_default();
            assert_eq!(got, scan, "{number} {task}");
        }
    }
    assert_eq!(ix[&("451", "T2")], [(0, "T2"), (1, "451:T2"), (2, "T2")]);
    assert_eq!(ix[&("464", "T1")], [(1, "T1")]);
}
