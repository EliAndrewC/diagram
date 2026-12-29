// WHAT A TASK'S LINE WAITS ON, read across features: the forms `make prioritize` pulls ahead of a task, and the designated work
// ([`super::designated`]) brings in with one. A wait is read from:
//
// - its line's `(waits: ...)` clause, `after T<n>` and `once T<n> lands`, each naming a task of its own feature or, written `<feature>
//   T<n>` or `F<feature>.T<n>`, of another, and what its own file waits on outside its feature;
// - an open line that says it `lands before` it, in its own feature, or naming it `<feature> T<n>` in a feature in play.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::lookup::task_file;
use karo_records::features::task_view::waits_outside;
use karo_records::features::tasks::id_key;
use karo_text::names::{own, STANDALONE};
use karo_text::py_text::is_task;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A line's wait clause, right after its id's bracketed tags.
static WAITS: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\[[^\]\n]*\] +)*(\(waits: ([^)\n]+)\))"));
// A task or a range of them inside a wait clause (`T07`, `T02-T21`, `470 T59`), its feature's number or none.
static NAMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(?:F?(\d{3,4})[ .])?T(\d+)([a-z]?)(?:-T(\d+))?\b"));
// A task the line comes after, a feature's number allowed before it.
static AFTER: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bafter (?:F?(\d{3,4})[ .])?([ST]\d+[a-z]?)\b"));
// A task whose landing the line waits for (`once T05 lands`, `once 470 T59 lands`).
static ONCE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\bonce (?:F?(\d{3,4})[ .])?([ST]\d+[a-z]?) lands?\b"));
// An open line saying it lands before another.
static BEFORE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\blands before (?:F?(\d{3,4})[ .])?([ST]\d+[a-z]?)\b"));

// A feature's open boxes (id, the rest of the line).
pub type Open = Vec<(String, String)>;

// A feature's open boxes by its key; `None` where no such feature is.
pub type Load<'a> = &'a dyn Fn(&str) -> Option<Open>;

// PROCESS: `POOL_TREES_KEPT_BUSY.designated_only`
// A feature's open boxes as one load gave them, with what each asker looks for in them found once: the designated walk asks for hundreds of
// tasks, and looked through every line again for each (S2720).
struct Boxes {
    open: Open,
    // Where each id's box is, by its [`id_key`]: the first, where two write one id.
    at: BTreeMap<String, usize>,
    // The boxes whose line says it lands before another.
    before: Vec<usize>,
}

impl Boxes {
    fn of(open: Open) -> Self {
        let mut at = BTreeMap::new();
        for (n, (id, _)) in open.iter().enumerate() {
            at.entry(id_key(id)).or_insert(n);
        }
        // the plain words are looked for, for speed: a line without them cannot match [`BEFORE`]
        let says = |n: &usize| open[*n].1.contains("lands before ");
        let before = (0..open.len()).filter(says).collect();
        Self { open, at, before }
    }
}

// The features' lines, each feature read once through `load`.
pub struct Lines<'a> {
    load: Load<'a>,
    read: BTreeMap<String, Boxes>,
    // The features in play, whose lines are read for one that lands before a task.
    pub keys: BTreeSet<String>,
}

impl<'a> Lines<'a> {
    #[must_use]
    pub fn new(load: Load<'a>) -> Self {
        Lines {
            load,
            read: BTreeMap::new(),
            keys: BTreeSet::new(),
        }
    }

    // The open boxes of the feature `key`, read once.
    pub fn open(&mut self, key: &str) -> &Open {
        &self.boxes(key).open
    }

    fn boxes(&mut self, key: &str) -> &Boxes {
        let load = self.load;
        self.read
            .entry(key.to_owned())
            .or_insert_with(|| Boxes::of(load(key).unwrap_or_default()))
    }

    // The open box of `key` whose id is `id`'s, as its line writes the id, with the line's rest.
    pub fn boxed(&mut self, key: &str, id: &str) -> Option<(String, String)> {
        let boxes = self.boxes(key);
        boxes.at.get(&id_key(id)).map(|n| boxes.open[*n].clone())
    }

    // What `key`'s `id` waits on directly, in the order read, each as its feature, id and why: its line's wait clause, `after`,
    // `once ... lands` (each a task of `key` or of the feature it names), and an open line that `lands before`
    // it - of `key` naming it bare or by number, of a feature in play by number. Not itself.
    pub fn ahead(&mut self, key: &str, id: &str) -> Vec<(String, String, String)> {
        let title = self.boxed(key, id).map(|(_, t)| t).unwrap_or_default();
        let mut out = self.said(key, &title);
        self.before((key, id), &mut out);
        out.retain(|(k, w, _)| !(k == key && id_key(w) == id_key(id)));
        out
    }

    // What the line `title` of a task of `key` itself says it waits on, as [`Self::ahead`] gives it.
    pub fn said(&mut self, key: &str, title: &str) -> Vec<(String, String, String)> {
        let mut out: Vec<(String, String, String)> = Vec::new();
        let of = |f: Option<fancy_regex::Match<'_>>| {
            f.map_or_else(|| key.to_owned(), |m| m.as_str().to_owned())
        };
        if let Ok(Some(c)) = WAITS.captures(title) {
            let clause = c[1].to_owned();
            for n in NAMED.captures_iter(&c[2]).map_while(Result::ok) {
                let k = of(n.get(1));
                let num = |s: &str| s.parse::<u64>().unwrap_or_default();
                match n.get(4) {
                    None => out.push((k, format!("T{}{}", &n[2], &n[3]), clause.clone())),
                    Some(hi) => {
                        let range = num(&n[2])..=num(hi.as_str());
                        let open: Vec<String> =
                            self.open(&k).iter().map(|(o, _)| o.clone()).collect();
                        for o in open {
                            let digits: String =
                                o.chars().skip(1).take_while(char::is_ascii_digit).collect();
                            if range.contains(&num(&digits)) {
                                out.push((k.clone(), o, clause.clone()));
                            }
                        }
                    }
                }
            }
        }
        for (rx, word) in [(&*AFTER, "after "), (&*ONCE, "once ")] {
            // neither pattern spans lines, so only a line that can match is given to it
            for l in title.lines().filter(|l| names_after(l, word)) {
                for c in rx.captures_iter(l).map_while(Result::ok) {
                    let k = own(&of(c.get(1)), &c[2]).0.to_owned();
                    out.push((k, c[2].to_owned(), c[0].to_owned()));
                }
            }
        }
        // a task that is a file of its own names what it waits on outside its feature by its whole id (498 T24)
        for w in waits_outside(title) {
            let (k, t) = task_file(w).unwrap_or((STANDALONE, w));
            if is_task(t) {
                out.push((k.to_owned(), t.to_owned(), format!("its waits-on {w}")));
            }
        }
        out
    }

    // Each open line that lands before `key`'s `id` added to `out`: in its own feature naming it bare or by its number, in a feature in
    // play by its number.
    fn before(&mut self, (key, id): (&str, &str), out: &mut Vec<(String, String, String)>) {
        let mut keys = self.keys.clone();
        keys.insert(key.to_owned());
        for k in &keys {
            let boxes = self.boxes(k);
            for (o, t) in boxes.before.iter().map(|n| &boxes.open[*n]) {
                let before = BEFORE
                    .captures_iter(t)
                    .map_while(Result::ok)
                    .find(|c| names(c, (k, key, id)));
                if let Some(c) = before {
                    let whose = if k == key {
                        "its line".to_owned()
                    } else {
                        format!("{k} {o}'s line")
                    };
                    out.push((k.clone(), o.clone(), format!("{whose}: {}", &c[0])));
                }
            }
        }
    }
}

// Whether `line` holds `word` right before what may open a task's name (`T5`, `S7`, `470 T59`, `F470.T59`): a cheap look before [`AFTER`]
// and [`ONCE`], which step through a finished task's whole text (S2720).
fn names_after(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(n, _)| {
        let next = line.as_bytes().get(n + word.len());
        next.is_some_and(|b| b.is_ascii_digit() || b"FST".contains(b))
    })
}

// Whether `c`, the task a line of the feature `k` names with its feature's number or none, is `key`'s `id`: bare, it is `k`'s own, or a
// standalone one.
#[must_use]
pub fn names(c: &fancy_regex::Captures<'_>, (k, key, id): (&str, &str, &str)) -> bool {
    let whose = c.get(1).map_or(own(k, &c[2]).0, |f| f.as_str());
    whose == key && id_key(&c[2]) == id_key(id)
}
