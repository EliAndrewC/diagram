// Reads the few fields a report needs from a JSON line, in one scan and without building the rest. A log or transcript line can be long,
// and `make task-time` spent most of its work reading such lines, much of it on building a whole `serde_json::Value` of each to read
// three fields from it.
//
// The rows must be the ones a `Value` would give. So [`Text`] takes a JSON text and nothing else, a value that is no object has no
// fields, the last of a repeated key is the one kept, and a line that does not parse is no row.

use std::borrow::Cow;
use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::Deserialize;
use serde_json::Value;

// The visits shared by every visitor here: a value of a kind the reader does not want gives the default.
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

// For a visitor that wants no text either.
macro_rules! lax_text {
    () => {
        fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
            Ok(Self::Value::default())
        }
    };
}

// For a visitor that wants no list either; the list is scanned and not built.
macro_rules! lax_seq {
    () => {
        fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
            IgnoredAny.visit_seq(seq).map(|_| Self::Value::default())
        }
    };
}

// A field read as text: `None` for a value of any other kind.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Text<'a>(pub Option<Cow<'a, str>>);

impl Text<'_> {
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

// The next key of an object, borrowed from the line unless it holds an escape.
fn key<'de, A: MapAccess<'de>>(map: &mut A) -> Result<Option<Cow<'de, str>>, A::Error> {
    Ok(map.next_key::<Text<'de>>()?.and_then(|k| k.0))
}

// The text a JSON line has at its top level under `key`. `None` where the line does not parse, is no object, or has no text there; the
// reader then parses the line whole and decides on it.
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

// What a usage reader takes of a transcript row. The texts are the row's own `timestamp` and the `id` and `model` of its `message`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct UsageRow<'a> {
    pub timestamp: Text<'a>,
    pub id: Text<'a>,
    pub model: Text<'a>,
    // `message.usage`: `Some(Null)` where it is null, and `None` only where it is missing.
    pub usage: Option<Value>,
    // `message.content`, read only where the caller asked for it.
    pub content: Option<Value>,
}

// Reads a transcript line, its content too where `content` asks for it; `None` where the line does not parse.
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

// What the tool-row reader takes of a transcript row.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ToolRow<'a> {
    // `attachment.type`.
    pub kind: Text<'a>,
    // `attachment.prompt`.
    pub prompt: Text<'a>,
    // `attachment.timestamp`.
    pub at: Text<'a>,
    // The blocks of `message.content`, none where that is no list.
    pub blocks: Vec<Block<'a>>,
}

// One block of a message's content. The last three fields are those of its `input`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Block<'a> {
    pub name: Text<'a>,
    pub id: Text<'a>,
    pub command: Text<'a>,
    pub task_id: Text<'a>,
    pub shell_id: Text<'a>,
}

// Reads a transcript line; `None` where it does not parse.
#[must_use]
pub fn tool_row(line: &str) -> Option<ToolRow<'_>> {
    serde_json::from_str::<ToolRow<'_>>(line).ok()
}

// Which object of the row a [`ToolVisitor`] is in: one visitor reads all three.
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

// Reads a block's `input` into the last three fields of a [`Block`].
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
