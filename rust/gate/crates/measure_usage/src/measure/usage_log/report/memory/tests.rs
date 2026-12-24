// A task's memory from the samples: its holder's peak and mean, and the percentiles over the window's tasks.

use l7r_base::tempdir::TempDir;
use serde_json::json;

use super::super::{Known, Sum, Task};
use super::{cells, of, read, section, Mem};

const GIB: u64 = 1 << 30;

fn task(mem: Option<Mem>) -> Task {
    Task {
        name: String::new(),
        key: String::new(),
        mem,
        kind: String::new(),
        mends: Vec::new(),
        known: Known::Whole,
        sum: Sum::default(),
    }
}

#[test]
fn a_holder_s_peak_and_mean_are_over_the_samples_that_name_it() {
    let a = json!({"tree_pss": {"501 T12": GIB, "501 T1": 4 * GIB}}).to_string();
    let b = json!({"tree_pss": {"501 T12": 2 * GIB}}).to_string();
    // a line with no `tree_pss`, one that does not parse and one whose figure is no number: the first two not counted, the last a zero
    let lines = [
        a.as_str(),
        "{\"held\": []}",
        "{\"tree_pss\": ",
        b.as_str(),
        "{\"tree_pss\": {\"9 T9\": \"x\"}}",
    ];
    let got = of(lines.into_iter());
    assert_eq!(
        got["501 T12"],
        Mem {
            peak: 2 * GIB,
            mean: 1.5 * 2f64.powi(30)
        }
    );
    assert_eq!(
        got["501 T1"],
        Mem {
            peak: 4 * GIB,
            mean: 4.0 * 2f64.powi(30)
        }
    );
    assert_eq!(got["9 T9"].peak, 0);
    assert_eq!(cells(&task(got.get("501 T12").copied())), ["2.00", "1.50"]);
    assert_eq!(cells(&task(None)), ["-", "-"]);
}

#[test]
fn every_samples_file_kept_is_read() {
    let dir = TempDir::new("usage-memory");
    let samples = dir.join(crate::measure::shared::samples::DIR);
    std::fs::create_dir_all(&samples).unwrap();
    let line = |b: u64| format!("{}\n", json!({"tree_pss": {"501 T12": b}}));
    std::fs::write(samples.join("mem-samples.1.jsonl"), line(3 * GIB)).unwrap();
    std::fs::write(samples.join("mem-samples.jsonl"), line(GIB)).unwrap();
    assert_eq!(read(&dir)["501 T12"].peak, 3 * GIB);
    assert!(read(&dir.join("none")).is_empty());
}

#[test]
fn the_percentiles_are_the_nearest_rank_over_the_tasks_a_sample_names() {
    let mut out = String::new();
    section(&mut out, &[&task(None)]);
    assert!(out.ends_with("No task of the window is named by a sample.\n"));
    // peaks 1..=20 GiB, means half of each: p10 the 2nd, the median the 10th, p90 the 18th, p99 the 20th
    let tasks: Vec<Task> = (1..=20_u32)
        .map(|i| {
            let peak = u64::from(i) * GIB;
            task(Some(Mem {
                peak,
                mean: f64::from(i) * 2f64.powi(29),
            }))
        })
        .chain([task(None)])
        .collect();
    let all: Vec<&Task> = tasks.iter().collect();
    let mut out = String::new();
    section(&mut out, &all);
    assert!(out.contains("Over 20 task(s) named by a sample.\n"));
    assert!(out.contains("| peak | 2.00 | 10.00 | 18.00 | 20.00 |\n"));
    assert!(out.contains("| mean | 1.00 | 5.00 | 9.00 | 10.00 |\n"));
}
