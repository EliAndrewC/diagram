// The census's checks over the pool's notes, run by the pool sweep (`crate::pool_sweep`). A count of tubs, privies or wells typed in the
// current prose of a sheet's notes agrees with what the sheet draws, dated history and a count of a part exempt; and every census block
// agrees with its manifest. The sweep hands over the sheets it holds - a hand sheet as tracked, a generated one composed from its spec
// in process - so neither is read stale.
//
// Research:
//     the sheets' typed counts check - NONE: a check over the pool's sheets and their notes, deciding nothing about a building

use std::path::{Path, PathBuf};

use super::stale_sheet_counts;

// Each sheet comes as its path in the pool, where its notes stand beside it, and the text the sweep holds for it.
pub(crate) fn every_pool_sheet_s_notes_type_the_counts_it_draws(sheets: &[(&Path, &str)]) {
    for &(svg, text) in sheets {
        let notes =
            karo_gate_core::record::read_text(&svg.with_extension("notes.md")).unwrap_or_default();
        let stale = stale_sheet_counts(&notes, text).unwrap();
        // the fix rides in the compared value, so a failure prints it beside the sheet and its stale counts
        assert_eq!(
            (svg.display().to_string(), stale, FIX),
            (svg.display().to_string(), Vec::<String>::new(), FIX)
        );
    }
}

const FIX: &str = "the notes type counts the sheet does not draw - correct them, or move them under a dated entry";

// Every notes file in the pool and the frozen exhibits that carries a census block.
fn notes_with_blocks(root: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = l7r_gate_pool::walk(root)
        .maps
        .iter()
        .map(|m| m.file(".notes.md"))
        .filter(|notes| {
            karo_gate_core::record::read_text(notes).is_ok_and(|t| t.contains(super::BEGIN))
        })
        .collect();
    out.sort();
    out
}

// Every census block a notes file carries is the one `make notes-census` writes from the manifest beside it, and the five scripted
// hamlets each carry one. Without this a stale count waits for a review to catch it.
pub(crate) fn every_census_block_is_its_manifest_s(root: &Path) {
    let with = notes_with_blocks(root);
    let names: Vec<String> = with
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let missing: Vec<&str> = ["inashiro", "kashikawa", "kuwabata", "mizuguchi", "sawada"]
        .into_iter()
        .filter(|want| !names.contains(&format!("{want}.notes.md")))
        .collect();
    // the hamlets with no census block ride in the compared value
    assert_eq!(missing, Vec::<&str>::new());
    for notes in with {
        let text = karo_gate_core::record::read_text(&notes).unwrap();
        let shown = notes.display().to_string();
        let manifest = PathBuf::from(format!("{}.json", shown.trim_end_matches(".notes.md")));
        let m = karo_text::pyjson::loads(&karo_gate_core::record::read_text(&manifest).unwrap())
            .unwrap();
        let (i, j) = (
            text.find(super::BEGIN).unwrap(),
            text.find(super::END).unwrap(),
        );
        let got = &text[i..j + super::END.len()];
        // the fix rides in the compared value, so a failure prints it beside the notes file
        assert_eq!(
            (shown.as_str(), got, STALE),
            (shown.as_str(), super::block(&m).unwrap().as_str(), STALE)
        );
    }
}

const STALE: &str = "the census block is stale - run `make notes-census`";
