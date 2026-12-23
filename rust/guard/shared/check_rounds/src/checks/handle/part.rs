// The check state as an Agent call's launch or return asks it first (451 T490, 502 T44): whether a dispatch of it is named, from the
// rows of `dispatches` alone, read with no lock. A plain Agent call no check names parsed the whole state to find that none was. The
// other keys, and a row's other fields, are scanned and checked as JSON but not made values. A text this read cannot take (not JSON,
// not an object at the top, a row that is not an object) is parsed whole, as `load` reads it.

use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use crate::checks::{parsed, text};
use l7r_base::pyjson::falsy;

// What `concerns` reads of one dispatch: its agent, its state, whether its `wave` and `reply` are set (not `falsy`), and
// its dispatch time `t` (a number, else 0), which bounds a wave row's wait (451 T505).
#[derive(Debug, Default, PartialEq)]
pub(super) struct Row {
    pub(super) aid: String,
    pub(super) state: String,
    pub(super) wave: bool,
    pub(super) reply: bool,
    pub(super) t: f64,
}

impl Row {
    // A row read from its value, as `concerns` read it before 451 T490.
    pub(super) fn of(d: &Value) -> Self {
        Self {
            aid: text(d, "aid").to_owned(),
            state: text(d, "state").to_owned(),
            wave: !falsy(d.get("wave")),
            reply: !falsy(d.get("reply")),
            t: time_of(d.get("t")),
        }
    }
}

// A row's `t` as `rounds::t_of` reads it: a number, else 0.
fn time_of(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}

// `dispatches`' rows of the state file at `path`.
pub(super) fn rows_at(path: &Path) -> HashMap<String, Row> {
    rows_in(&std::fs::read_to_string(path).unwrap_or_default())
}

// `dispatches`' rows of the state `text`, scanned, or parsed whole where the scan cannot take it.
pub(super) fn rows_in(text: &str) -> HashMap<String, Row> {
    let mut de = serde_json::Deserializer::from_str(text);
    Top.deserialize(&mut de)
        .and_then(|got| de.end().map(|()| got))
        .ok()
        .or_else(|| rows_of(&parsed(text)))
        .unwrap_or_default()
}

// `dispatches`' rows of a whole state, as [`Row::of`] reads each; None where it holds no object of them.
fn rows_of(value: &Value) -> Option<HashMap<String, Row>> {
    let rows = value.get("dispatches")?.as_object()?;
    Some(rows.iter().map(|(k, d)| (k.clone(), Row::of(d))).collect())
}

// The top level: `dispatches`' rows, every other key scanned.
struct Top;

impl<'de> DeserializeSeed<'de> for Top {
    type Value = HashMap<String, Row>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Top {
    type Value = HashMap<String, Row>;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("the check state")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
        let mut rows = HashMap::new();
        while let Some(k) = m.next_key::<String>()? {
            if k == "dispatches" {
                rows = m.next_value_seed(Rows)?;
            } else {
                m.next_value_seed(Skip)?;
            }
        }
        Ok(rows)
    }
}

// `dispatches`, each row read as [`Row`]; a later row of the same key replaces an earlier, as the whole parse keeps the last.
struct Rows;

impl<'de> DeserializeSeed<'de> for Rows {
    type Value = HashMap<String, Row>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Rows {
    type Value = HashMap<String, Row>;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("the dispatches")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
        let mut rows = HashMap::new();
        while let Some(k) = m.next_key::<String>()? {
            rows.insert(k, m.next_value_seed(OneRow)?);
        }
        Ok(rows)
    }
}

// One dispatch: `aid`, `state` and `t` as values, `wave` and `reply` as their truth, every other field scanned.
struct OneRow;

impl<'de> DeserializeSeed<'de> for OneRow {
    type Value = Row;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Row, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for OneRow {
    type Value = Row;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a dispatch")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Row, A::Error> {
        let mut row = Row::default();
        while let Some(k) = m.next_key::<String>()? {
            match k.as_str() {
                "aid" => row.aid = text_of(m.next_value()?),
                "state" => row.state = text_of(m.next_value()?),
                "wave" => row.wave = m.next_value_seed(Skip)?,
                "reply" => row.reply = m.next_value_seed(Skip)?,
                "t" => row.t = time_of(Some(&m.next_value()?)),
                _ => {
                    m.next_value_seed(Skip)?;
                }
            }
        }
        Ok(row)
    }
}

// A field as `text` reads it: its string, or "".
fn text_of(v: Value) -> String {
    match v {
        Value::String(s) => s,
        _ => String::new(),
    }
}

// Any value scanned through `deserialize_any`, never made one, answering whether it is set (not `falsy`). Not `IgnoredAny`'s own
// scan, which takes a number past f64 the whole parse refuses (451 T493's `1e400`): this one parses every token as `Value` does,
// so a text it takes is one the whole parse takes. `IgnoredAny` in its place was measured and left (451 T506): -2.1 to 1.2 ms a
// hook, inside the noise, on a copy of the clone's 2.6 MB state, 2026-11-27.
struct Skip;

impl<'de> DeserializeSeed<'de> for Skip {
    type Value = bool;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<bool, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Skip {
    type Value = bool;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("any JSON value")
    }
    fn visit_bool<E>(self, v: bool) -> Result<bool, E> {
        Ok(v)
    }
    fn visit_i64<E>(self, v: i64) -> Result<bool, E> {
        Ok(v != 0)
    }
    fn visit_u64<E>(self, v: u64) -> Result<bool, E> {
        Ok(v != 0)
    }
    fn visit_f64<E>(self, v: f64) -> Result<bool, E> {
        Ok(v != 0.0)
    }
    fn visit_str<E>(self, v: &str) -> Result<bool, E> {
        Ok(!v.is_empty())
    }
    fn visit_unit<E>(self) -> Result<bool, E> {
        Ok(false)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<bool, A::Error> {
        let mut set = false;
        while s.next_element_seed(Skip)?.is_some() {
            set = true;
        }
        Ok(set)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<bool, A::Error> {
        let mut set = false;
        while m.next_key_seed(Skip)?.is_some() {
            m.next_value_seed(Skip)?;
            set = true;
        }
        Ok(set)
    }
}

#[cfg(test)]
mod tests;
