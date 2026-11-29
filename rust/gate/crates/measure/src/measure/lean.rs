//! JSON lines read for the few fields a reader takes (462 T571): each line scanned once by serde, the fields named kept and every other
//! value passed over unbuilt, where `serde_json::Value` built each line's whole tree - a map of every key, each text copied - to read
//! three of them.
//!
//! WHY. `make task-time` over 2026-11-27T02:00Z-05:00Z (`--back 6h`) spent about 46 G instructions, 20.7 G of them reading the
//! transcripts' usage and tool rows (`where_time::columns::read_subagents`) and 15.7 G the event logs (`events::load_all`), mostly
//! `serde_json` building `Value` trees (`visit_map` 19 G inclusive), measured 2026-11-28 by callgrind after 462 T559.
//!
//! THE SAME ROWS. A field is read as `Value::pointer` read it: [`Text`] is a JSON text and nothing else, a value that is no object
//! holds no field, the last of a repeated key is the one kept (as a `Value` map keeps it), and a line that does not parse is no row.

use std::borrow::Cow;
use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::Deserialize;
use serde_json::Value;

/// The visits of a value that is not the one a reader wants: its default, a list or object passed over unbuilt.
macro_rules! lax_others {
    () => {
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("any value")
        }
        fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
            Ok(Self::Value::default())
        }
        fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
            Ok(Self::Value::default())
        }
        fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
            Ok(Self::Value::default())
        }
        fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
            Ok(Self::Value::default())
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(Self::Value::default())
        }
    };
}

/// [`lax_others`], and a text passed over too.
macro_rules! lax_text {
    () => {
        fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
            Ok(Self::Value::default())
        }
    };
}

/// [`lax_others`], and a list passed over too.
macro_rules! lax_seq {
    () => {
        fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
            IgnoredAny.visit_seq(seq).map(|_| Self::Value::default())
        }
    };
}

/// A value read as text: `Some` where it is a JSON text, `None` for any other value (scanned, never built).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Text<'a>(pub Option<Cow<'a, str>>);

impl Text<'_> {
    /// The text, where it was one.
    #[must_use]
    pub fn get(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

struct TextVisitor;

impl<'de> Visitor<'de> for TextVisitor {
    type Value = Text<'de>;
    lax_others!();
    lax_seq!();
    fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E> {
        Ok(Text(Some(Cow::Borrowed(v))))
    }
    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(Text(Some(Cow::Owned(v.to_owned()))))
    }
    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        IgnoredAny.visit_map(map).map(|_| Text(None))
    }
}

impl<'de> Deserialize<'de> for Text<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(TextVisitor)
    }
}

/// An object's key, borrowed where it holds no escape.
fn key<'de, A: MapAccess<'de>>(map: &mut A) -> Result<Option<Cow<'de, str>>, A::Error> {
    Ok(map.next_key::<Text<'de>>()?.and_then(|k| k.0))
}

/// The top-level text `key` of a JSON line: `Some` only where the line is an object whose last `key` is a text - `None` where the line
/// does not parse, is no object, or its `key` is missing or no text, which a reader then parses whole.
#[must_use]
pub fn top_text<'a>(line: &'a str, key: &str) -> Option<Cow<'a, str>> {
    let mut de = serde_json::Deserializer::from_str(line);
    let got = TopText(key).deserialize(&mut de).ok()?;
    de.end().ok()?;
    got.0
}

struct TopText<'k>(&'k str);

impl<'de> DeserializeSeed<'de> for TopText<'_> {
    type Value = Text<'de>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for TopText<'_> {
    type Value = Text<'de>;
    lax_others!();
    lax_text!();
    lax_seq!();
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = Text(None);
        while let Some(k) = key(&mut map)? {
            if k == self.0 {
                out = map.next_value()?;
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(out)
    }
}

/// What a usage reader takes of a transcript row: its `timestamp`, and its `message`'s `id`, `model`, `usage` (a `Value`, any value)
/// and, where asked, `content` (a `Value`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct UsageRow<'a> {
    /// `timestamp`, where a text.
    pub timestamp: Text<'a>,
    /// `message.id`, where a text.
    pub id: Text<'a>,
    /// `message.model`, where a text.
    pub model: Text<'a>,
    /// `message.usage`, any value; `None` where absent or `message` is no object.
    pub usage: Option<Value>,
    /// `message.content` where asked, any value.
    pub content: Option<Value>,
}

/// A transcript line's [`UsageRow`], its content read where `content`; `None` where it does not parse.
#[must_use]
pub fn usage_row(line: &str, content: bool) -> Option<UsageRow<'_>> {
    let mut de = serde_json::Deserializer::from_str(line);
    let row = UsageSeed(content).deserialize(&mut de).ok()?;
    de.end().ok()?;
    Some(row)
}

#[derive(Clone, Copy)]
struct UsageSeed(bool);

impl<'de> DeserializeSeed<'de> for UsageSeed {
    type Value = UsageRow<'de>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for UsageSeed {
    type Value = UsageRow<'de>;
    lax_others!();
    lax_text!();
    lax_seq!();
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = UsageRow::default();
        while let Some(k) = key(&mut map)? {
            match k.as_ref() {
                "timestamp" => out.timestamp = map.next_value()?,
                "message" => {
                    let m = map.next_value_seed(MessageSeed(self.0))?;
                    (out.id, out.model, out.usage, out.content) =
                        (m.id, m.model, m.usage, m.content);
                }
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(out)
    }
}

struct MessageSeed(bool);

impl<'de> DeserializeSeed<'de> for MessageSeed {
    type Value = UsageRow<'de>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for MessageSeed {
    type Value = UsageRow<'de>;
    lax_others!();
    lax_text!();
    lax_seq!();
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = UsageRow::default();
        while let Some(k) = key(&mut map)? {
            match k.as_ref() {
                "id" => out.id = map.next_value()?,
                "model" => out.model = map.next_value()?,
                "usage" => out.usage = Some(map.next_value()?),
                "content" if self.0 => out.content = Some(map.next_value()?),
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(out)
    }
}

/// What the tool-row reader takes of a transcript row: its `attachment`'s `type`, `prompt` and `timestamp`, and each block of its
/// `message.content` list.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ToolRow<'a> {
    /// `attachment.type`.
    pub kind: Text<'a>,
    /// `attachment.prompt`.
    pub prompt: Text<'a>,
    /// `attachment.timestamp`.
    pub at: Text<'a>,
    /// `message.content`'s blocks, none where it is no list.
    pub blocks: Vec<Block<'a>>,
}

/// One content block: its `name`, `id`, and `input`'s `command`, `task_id` and `shell_id`, each where a text.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Block<'a> {
    /// `name`.
    pub name: Text<'a>,
    /// `id`.
    pub id: Text<'a>,
    /// `input.command`.
    pub command: Text<'a>,
    /// `input.task_id`.
    pub task_id: Text<'a>,
    /// `input.shell_id`.
    pub shell_id: Text<'a>,
}

/// A transcript line's [`ToolRow`]; `None` where it does not parse.
#[must_use]
pub fn tool_row(line: &str) -> Option<ToolRow<'_>> {
    serde_json::from_str::<ToolRow<'_>>(line).ok()
}

/// The one visitor of the tool row's levels: which level it reads.
#[derive(Clone, Copy)]
enum Level {
    Top,
    Attachment,
    Message,
}

struct ToolVisitor(Level);

impl<'de> DeserializeSeed<'de> for ToolVisitor {
    type Value = ToolRow<'de>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Deserialize<'de> for ToolRow<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(ToolVisitor(Level::Top))
    }
}

impl<'de> Visitor<'de> for ToolVisitor {
    type Value = ToolRow<'de>;
    lax_others!();
    lax_text!();
    lax_seq!();
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = ToolRow::default();
        while let Some(k) = key(&mut map)? {
            match (self.0, k.as_ref()) {
                (Level::Top, "attachment") => {
                    let a = map.next_value_seed(Self(Level::Attachment))?;
                    (out.kind, out.prompt, out.at) = (a.kind, a.prompt, a.at);
                }
                (Level::Top, "message") => {
                    out.blocks = map.next_value_seed(Self(Level::Message))?.blocks;
                }
                (Level::Attachment, "type") => out.kind = map.next_value()?,
                (Level::Attachment, "prompt") => out.prompt = map.next_value()?,
                (Level::Attachment, "timestamp") => out.at = map.next_value()?,
                (Level::Message, "content") => out.blocks = map.next_value::<Blocks<'de>>()?.0,
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(out)
    }
}

/// A content list's blocks, none where it is no list.
#[derive(Default)]
struct Blocks<'a>(Vec<Block<'a>>);

struct BlocksVisitor;

impl<'de> Visitor<'de> for BlocksVisitor {
    type Value = Blocks<'de>;
    lax_others!();
    lax_text!();
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut out = Vec::new();
        while let Some(b) = seq.next_element::<Block<'de>>()? {
            out.push(b);
        }
        Ok(Blocks(out))
    }
    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        IgnoredAny.visit_map(map).map(|_| Blocks::default())
    }
}

impl<'de> Deserialize<'de> for Blocks<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(BlocksVisitor)
    }
}

struct BlockVisitor;

impl<'de> Visitor<'de> for BlockVisitor {
    type Value = Block<'de>;
    lax_others!();
    lax_text!();
    lax_seq!();
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = Block::default();
        while let Some(k) = key(&mut map)? {
            match k.as_ref() {
                "name" => out.name = map.next_value()?,
                "id" => out.id = map.next_value()?,
                "input" => {
                    let i = map.next_value_seed(InputSeed)?;
                    (out.command, out.task_id, out.shell_id) = (i.command, i.task_id, i.shell_id);
                }
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(out)
    }
}

impl<'de> Deserialize<'de> for Block<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(BlockVisitor)
    }
}

/// A block's `input`: its three texts, in a [`Block`]'s fields.
struct InputSeed;

impl<'de> DeserializeSeed<'de> for InputSeed {
    type Value = Block<'de>;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for InputSeed {
    type Value = Block<'de>;
    lax_others!();
    lax_text!();
    lax_seq!();
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut out = Block::default();
        while let Some(k) = key(&mut map)? {
            match k.as_ref() {
                "command" => out.command = map.next_value()?,
                "task_id" => out.task_id = map.next_value()?,
                "shell_id" => out.shell_id = map.next_value()?,
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(out)
    }
}

pub mod raw;

#[cfg(test)]
mod tests;
