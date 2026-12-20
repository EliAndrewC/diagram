// Another feature's request, where a block or a reviewed task's line cites it, rides in the bundle as `request-<n>.md` (477 T414,
// T418 its duplicate).
//
// WHY: a plan review reads the bundle and nothing in the repository, and the bundle's `request.md` is its own feature's alone. A task
// filed from another feature's request - 477 T407 and T408 from 483's request.md, the GM's four cuts of 2026-12-12 - was reviewed
// against its task line without the GM's words, and spec-fidelity said so on 2026-12-12 (T407's review).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::super::sections::re;

// A cited request: `483 request.md`, `483's request.md`, `483 request` or `specs/483-process-ident-format/request.md`.
static CITED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:\b(\d{3})(?:'s)? request(?:\.md)?\b|\bspecs/(?:(?:open|closed)/features/)?(\d{3})-[\w.-]*/request)",
    )
});

// Each other feature `texts` cite, in order of first citing: (its number, Some((its `request-<n>.md` file name, the file's text)),
// or None where no `specs/<n>-*` directory is beside this feature's).
pub(super) fn other_requests(
    spec_dir: &Path,
    texts: &[&str],
) -> Vec<(String, Option<(String, String)>)> {
    let ours: String = spec_dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .take(3)
        .collect();
    let mut numbers: Vec<String> = Vec::new();
    for text in texts {
        for c in CITED.captures_iter(text).map_while(Result::ok) {
            let n = c
                .get(1)
                .or_else(|| c.get(2))
                .map_or("", |m| m.as_str())
                .to_owned();
            if n != ours && !numbers.contains(&n) {
                numbers.push(n);
            }
        }
    }
    let root = l7r_records::features::lookup::place_of(spec_dir).0;
    numbers
        .into_iter()
        .map(|n| {
            let dir = dir_of(&root, &n);
            let file = dir.filter(|d| d.join("request.md").is_file()).map(|d| {
                let home = l7r_records::features::lookup::place_of(&d).1;
                let whole = l7r_records::features::archive::request::full_with(&d, super::read);
                (
                    format!("request-{n}.md"),
                    format!("# Feature {n}'s request ({home}/request.md), cited by the blocks or a reviewed task's line: the GM's words verbatim, the whole request\n\n{whole}"),
                )
            });
            (n, file)
        })
        .collect()
}

// Feature `n`'s directory in the tree at `root`, in either layout (498 T04), the first by name where two share a number.
fn dir_of(root: &Path, n: &str) -> Option<std::path::PathBuf> {
    l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .find(|d| {
            l7r_records::features::lookup::same_number(
                &d.file_name().unwrap_or_default().to_string_lossy(),
                n,
            )
        })
}

#[cfg(test)]
mod tests;
