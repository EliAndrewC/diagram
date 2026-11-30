//! THE OTHER CONTAINERS IN THE REPORT (feature 461 T230): beneath the table, the host's pressure beside this container's own and
//! their gap (host well above own is another container's load), then each other container the samples saw through `host-diag` -
//! its samples, io full avg60 and CPU cores median and max, its peak process memory (anon + kernel, 461 T256; `memory.current`
//! in a sample before it) - and how many samples could not read the others, with the last reason; the containers' shared memory
//! cap, its use median and max and its least room (461 T256); and the builder count's steps in the window (461 T231: the lane log's `builders-auto` knob lines).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::{median, Sample, GIB};

/// `[median, max]` of `values`, `-` where there are none.
fn mm(values: &mut [f64], places: usize) -> String {
    if values.is_empty() {
        return "-".to_owned();
    }
    values.sort_by(f64::total_cmp);
    let max = values.last().copied().unwrap_or(0.0);
    format!("{:.places$} / {max:.places$}", median(values))
}

/// The lines beneath the table over `window`; empty where no sample holds a reading of these (a sample before 461 T230).
#[must_use]
pub(super) fn lines(window: &[Sample], common: &Path) -> String {
    if !window.iter().any(|s| s.row.contains_key("host")) {
        return String::new();
    }
    let mut out = pressure(window);
    out.push_str(&others(window));
    out.push_str(&steps(window, common));
    out
}

/// The host's pressure against this container's own, and their gap.
fn pressure(window: &[Sample]) -> String {
    let mut out = String::new();
    let avg =
        |s: &Sample, place: &str, key: &str, i: usize| s.row.get(place)?.get(key)?.get(i)?.as_f64();
    let _ = writeln!(out, "  host against own pressure (461 T230; /proc/pressure is every container's, the cgroup's this one's), median / max of the samples:");
    for (label, key, i) in [
        ("io full avg60", "io_full", 1),
        ("io full avg300", "io_full", 2),
        ("cpu some avg60", "cpu_some", 1),
        ("memory full avg60", "mem_full", 1),
    ] {
        let mut host: Vec<f64> = window
            .iter()
            .filter_map(|s| avg(s, "host", key, i))
            .collect();
        let mut own: Vec<f64> = window
            .iter()
            .filter_map(|s| avg(s, "own", key, i))
            .collect();
        let mut gap: Vec<f64> = window
            .iter()
            .filter_map(|s| Some(avg(s, "host", key, i)? - avg(s, "own", key, i)?))
            .collect();
        let _ = writeln!(
            out,
            "    {label}: host {} %, own {} %, host over own {} %",
            mm(&mut host, 1),
            mm(&mut own, 1),
            mm(&mut gap, 1)
        );
    }
    out
}

/// Each other container the samples saw, and the samples that could not read them.
fn others(window: &[Sample]) -> String {
    let mut out = String::new();
    let mut seen: BTreeMap<String, (usize, Vec<f64>, Vec<f64>, f64)> = BTreeMap::new();
    let (mut unknown, mut why) = (0, String::new());
    for s in window {
        if let Some(w) = s.row.get("others_unknown").and_then(Value::as_str) {
            unknown += 1;
            w.clone_into(&mut why);
        }
        for o in s
            .row
            .get("others")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let e = seen
                .entry(o["id"].as_str().unwrap_or("?").to_owned())
                .or_default();
            e.0 += 1;
            e.1.extend(o["io_full"][1].as_f64());
            e.2.extend(o["cpu_cores"].as_f64());
            e.3 = e.3.max(
                o["proc"]
                    .as_f64()
                    .or_else(|| o["mem"].as_f64())
                    .unwrap_or(0.0),
            );
        }
    }
    let last = if why.is_empty() {
        String::new()
    } else {
        format!(", the last: {why}")
    };
    let _ = writeln!(out, "  other containers (host-diag; this one is the scope whose memory.current matches its own within 2%): {} seen; {unknown} samples unknown{last}", seen.len());
    if !seen.is_empty() {
        let _ = writeln!(out, "    scope | samples | io full avg60 % median / max | cpu cores median / max | process memory GiB peak (anon + kernel)");
    }
    for (id, (n, mut io, mut cores, mem)) in seen {
        let _ = writeln!(
            out,
            "    {id} | {n} | {} | {} | {:.2}",
            mm(&mut io, 1),
            mm(&mut cores, 2),
            mem / GIB
        );
    }
    out.push_str(&shared(window));
    out
}

/// The containers' shared memory cap over the window (461 T256): its samples, use median and max, the cap, and the least room.
fn shared(window: &[Sample]) -> String {
    let (mut used, mut cap, mut least) = (Vec::new(), 0.0_f64, f64::INFINITY);
    for s in window {
        let Some(sh) = s.row.get("shared") else {
            continue;
        };
        let (Some(u), Some(m)) = (sh["used"].as_f64(), sh["max"].as_f64()) else {
            continue;
        };
        used.push(u / GIB);
        cap = cap.max(m / GIB);
        least = least.min((m - u) / GIB);
    }
    if used.is_empty() {
        return String::new();
    }
    let n = used.len();
    format!(
        "  the containers' shared memory cap (461 T256; anon + kernel of their slice): {n} samples, used {} GiB median / max of {cap:.2}, least room {least:.2} GiB\n",
        mm(&mut used, 2)
    )
}

/// The builder count's own steps in the window (the lane log's `builders-auto` knob lines).
fn steps(window: &[Sample], common: &Path) -> String {
    let mut out = String::new();
    let (Some(first), Some(last)) = (window.first(), window.last()) else {
        return out;
    };
    let lane =
        std::fs::read_to_string(l7r_shared::lane_log::write::path(common)).unwrap_or_default();
    let word = |v: &Value, k: &str| v[k].as_str().unwrap_or("?").to_owned();
    let steps: Vec<String> = lane
        .lines()
        .filter(|l| l.contains("builders-auto"))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["knob"] == "builders-auto")
        .filter(|v| {
            v["utc"]
                .as_str()
                .is_some_and(|u| u >= first.utc.as_str() && u <= last.utc.as_str())
        })
        .map(|v| {
            format!(
                "    {} {} -> {}: {}",
                word(&v, "utc"),
                word(&v, "from"),
                word(&v, "to"),
                word(&v, "why")
            )
        })
        .collect();
    let _ = writeln!(
        out,
        "  the builder count's own steps (461 T231, the lane log's builders-auto lines): {}",
        steps.len()
    );
    for s in steps {
        let _ = writeln!(out, "{s}");
    }
    out
}

#[cfg(test)]
mod tests;
