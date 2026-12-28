// The report's line on how fast the processor was let run over the window: beside the load, what a step's processor seconds need before two
// spans of them are compared, since they grow as the speed falls.

use serde_json::{Map, Value};

use super::median;

// The line for `rows`, each its time and its sample's fields; the throttled time is the sum of the rises between two samples no more than
// `gap_s` apart, one that fell (the machine started again) left out.
pub fn line(rows: &[(f64, &Map<String, Value>)], gap_s: f64) -> String {
    let sorted = |key: &str| {
        let mut v: Vec<f64> = rows
            .iter()
            .filter_map(|(_, r)| r.get(key)?.as_f64())
            .collect();
        v.sort_by(f64::total_cmp);
        v
    };
    // a figure as `<name> <mean> (median <m>, <least> to <most>) <unit>`
    let told = |name: &str, key: &str, unit: &str, places: usize| {
        let v = sorted(key);
        let (Some(least), Some(most)) = (v.first(), v.last()) else {
            return format!("{name} not on record");
        };
        #[expect(clippy::cast_precision_loss, reason = "a count of samples")]
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        format!(
            "{name} {mean:.places$} {unit} at the mean (median {:.places$}, {least:.places$} to {most:.places$})",
            median(&v)
        )
    };
    let held = sorted("cpu_ghz").len();
    if held == 0 {
        return "  processor: no speed in these samples (written since S2300)\n".to_owned();
    }
    let throttled: f64 = rows
        .windows(2)
        .filter(|w| w[1].0 - w[0].0 <= gap_s)
        .filter_map(|w| {
            let at = |i: usize| w[i].1.get("pkg_throttle_ms")?.as_f64();
            Some(at(1)? - at(0)?)
        })
        .filter(|rise| *rise > 0.0)
        // from 0, since an empty sum of floats is -0 and prints so
        .fold(0.0, |all, rise| all + rise);
    format!(
        "  processor, over the {held} samples that hold it: {}; {}; {}; the package throttled {throttled:.0} ms. Processor seconds times speed is nearly the work done, but for waits on memory (docs/process/measurement/part-3.md, section 8)\n",
        told("speed", "cpu_ghz", "GHz", 2),
        told("temperature", "cpu_temp_c", "C", 0),
        told("sustained power limit", "cpu_limit_w", "W", 1),
    )
}

#[cfg(test)]
mod tests;
