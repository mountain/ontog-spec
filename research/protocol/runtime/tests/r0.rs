//! Compare deferred pipelines to materialized annotated and plain rows.
use ontog_r0::Schema;
use ontog_runtime::execute;

const RAW: &[u8] = include_bytes!("../../../r0/examples/variants.csv");
const WEATHER: &[u8] = include_bytes!("../../../r0/examples/weather.csv");
const PLACES: &[u8] = include_bytes!("../../../r0/examples/places.csv");

fn check(s: &Schema, form: &str, input: &[u8]) {
    let rows = s.read(form, input).unwrap();
    let exact = s.write(form, &rows, true).unwrap();
    let canonical = s.write(form, &rows, false).unwrap();
    assert_eq!(exact, input);
    for ops in [
        &["read"][..],
        &["read", "restore"],
        &["read", "restore", "read", "restore"],
    ] {
        assert_eq!(execute(s, form, ops, input).unwrap(), exact);
    }
    for ops in [
        &["read", "forget"][..],
        &["read", "forget", "write"],
        &["write"],
        &["write", "read", "forget"],
        &["read", "restore", "read", "forget", "write"],
        &["read", "forget", "write", "read", "restore"],
        &["read", "forget", "write", "read", "forget", "write"],
    ] {
        let out = execute(s, form, ops, input).unwrap();
        assert_eq!(out, canonical);
        assert_eq!(s.read(form, &out).unwrap(), rows);
    }
}

#[test]
fn canonicalization_and_restore_differ() {
    let s = Schema::builtin().unwrap();
    check(&s, "weather-csv", RAW);
    assert_eq!(
        execute(&s, "weather-csv", &["read", "forget", "write"], RAW).unwrap(),
        b"hangzhou,showers,14,23\nnanjing,cloudy,-3,2\n"
    );
    let source = b"\xef\xbb\xbf# note\r\n\xff{place:";
    check(&s, "source", source);
    check(
        &s,
        "archive",
        &s.convert("source", "archive", source, usize::MAX, false)
            .unwrap(),
    );
}

#[test]
fn forms_keep_occurrences_and_binary_payloads() {
    let s = Schema::builtin().unwrap();
    for (from, raw, forms) in [
        (
            "places-csv",
            PLACES,
            &["places-csv", "places-bin", "places-rows", "city-index"][..],
        ),
        (
            "weather-csv",
            WEATHER,
            &["weather-csv", "weather-bin", "zh", "en"],
        ),
        (
            "weather-csv",
            WEATHER.split_inclusive(|c| *c == b'\n').next().unwrap(),
            &["single", "brief-zh", "brief-en"],
        ),
    ] {
        for form in forms {
            let bytes = s.convert(from, form, raw, usize::MAX, false).unwrap();
            check(&s, form, &bytes);
        }
    }
}

#[test]
fn malformed_fields_and_duplicate_keys_are_still_rejected() {
    let s = Schema::builtin().unwrap();
    let duplicate = [PLACES, PLACES].concat();
    for ops in [
        &["read", "forget", "write"][..],
        &["read", "restore"],
        &["write"],
    ] {
        assert!(execute(&s, "city-index", ops, &duplicate).is_err());
        assert!(execute(&s, "weather-bin", ops, b"\xff\xff\xff\xff").is_err());
        assert!(execute(&s, "weather-csv", ops, b"bad").is_err());
    }
}
