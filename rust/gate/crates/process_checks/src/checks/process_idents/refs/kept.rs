// A tree's references told from the lists its base holds, for a hand-in or a filing. Reading the whole tree for them takes 290 MB off the
// disk where its files are not in memory, whatever the change, and a builder waited tens of seconds on it (S166), a filing 4 to 16 (S1582).
//
// What `citations`, `named_by` and `rules` hold of a file is read from that file's text alone, so a file the work leaves as the base has it
// is listed at the base as it would be now. So each list is the base's, less every entry of a changed file, with what the changed files
// say now. `names` is read from the ident's own files, as ever.
//
// A base may hold a list gone stale, and a work that mends it changes that `refs.json` alone, none of the files its entries name. So an
// entry whose file git no longer lists is dropped, and a file that the work's copy of a list and the base's tell differently is read as a
// changed one is: neither copy is trusted, since the work's may itself be older than the base's (S1915).
//
// It stands on the base's lists being in step with its files, which every hand-in and filing keeps ([`super::refresh`]). An entry a base
// lacks stays out until a whole reading of the tree writes that list: `make process-refs`, whose list the work then holds, or a hand-in
// that changes the lists' writer.
// The check over the whole tree names each list that is not as it would write it (`process_idents.rs`'s `out_of_step`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_gate_core::record::repo::cat_blobs;
use serde_json::Value;

use super::super::cite;
use super::{naming, place, Paths, Reference, Scan, FILE, SPECS};

// The `key` list of a stored `refs.json`, each entry its file and its `of`; none where the list is missing or an entry is malformed.
fn entries(stored: &Value, key: &str, of: &str) -> Option<Vec<(String, String)>> {
    let list = stored.get(key)?.as_array()?;
    list.iter()
        .map(|e| {
            Some((
                e.get("file")?.as_str()?.to_owned(),
                e.get(of)?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

// Each file a stored `refs.json` lists outside its ident's directory, with every entry of it.
fn told(stored: &Value) -> BTreeMap<&str, Vec<&Value>> {
    let mut by: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    let lists = ["citations", "named_by", "rules"];
    let lists = lists.iter().filter_map(|key| stored.get(key)?.as_array());
    for e in lists.flatten() {
        let file = e.as_str().or_else(|| e.get("file")?.as_str());
        by.entry(file.unwrap_or_default()).or_default().push(e);
    }
    by
}

// The files that two copies of one list tell differently.
fn disputed(ours: &Value, base: &Value) -> Vec<String> {
    let (ours, base) = (told(ours), told(base));
    let files = ours.keys().chain(base.keys());
    let differ = files.filter(|f| ours.get(**f) != base.get(**f));
    differ.map(|f| (*f).to_owned()).collect()
}

// Each of `names`' stored lists as `base` holds them - read from the tree where the work left the file alone, else from the commit - and
// the files that the work's copy of one tells otherwise, every file of a copy that does not parse. None where a base's list is missing or
// does not parse, as for an ident the work adds: a file the work leaves alone may name it, and no list says so.
fn stored(
    root: &Path,
    base: &str,
    names: &[&str],
    changed: &BTreeSet<&str>,
) -> Option<(Vec<Value>, Vec<String>)> {
    let path = |n: &&str| format!("{}{FILE}", place(n));
    let paths: Vec<String> = names.iter().map(path).collect();
    let moved = paths.iter().filter(|p| changed.contains(p.as_str()));
    let objects: Vec<String> = moved.map(|p| format!("{base}:{p}")).collect();
    let mut committed = cat_blobs(root, &objects).into_iter();
    let (mut lists, mut doubted) = (Vec::new(), Vec::new());
    for path in &paths {
        let ours = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        if changed.contains(path.as_str()) {
            let list: Value = serde_json::from_str(&committed.next()?).ok()?;
            let ours = serde_json::from_str(&ours).unwrap_or(Value::Null);
            doubted.extend(disputed(&ours, &list));
            lists.push(list);
        } else {
            lists.push(serde_json::from_str(&ours).ok()?);
        }
    }
    Some((lists, doubted))
}

// The scan of `root` for `names`, all its new-layout idents, `changed` every path it holds otherwise than `base`; none where the base's
// lists cannot say it, and the tree is then to be read whole. With `still`, no change moves what an ident's own files name, and `names`
// is the base's too.
pub(super) fn scan(
    root: &Path,
    base: &str,
    names: &[&str],
    changed: &[String],
    still: bool,
) -> Option<Scan<'static>> {
    let mut moved: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let (lists, doubted) = stored(root, base, names, &moved)?;
    moved.extend(doubted.iter().map(String::as_str));
    let files = karo_base::untracked::with_tracked(root, &[])?;
    let listed: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let stands = |file: &str| listed.contains(file) && !moved.contains(file);
    let mut kept: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut named_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut rules: BTreeMap<String, Vec<Reference>> = BTreeMap::new();
    let mut still_named = BTreeMap::new();
    for (name, stored) in names.iter().zip(lists) {
        let mut cited = entries(&stored, "citations", "citation")?;
        cited.retain(|(f, _)| stands(f));
        let mut ruled = entries(&stored, "rules", "rule")?;
        ruled.retain(|(f, _)| stands(f));
        let files = stored.get("named_by")?.as_array()?;
        let files = files.iter().filter_map(Value::as_str).filter(|f| stands(f));
        named_by.insert((*name).to_owned(), files.map(str::to_owned).collect());
        kept.insert((*name).to_owned(), cited);
        let ruled = ruled.into_iter().map(|(file, rule)| Reference {
            file,
            line: String::new(),
            rule,
        });
        rules.insert((*name).to_owned(), ruled.collect());
        if still {
            still_named.insert((*name).to_owned(), stored.get("names")?.clone());
        }
    }
    // a path git does not list, one behind a link, is no file of the tree, though it opens one
    let read = moved
        .intersection(&listed)
        .filter(|f| !f.starts_with(SPECS));
    let read: Vec<String> = read.map(|f| (*f).to_owned()).collect();
    let mut scan = Scan {
        cited: &[],
        kept: Some(kept),
        still: still_named,
        // asked only of the words of an ident's own files
        paths: if still {
            Paths::default()
        } else {
            Paths::of(&files)
        },
        files,
        named_by,
        rules,
    };
    let known: BTreeSet<&str> = names.iter().copied().collect();
    for file in &read {
        scan.take(file, naming(&root.join(file), &known));
        scan.cite(root, file);
    }
    for refs in scan.rules.values_mut() {
        refs.sort_by(|a, b| (&a.file, &a.rule).cmp(&(&b.file, &b.rule)));
    }
    Some(scan)
}

impl Scan<'_> {
    // The citations `file` holds now, where it stands under a cited directory, each added to its idents' kept ones.
    fn cite(&mut self, root: &Path, file: &str) {
        let cites = cite::under(file);
        let Some(kept) = self.kept.as_mut().filter(|_| cites) else {
            return;
        };
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        for c in cite::of(file, &text) {
            // a citation naming two rules of an ident is one of its citations
            for name in c.names.iter().collect::<BTreeSet<_>>() {
                if let Some(cited) = kept.get_mut(name) {
                    cited.push((file.to_owned(), super::cited_line(&text, c.line)));
                }
            }
        }
    }
}
