// WHAT HAD BEEN COMPILED BEFORE: each crate that a build compiled, with its own text and those of the crates it stands on, at any depth. A
// library is compiled again when one below it has a new text, though its own is the old one, and no kept result could have served it: held by
// its own text alone, a task was charged for compiling that was due (S2120).
//
// The text of a crate below is the one its tree last made, by the lines of every task that worked there. Which crates stand below is told by the
// manifests as each task's tree had them ([`Crates::as_built`]).
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use super::crates::Crates;
use super::lines::{Line, Text, Unit};

// The crates below one, each with its text's hash.
type Below<'a> = Rc<BTreeMap<&'a str, &'a str>>;

// One compile of a crate: when it was done, how, and what stood below it.
type Compile<'a> = (f64, &'a Unit, Below<'a>);

// Each crate as it was compiled, in any tree and by anyone.
pub struct Before<'a> {
    done: HashMap<Text<'a>, Vec<Compile<'a>>>,
    // what stood below each compiled crate, by its own place in the lines read
    below: HashMap<*const Unit, Below<'a>>,
}

// Whether nothing below is known to differ. A crate that one of the two trees made none of in the day read has no text here, and is taken as
// the same: it had stood there unchanged.
fn same(a: &Below<'_>, b: &Below<'_>) -> bool {
    a.iter().all(|(c, text)| b.get(c).is_none_or(|t| t == text))
}

impl<'a> Before<'a> {
    // Of all that `lines`, the oldest first, compiled.
    #[must_use]
    pub fn of(lines: &'a [Line], tree: &Crates) -> Self {
        let mut done: HashMap<_, Vec<_>> = HashMap::new();
        let mut below = HashMap::new();
        let mut trees: HashMap<&str, BTreeMap<&str, &str>> = HashMap::new();
        let mut works: HashMap<_, Vec<&Line>> = HashMap::new();
        for l in lines {
            works.entry((l.tree(), &l.task)).or_default().push(l);
        }
        let built = works
            .into_iter()
            .filter_map(|(work, of)| Some((work, tree.as_built(of.into_iter())?)));
        let built: HashMap<_, Crates> = built.collect();
        let mut under = HashMap::new();
        for l in lines.iter().filter(|l| l.is("build")) {
            let its = built.get(&(l.tree(), &l.task));
            // those with nothing of their own share one reading of the manifests
            let work = its.map(|_| (l.tree(), &l.task));
            let tree = its.unwrap_or(tree);
            let stood = trees.entry(l.tree()).or_default();
            // a line's crates stand in the order they were done, which need not be that of who stands on whom
            stood.extend(l.texts());
            for (u, _) in l.compiled() {
                let (name, tests) = (u.name.as_str(), u.tests());
                let on = under.entry((work, name, tests));
                let on = on.or_insert_with(|| tree.below(name, tests));
                let has = on.iter().filter_map(|c| stood.get_key_value(*c));
                let has = has.map(|(c, text)| (*c, *text));
                let has: Below<'a> = Rc::new(has.collect());
                below.insert(std::ptr::from_ref(u), Rc::clone(&has));
                done.entry(u.text()).or_default().push((l.to, u, has));
            }
        }
        Self { done, below }
    }

    // The compiles done before the line `l` began that made what its crate `u` is, from the same text over the same texts, whatever their
    // profile and features.
    pub fn earlier<'s>(&'s self, l: &'s Line, u: &'s Unit) -> impl Iterator<Item = &'a Unit> + 's {
        let now = &self.below[&std::ptr::from_ref(u)];
        let done = self.done[&u.text()].iter();
        let had = done.filter(move |(to, _, had)| *to < l.from && same(had, now));
        had.map(|(_, u, _)| *u)
    }
}
