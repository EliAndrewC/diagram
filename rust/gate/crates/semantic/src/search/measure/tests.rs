// The measures a source shows.

use super::measure_passages;

fn terms(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn the_measures_nearest_the_terms_first_then_the_earliest() {
    let body = format!(
        "{}the field was 10 tan of rice. {}A plot of 3 ken. {}twenty yards square of paddy",
        "x ".repeat(100),
        "y ".repeat(200),
        "z ".repeat(200)
    );
    assert_eq!(
        measure_passages(&body, &terms(&["paddy"]), 2),
        [(927, 1075), (94, 334)]
    );
    assert_eq!(
        measure_passages(&body, &terms(&["rice", ""]), 1),
        [(94, 334)]
    );
    assert_eq!(
        measure_passages("一枚の田は一反、隣は二反。", &terms(&[]), 2),
        [(0, 13)]
    );
    assert!(measure_passages("no numbers here", &terms(&["x"]), 2).is_empty());
    // the dotted capital I lowercases to two characters, so the lowered text is longer than the body; the span is still the body's
    assert_eq!(measure_passages("İİİİ 5 ha", &terms(&["ha"]), 2), [(0, 9)]);
}

// A unit spelled in letters is one only where its word ends there.
#[test]
fn each_unit_in_letters_is_a_whole_word() {
    let units = "hectare,hectares,ha,acre,acres,square feet,square foot,square yard,square yards,square meter,square metres,feet,foot,ft,yard,\
                 yards,mow,mows,mu,tan,se,bu,tsubo,cho,chō,ken,qing,qiu";
    for unit in units.split(',') {
        let shown = |body: &str| measure_passages(body, &[], 1).len();
        assert_eq!(shown(&format!("5 {unit} of rice")), 1, "{unit}");
        assert_eq!(shown(&format!("5 {unit}q of rice")), 0, "{unit}");
    }
}
