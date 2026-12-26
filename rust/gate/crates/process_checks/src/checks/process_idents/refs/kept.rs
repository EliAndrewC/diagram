// A tree's references told from the lists its base holds, for a hand-in or a filing. Reading the whole tree for them takes 290 MB off the
// disk where its files are not in memory, whatever the change, and a builder waited tens of seconds on it (S166), a filing 4 to 16 (S1582).
//
// What `citations`, `named_by` and `rules` hold of a file is read from that file's text alone, so a file the work leaves as the base has it
// is listed at the base as it would be now. So each list is the base's, less every entry of a changed file, with what the changed files
// say now. `names` is read from the ident's own files, as ever.
//
// It stands on the base's lists being in step with its files, which every hand-in and filing keeps ([`super::refresh`]). An entry a base
// lacks stays out until a whole reading of the tree writes that list: `make process-refs`, or a hand-in that changes the lists' writer.
// The check over the whole tree names each list that is not as it would write it (`process_idents.rs`'s `out_of_step`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use l7r_gate_core::record::repo::cat_blobs;
use serde_json::Value;

use super::super::cite;
use super::{naming, paths_of, place, Reference, Scan, FILE, SPECS};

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

// Each of `names`' stored lists as `base` holds them: read from the tree where the work left the file alone, else from the commit. None
// where one is missing or does not parse, as for an ident the work adds: a file the work leaves alone may name it, and no list says so.
fn stored(root: &Path, base: &str, names: &[&str], changed: &BTreeSet<&str>) -> Option<Vec<Value>> {
    let path = |n: &str| format!("{}{FILE}", place(n));
    let (moved, stand): (Vec<&str>, Vec<&str>) = names
        .iter()
        .copied()
        .partition(|n| changed.contains(path(n).as_str()));
    let objects: Vec<String> = moved
        .iter()
        .map(|n| format!("{base}:{}", path(n)))
        .collect();
    let mut texts: BTreeMap<&str, String> =
        moved.into_iter().zip(cat_blobs(root, &objects)).collect();
    for name in stand {
        texts.insert(name, std::fs::read_to_string(root.join(path(name))).ok()?);
    }
    names
        .iter()
        .map(|n| serde_json::from_str(&texts[n]).ok())
        .collect()
}

// The scan of `root` for `names`, all its new-layout idents, `changed` every path it holds otherwise than `base`; none where the base's
// lists cannot say it, and the tree is then to be read whole.
pub(super) fn scan(
    root: &Path,
    base: &str,
    names: &[&str],
    changed: &[String],
) -> Option<Scan<'static>> {
    let moved: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let mut kept: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut named_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut rules: BTreeMap<String, Vec<Reference>> = BTreeMap::new();
    for (name, stored) in names.iter().zip(stored(root, base, names, &moved)?) {
        let stands = |file: &str| !moved.contains(file);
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
    }
    let files = l7r_base::untracked::with_tracked(root, &[]).unwrap_or_default();
    let mut scan = Scan {
        cited: &[],
        kept: Some(kept),
        paths: paths_of(&files),
        files,
        named_by,
        rules,
    };
    let known: BTreeSet<&str> = names.iter().copied().collect();
    for file in moved.iter().filter(|f| !f.starts_with(SPECS)) {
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
        let under = |dir: &&str| {
            file.strip_prefix(*dir)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        let cites = cite::CITED.iter().any(|dir| under(dir));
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
