// Figure (1) of `measure pre-review` by the kind of change, since a change to a rule that many parts rely on is expected to leave more
// work behind than a local fix. A landed change's kind is the tag (`l7r_gate_core::change_kind`, `[kind: <kind>/<domain>]`) on the
// first of its tasks' lines that carries one, read from the tree: `specs/open/features/<feature>-*/tasks.md`, its rolled-over `tasks/` parts,
// `tasks-done.md` and the archive's `tasks-done/` parts. A change that names no task, or none with a well-formed tag, is `untagged`.
//
// Its follow-ups (the boxes its own diff adds, and the findings on it that were carried as tasks) are counted under the kind of the
// change that shook them out, not under their own. Each kind's mean is printed beside its expected rate (`change_kind::KINDS`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::change_kind::{lines, of, Tag, DOMAINS, KINDS};
use l7r_records::features::tasks::id_key;

use super::{task_keys, Change};

// The label of a change whose tasks carry no tag.
pub(super) const UNTAGGED: &str = "untagged";

// The tasks' lines of each feature read, by `<feature> T<n>` (the id's key), each feature's files read once.
#[derive(Default)]
pub(super) struct Lines {
    read: BTreeMap<String, BTreeMap<String, String>>,
}

impl Lines {
    // The tag of the first of `named`'s tasks whose line carries a well-formed one.
    pub(super) fn kind(&mut self, root: &Path, named: Option<&str>) -> Option<Tag> {
        task_keys(named?).iter().find_map(|k| {
            let (feature, id) = k.split_once(' ')?;
            let read = self
                .read
                .entry(feature.to_owned())
                .or_insert_with(|| lines(root, feature));
            of(read.get(&id_key(id))?)?.ok()
        })
    }
}

// The rows of `rows`' follow-ups by kind, in the kinds' order, the untagged last.
// PROCESS: BUILDER_PRE_REVIEW.follow_ups_by_kind
pub(super) fn by_kind(out: &mut String, rows: &[Change]) {
    let _ = writeln!(
        out,
        "(1) by the kind of change (477 T343; a follow-up counted under the change that shook it out): filed and carried a landed change, against the kind's expected rate"
    );
    let mut labels: Vec<(String, Option<(f64, &str)>)> = KINDS
        .iter()
        .flat_map(|k| {
            DOMAINS
                .iter()
                .map(move |(d, _)| (format!("{}/{d}", k.word), Some((k.expected, k.trend))))
        })
        .collect();
    labels.push((UNTAGGED.to_owned(), None));
    for (label, expected) in labels {
        let of: Vec<&Change> = rows.iter().filter(|c| c.kind == label).collect();
        if of.is_empty() {
            continue;
        }
        #[expect(clippy::cast_precision_loss, reason = "counts far below 2^52")]
        let mean = of.iter().map(|c| c.filed + c.carried).sum::<usize>() as f64 / of.len() as f64;
        let _ = write!(out, "    {label:<19} n={} mean={mean:.2}", of.len());
        if let Some((e, trend)) = expected {
            let _ = write!(out, "  expected {e:.2} ({trend})");
        }
        out.push('\n');
    }
}
