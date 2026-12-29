// HOW BUSY THE MACHINE WAS over a span, from the memory sampler's lines (`karo-events/samples`, one every ten seconds), for every tool that
// prints or judges a time: the same step takes six times as long on a busy machine, so a time alone says nothing of the change it is held
// against.
//
// The one figure a time is judged with is the share of the time that some process here waited for a processor (`own.cpu_some`, the kernel's
// average of a minute): with the times of four steps nobody changed it went as closely as the load average does, and it counts what waited
// here and not what ran (docs/process/
// DECISION_REMEASURED_AT_TRIGGER/measurements/2026-12-28/time-beside-load). The disk's and the memory's stand beside it, to be read, and so
// does the processors' mean speed: whether it makes the figure go closer could not be told from its first samples (speed-beside-load/ there).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

use std::io::{BufRead as _, BufReader};
use std::path::Path;

use karo_os::iso;
use serde_json::{json, Value};

// The samples' folder, under the git common directory (`measure_where`'s `shared/samples.rs` reads it by the same name).
const DIR: &str = "karo-events/samples";
// The processor stall, in per cent, that adds an idle machine's time once more to a step: 11.5, 12.2, 12.7 and 13.4 for four steps nobody
// changed, over 11,244 runs of 2026-12-26 to 28.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const DOUBLES: f64 = 12.0;
// How many times as long an unchanged step takes in one span as in another from which the load is said to have moved. Of three tried on three
// unchanged steps, hour against hour, it caught the most false misses: 18 of 24 on days it was not chosen by, where 1.25 caught 7 (the same
// folder's past-cases.txt).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
const MOVES: f64 = 1.1;
// How far a time strays beside what the load makes of it: of four tried by the same count the least, a wider one letting off more real slowdowns.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
pub const DIFFERS: f64 = 1.25;

// The mean of a span's samples: the per cent of the time that some process waited for a processor, and that all waited for the disk or for
// memory; and the processors' mean speed in GHz, over the `sped` samples of them that hold it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Load {
    pub cpu: f64,
    pub disk: f64,
    pub memory: f64,
    pub samples: u32,
    pub ghz: f64,
    pub sped: u32,
}

impl Load {
    fn add(&mut self, own: &Value) {
        let minute = |k: &str| own[k][1].as_f64().unwrap_or_default();
        self.samples += 1;
        let n = f64::from(self.samples);
        self.cpu += (minute("cpu_some") - self.cpu) / n;
        self.disk += (minute("io_full") - self.disk) / n;
        self.memory += (minute("mem_full") - self.memory) / n;
    }

    // The speed a sample's line holds, which one written before S2300, or on a host that shows none, does not.
    fn add_speed(&mut self, line: &str) {
        let speed = line.split_once("\"cpu_ghz\":").map(|(_, rest)| rest);
        let speed = speed.and_then(|r| r.split([',', '}']).next()?.parse::<f64>().ok());
        if let Some(ghz) = speed {
            self.sped += 1;
            self.ghz += (ghz - self.ghz) / f64::from(self.sped);
        }
    }

    // As a record keeps it, to a tenth, the speed to a hundredth where one is held.
    #[must_use]
    pub fn kept(&self) -> Value {
        let tenth = |x: f64| (x * 10.0).round() / 10.0;
        let mut kept =
            json!({"cpu": tenth(self.cpu), "disk": tenth(self.disk), "memory": tenth(self.memory)});
        if self.sped > 0 {
            kept["ghz"] = json!((self.ghz * 100.0).round() / 100.0);
        }
        kept
    }

    // The mean speed in words, with how many of the samples hold one where not all do; nothing where none does.
    fn speed(&self) -> String {
        let part = match self.sped {
            0 => return String::new(),
            n if n == self.samples => String::new(),
            n => format!(" (by {n} of {} samples)", self.samples),
        };
        format!(", at a mean processor speed of {:.2} GHz{part}", self.ghz)
    }
}

// The load over `spans` together, each its two ends in UTC seconds; none where no sample falls in them.
#[must_use]
pub fn over(common: &Path, spans: &[(f64, f64)]) -> Option<Load> {
    let first = spans.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
    let mut load = Load::default();
    for e in std::fs::read_dir(common.join(DIR)).ok()?.flatten() {
        let written = e.metadata().ok().and_then(|m| m.modified().ok());
        let written = written.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        let mine = e.file_name().to_string_lossy().starts_with("mem-samples");
        if !mine || written.is_none_or(|w| w.as_secs_f64() < first) {
            continue;
        }
        let Ok(file) = std::fs::File::open(e.path()) else {
            continue;
        };
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            // the time and the one reading alone are parsed: a week holds 60,000 lines of 2 kB
            let at = line.strip_prefix("{\"utc\":\"").and_then(|l| l.get(..20));
            let Some(at) = at.and_then(iso::parse) else {
                continue;
            };
            if !spans.iter().any(|(from, to)| *from <= at && at < *to) {
                continue;
            }
            let own = line.split_once("\"own\":").map(|(_, rest)| rest);
            let own = own.and_then(|o| serde_json::Deserializer::from_str(o).into_iter().next());
            if let Some(Ok(own)) = own {
                load.add(&own);
                load.add_speed(&line);
            }
        }
    }
    (load.samples > 0).then_some(load)
}

// How many times as long a step nobody changed takes under `now` as under `before`; none where either is not on record.
#[must_use]
pub fn times(before: Option<&Load>, now: Option<&Load>) -> Option<f64> {
    let slowed = |l: &Load| 1.0 + l.cpu / DOUBLES;
    Some(slowed(now?) / slowed(before?))
}

// Which way the load moved a time by more than can be told apart: `Some(true)` made longer, `Some(false)` shorter, none where the two are
// near or not both on record.
#[must_use]
pub fn moved(times: Option<f64>) -> Option<bool> {
    let times = times?;
    (times >= MOVES || times <= 1.0 / MOVES).then_some(times > 1.0)
}

// A span's load in words.
#[must_use]
pub fn words(load: Option<&Load>) -> String {
    load.map_or_else(
        || "not on record".to_owned(),
        |l| {
            format!(
                "work waited for a processor {:.1}% of the time, for the disk {:.1}%, for memory {:.1}%{}",
                l.cpu,
                l.disk,
                l.memory,
                l.speed()
            )
        },
    )
}

// The load over `now` beside that over `before`, read from the clone's samples, in [`compared`]'s words.
#[must_use]
pub fn beside(common: &Path, before: (f64, f64), now: (f64, f64)) -> String {
    let of = |span| over(common, &[span]);
    compared(of(before).as_ref(), of(now).as_ref())
}

// Two spans' loads in words, and whether times of the two can be told apart from them.
#[must_use]
pub fn compared(before: Option<&Load>, now: Option<&Load>) -> String {
    let times = times(before, now);
    let said = match (times, moved(times)) {
        (None, _) => "so whether the load moved a time is not known".to_owned(),
        (Some(t), None) => format!("so a step nobody changed takes {t:.2} times as long now, too near to matter"),
        (Some(t), Some(_)) => format!("so a step nobody changed takes {t:.2} times as long now: a time that moved by about as much says nothing of a change"),
    };
    format!(
        "The machine before: {}; now: {}; {said}.",
        words(before),
        words(now)
    )
}

#[cfg(test)]
mod tests;
