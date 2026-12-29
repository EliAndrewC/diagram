// The coordinator's own files a filing takes though git tracks none of them yet: a list of tracked changes never names a new file, and
// the page filed beside it links it.

use karo_gate_core::spec_dir;
use karo_paths::coordinator;

use super::archive;

// Whether `rel` is a feature's report: its `report.md` or a file under its `report/`, which `make feature-report WRITE=1` writes
// ([`archive::report`]) and report.md links - the session's own, filed with the report.
pub(super) fn report_path(rel: &str) -> bool {
    // the feature's own file, in either layout of `specs/`
    let Some((_, file)) = spec_dir::feature_of(rel) else {
        return false;
    };
    match file.split_once('/') {
        None => file == archive::report::REPORT,
        Some((dir, rest)) => dir == archive::report::DIR && rest.split('/').all(|p| !p.is_empty()),
    }
}

// Whether the untracked `rel` is a file the coordinator keeps under `docs/` or `.settings/`: a new part of the reviewer notes or a trial's paragraph,
// which a tracked page links. Left behind, it leaves that page's link dead on `staging` (r711). A new file under `specs/` is not taken:
// it may be the draft of a feature an agent is still writing.
pub(super) fn new_kept(rel: &str) -> bool {
    (rel.starts_with("docs/") || karo_text::settings_dir::holds(rel)) && coordinator::kept_path(rel)
}
