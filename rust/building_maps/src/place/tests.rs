// The place card's own edges. `page/held.rs` holds the answers of `join` and `lane_default`, and runs the card and its other sentences on
// real maps, asking only that each succeeds or refuses as it should.
//
// Research: the place card's tests - NONE: fixtures and assertions, deciding nothing about a building

use serde_json::json;

use super::{dwellings_shown, format_what, grouped, population_int, size_sentence, Kind};

fn kind(excludes: bool) -> Kind {
    Kind {
        noun: "town".into(),
        what: String::new(),
        houses_noun: "dwellings".into(),
        excludes_farms: excludes,
        population_note: String::new(),
        default_population: json!(null),
    }
}

#[test]
fn a_tier_s_text_formats_as_str_format_does() {
    assert_eq!(
        format_what("{{a}} {HAMLETS_PER_DOMAIN:,} {VILLAGES_PER_DOMAIN} {HAMLET_SHARE}").unwrap(),
        "{a} 1,296 216 40%"
    );
    assert_eq!(format_what("{NOPE}").unwrap_err().kind, "KeyError");
    assert_eq!(
        format_what("{HAMLET_SHARE:,}").unwrap_err().kind,
        "ValueError"
    );
    assert_eq!(
        format_what("{VILLAGES_PER_DOMAIN:x}").unwrap_err().kind,
        "ValueError"
    );
    assert_eq!(format_what("a } b").unwrap_err().kind, "ValueError");
    assert_eq!(grouped(-1_234_567), "-1,234,567");
}

#[test]
fn a_population_is_read_as_int_reads_it() {
    assert_eq!(population_int(&json!(7)).unwrap(), 7);
    assert_eq!(population_int(&json!(7.9)).unwrap(), 7);
    assert_eq!(population_int(&json!(" 1_200 ")).unwrap(), 1200);
    assert_eq!(population_int(&json!("x")).unwrap_err().kind, "ValueError");
    assert_eq!(population_int(&json!([1])).unwrap_err().kind, "TypeError");
    let m = json!({"households": 3}).as_object().unwrap().clone();
    assert_eq!(
        size_sentence(&kind(false), &m, 0).unwrap(),
        "population ~15"
    );
}

#[test]
fn a_count_takes_the_length_python_measures() {
    assert_eq!(
        dwellings_shown(&json!({"houses": {"a": 1, "b": 2}}), &kind(false)).unwrap(),
        2
    );
    assert_eq!(
        dwellings_shown(&json!({"houses": 1.5}), &kind(false))
            .unwrap_err()
            .kind,
        "TypeError"
    );
}

// A households value given as text is read as the number it names, and refused in the words of Python's `int()` when it names none. Were
// it left as text, it could not be compared with the drawn count.
#[test]
fn a_households_text_is_read_as_its_number() {
    let meta = |v: serde_json::Value| json!({ "households": v }).as_object().unwrap().clone();
    let k = kind(false);
    assert_eq!(
        size_sentence(&k, &meta(json!("12")), 66).unwrap(),
        "66 dwellings, about 12 households, population ~60"
    );
    assert_eq!(
        size_sentence(&k, &meta(json!(" 66 ")), 66).unwrap(),
        "66 dwellings, population ~330"
    );
    assert_eq!(
        size_sentence(&k, &meta(json!(66)), 66).unwrap(),
        "66 dwellings, population ~330"
    );
    assert_eq!(
        size_sentence(&k, &meta(json!("0")), 3).unwrap(),
        "3 dwellings"
    );
    // an empty text is no households
    assert_eq!(
        size_sentence(&k, &meta(json!("")), 3).unwrap(),
        "3 dwellings"
    );
    let e = size_sentence(&k, &meta(json!("about 12")), 3).unwrap_err();
    assert_eq!(
        (e.kind, e.message.as_str()),
        (
            "ValueError",
            "invalid literal for int() with base 10: 'about 12'"
        )
    );
}

// A town counts its drawn farmhouses and its other dwellings, a city only the other dwellings. The tiers are read from the real
// `place.json`, since that file is what says which tier excludes farms.
#[test]
fn a_town_counts_its_farmhouses_and_a_city_none() {
    let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let all = super::kinds(&tree).unwrap();
    let of = |scale: &str| all.iter().find(|(k, _)| k == scale).unwrap().1.clone();
    let manifest = json!({"houses": [{}, {}], "buildings": [{"kind": "samurai"}, {"kind": "shop"}, {"kind": "laborer"}]});
    let town = dwellings_shown(&manifest, &of("town")).unwrap();
    let city = dwellings_shown(&manifest, &of("city")).unwrap();
    let hamlet = dwellings_shown(&json!({"houses": [{}, {}, {}]}), &of("hamlet")).unwrap();
    assert_eq!(town, 4);
    assert_eq!(city, 2);
    assert_eq!(hamlet, 3);
}

#[test]
fn a_regional_wind_is_the_northwest_or_one_of_its_two_sides() {
    // question 0072: every map takes the region's northwest wind unless it declares one, its belt on the north and west or on one of the
    // two. A record that pairs the regional wind with another quarter names no region's wind, so it prints no card
    let card = |q: &str, src: &str| {
        super::windbreak_default(
            json!({"windward": q, "wind_source": src})
                .as_object()
                .unwrap(),
        )
    };
    for q in ["NW", "N", "W"] {
        let regional = card(q, "regional").contains("the winter wind across this region");
        assert!(regional, "{q}");
    }
    for q in ["NE", "E", "SE", "S", "SW"] {
        assert_eq!(card(q, "regional"), "", "{q}");
        let declared = card(q, "declared").contains("departs from the region's northwesterly");
        assert!(declared, "{q}");
    }
}

// A declared wind from the region's own quarter is the regional wind, and its card says so: a card that spoke of a local wind from the
// northwest departing from the region's northwesterly one would contradict itself. A declared north or west wind does depart from it.
#[test]
fn a_declared_northwest_wind_is_the_regions_own() {
    let card = |q: &str, src: &str| {
        super::windbreak_default(
            json!({"windward": q, "wind_source": src, "name": "Kitamura"})
                .as_object()
                .unwrap(),
        )
    };
    assert_eq!(card("NW", "declared"), card("NW", "regional"));
    assert!(!card("NW", "declared").contains("departs"));
    for q in ["N", "W"] {
        let declared = card(q, "declared");
        assert!(declared.contains("departs from the region's northwesterly"));
    }
}
