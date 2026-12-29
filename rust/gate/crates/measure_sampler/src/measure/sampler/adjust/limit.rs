// The memory limit as the sampler reads it, and its change said (`karo_gate_memory::mem_limit` says what follows from it): the container's
// own `memory.max` and the shared slice's, each kept as last read, because a sample whose `host-diag` call failed names no slice,
// and that is no raised limit. A change writes one `owed` line of the lane's log, so that `make lane-wait` wakes the coordinating
// session, which tells the GM and does nothing else (`docs/process/container.md`, "The memory limit lowered while work runs"). The change
// the host makes each day ([`daily`]) is recorded alone.

use std::path::Path;

use karo_gate_memory::mem_limit;
use karo_gate_memory::memuse::gib;
use serde_json::{json, Value};

use super::MEM_UP_S;

mod daily;

// The `why` of the line a changed limit owes.
pub const WHY: &str = "memory-limit";

// The two limits as last read, bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limit {
    own: Option<u64>,
    shared: Option<u64>,
}

impl Limit {
    // The sample `row`'s limits taken, one it does not name kept.
    pub fn read(&mut self, row: &Value) {
        self.own = row["max"].as_u64().or(self.own);
        self.shared = row["shared"]["max"].as_u64().or(self.shared);
    }

    // The limit that binds: the lower of the two.
    #[must_use]
    pub fn now(&self) -> Option<u64> {
        self.own.into_iter().chain(self.shared).min()
    }

    // That limit put on `row` as `limit`.
    pub fn put(&self, row: &mut Value) {
        if let (Some(limit), Some(fields)) = (self.now(), row.as_object_mut()) {
            fields.insert("limit".to_owned(), Value::from(limit));
        }
    }
}

// A limit that changed (`was`, `now`) said to the coordinating session with what was stepped: `count` builders to `to` of the
// recorded `ceiling`, one step up adding at most `climb` (0: all of
// them), `gap_s` seconds after the last. Returns the line as `sampler.log` keeps it; none where the limit did not change or was not known before.
// PROCESS: COMPILER_PLACES_SHARED.limit_lowers_places
pub fn tell(
    common: &Path,
    at: u64,
    (was, now): (Option<u64>, Option<u64>),
    (count, to, ceiling): (usize, usize, usize),
    (climb, gap_s): (usize, u64),
) -> Option<String> {
    let (was, now) = was.zip(now).filter(|(a, b)| a != b)?;
    let builders = if count != to {
        format!("builders {count} to {to}")
    } else if now >= mem_limit::FULL && to < ceiling {
        let how = match climb {
            0 => "in one step".to_owned(),
            n => format!("{n} at a time, {} min apart,", gap_s / 60),
        };
        format!(
            "builders at {to} of {ceiling}, stepped back up {how} once the limit has been whole for {} min",
            MEM_UP_S / 60
        )
    } else {
        format!("builders stay at {to}")
    };
    let tokens = karo_lane::compiler_places::recorded(common);
    let wide = karo_lane::compiler_places::WIDE.recorded(common);
    let of = |limit: u64| {
        (
            mem_limit::wide(Some(limit), wide),
            mem_limit::tokens(Some(limit), tokens),
        )
    };
    let ((w0, t0), (w1, t1)) = (of(was), of(now));
    let day = daily::is(at, was, now);
    let told = if day {
        "The day's own change, told to nobody"
    } else {
        "Tell the GM this"
    };
    let line = format!(
        "lane: the memory limit changed, {} to {} GiB: {builders}; wide build slots {w0} to {w1}, compiler tokens {t0} to {t1}. {told}; stop no builder, the counts step themselves (docs/process/container.md, \"The memory limit lowered while work runs\")",
        gib(was),
        gib(now)
    );
    let utc = super::super::utc(at);
    let mut fields =
        json!({"why": WHY, "from": was, "to": now, "builders": [count, to], "line": line});
    if day {
        fields["info"] = json!(true);
    }
    let logged = karo_lane::lane_log::write::append(common, &utc, "owed", &fields)
        .err()
        .map_or_else(String::new, |e| format!(" (the lane's log: {e})"));
    Some(format!("{utc} {line}{logged}"))
}
