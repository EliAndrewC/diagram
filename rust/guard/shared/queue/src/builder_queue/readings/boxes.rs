// A feature's open boxes, indexed once for the waits of all its tasks ([`super::waits`]). WHY: the standalone tasks are one feature of
// over 700 open boxes, and each task's waits copied every box's line and searched it again: 1.9 s of a ranking (2026-12-25).

use std::collections::{BTreeSet, HashMap, HashSet};

use super::BEFORE;

#[cfg(test)]
thread_local! {
    // How many box lines the indexes made on this thread read.
    // PROCESS: NONE (a test's count)
    pub static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The open boxes of one feature, in their order, and what other tasks' waits ask of them.
pub struct Boxes<'a> {
    ids: Vec<&'a str>,
    open: HashSet<&'a str>,
    // A task, to each box whose line says it `lands before` it, in order.
    before: HashMap<&'a str, Vec<&'a str>>,
    // A task, to each box it does not wait on though it is open ([`Boxes::less`]).
    less: HashMap<String, HashSet<&'a str>>,
}

impl<'a> Boxes<'a> {
    // The index of `boxes`, each box's id and the rest of its line, every line read once.
    pub fn of(boxes: &'a [(String, String)]) -> Self {
        let mut before: HashMap<&str, Vec<&str>> = HashMap::new();
        for (id, line) in boxes {
            #[cfg(test)]
            READ.set(READ.get() + 1);
            // the plain words are looked for first, for speed: a line without them cannot match the regex
            if !line.contains("lands before ") {
                continue;
            }
            for c in BEFORE.captures_iter(line).map_while(Result::ok) {
                let named = c.get(1).map_or("", |m| m.as_str());
                before.entry(named).or_default().push(id);
            }
        }
        Self {
            ids: boxes.iter().map(|(id, _)| id.as_str()).collect(),
            open: boxes.iter().map(|(id, _)| id.as_str()).collect(),
            before,
            less: HashMap::new(),
        }
    }

    // The same boxes, where each task `rests` gives for a box, as `<key> <task>`, does not wait on that box; `key` the feature's own.
    pub fn less(mut self, rests: impl Fn(&str) -> BTreeSet<String>, key: &str) -> Self {
        for id in &self.ids {
            for rest in rests(id) {
                if let Some(task) = rest.strip_prefix(key).and_then(|r| r.strip_prefix(' ')) {
                    self.less.entry(task.to_owned()).or_default().insert(id);
                }
            }
        }
        self
    }

    // Whether the wait of task `me` counts box `id`.
    fn counts(&self, id: &str, me: &str) -> bool {
        self.less.get(me).is_none_or(|l| !l.contains(id))
    }

    // Whether `id` is an open box that task `me` may wait on.
    pub fn open(&self, id: &str, me: &str) -> bool {
        self.open.contains(id) && self.counts(id, me)
    }

    // Every box that task `me` may wait on, in order.
    pub fn others<'s>(&'s self, me: &'s str) -> impl Iterator<Item = &'a str> + 's {
        let ids = self.ids.iter().copied();
        ids.filter(move |o| self.counts(o, me))
    }

    // Each other box whose line says it lands before task `me`, in order.
    pub fn before<'s>(&'s self, me: &'s str) -> impl Iterator<Item = &'a str> + 's {
        let named = self.before.get(me).into_iter().flatten().copied();
        named.filter(move |o| *o != me && self.counts(o, me))
    }
}

#[cfg(test)]
mod tests;
