use ontog_r0::{Schema, DEFAULT};

const PLACES: &[u8] = include_bytes!("../examples/places.csv");
const WEATHER: &[u8] = include_bytes!("../examples/weather.csv");
const VARIANTS: &[u8] = include_bytes!("../examples/variants.csv");

#[test]
fn places_are_ids_not_translated_labels() {
    let s = Schema::builtin().unwrap();
    let rows = s.read("places-csv", PLACES).unwrap();
    let matches: Vec<_> = rows
        .iter()
        .filter(|r| r.get("en").unwrap() == b"Suzhou")
        .map(|r| r.get("city").unwrap())
        .collect();
    assert_eq!(matches, [b"jiangsu-suzhou".as_slice(), b"anhui-suzhou"]);
    for format in ["places-csv", "places-bin", "places-rows", "city-index"] {
        let output = s.write(format, &rows, false).unwrap();
        assert_eq!(s.read(format, &output).unwrap(), rows);
        assert_eq!(
            s.convert(format, "places-csv", &output, usize::MAX, false)
                .unwrap(),
            PLACES
        );
    }
    let duplicate = [PLACES, PLACES].concat();
    assert_eq!(s.read("places-csv", &duplicate).unwrap().len(), 18);
    assert!(s.read("city-index", &duplicate).is_err());
    assert!(s
        .convert("places-csv", "city-index", &duplicate, usize::MAX, false)
        .is_err());
    let unrelated = s.read("weather-csv", WEATHER).unwrap();
    assert!(s.write("city-index", &unrelated, false).is_err());
}

#[test]
fn weather_all_pairs_and_object_first() {
    let s = Schema::builtin().unwrap();
    let obj = s
        .record(
            "weather-csv",
            &[
                ("high", b"23"),
                ("place", b"hangzhou"),
                ("low", b"14"),
                ("outlook", b"showers"),
            ],
        )
        .unwrap();
    for form in [
        "single",
        "weather-csv",
        "zh",
        "en",
        "brief-zh",
        "brief-en",
        "weather-bin",
    ] {
        let text = s.write(form, std::slice::from_ref(&obj), false).unwrap();
        let decoded = s.read(form, &text).unwrap();
        assert_eq!(decoded, [obj.clone()]);
        assert_eq!(s.write(form, &decoded, true).unwrap(), text);
    }
    let corpus = s.read("weather-csv", WEATHER).unwrap();
    assert_eq!(corpus.len(), 4);
    assert_eq!(corpus[0], corpus[1]);
    let forms = ["weather-csv", "zh", "en", "weather-bin"];
    for from in forms {
        let bytes = s.write(from, &corpus, false).unwrap();
        for to in forms {
            let out = s.convert(from, to, &bytes, usize::MAX, false).unwrap();
            assert_eq!(s.read(to, &out).unwrap(), corpus);
            assert_eq!(s.convert(to, from, &out, usize::MAX, false).unwrap(), bytes);
        }
    }
    assert!(s.read("single", b"").is_err());
    assert!(s.read("single", WEATHER).is_err());
    assert!(s.write("brief-zh", &corpus, true).is_err());
    assert!(s.record("weather-csv", &[("place", b"p")]).is_err());
}

#[test]
fn variants_survive_but_do_not_override_an_edit() {
    let s = Schema::builtin().unwrap();
    let mut rows = s.read("weather-csv", VARIANTS).unwrap();
    assert_eq!(rows[0].get("low").unwrap(), b"14");
    assert_eq!(rows[0].variant_count(), 3);
    assert_eq!(s.write("weather-csv", &rows, true).unwrap(), VARIANTS);
    let normal = b"hangzhou,showers,14,23\nnanjing,cloudy,-3,2\n";
    assert_eq!(s.write("weather-csv", &rows, false).unwrap(), normal);
    let bin = s.write("weather-bin", &rows, false).unwrap();
    assert_eq!(s.read("weather-bin", &bin).unwrap(), rows);
    assert_eq!(
        s.convert("weather-bin", "weather-csv", &bin, usize::MAX, true)
            .unwrap(),
        normal
    );
    rows[0].set("low", b"15".to_vec()).unwrap();
    let updated = s.write("weather-csv", &rows, true).unwrap();
    assert_eq!(
        updated,
        b"\"hangzhou\",showers,15,0023\r\nnanjing,\"cloudy\",-03,+002"
    );
    assert_eq!(s.read("weather-csv", &updated).unwrap(), rows);
    let zh = s.write("zh", &rows, false).unwrap();
    assert!(std::str::from_utf8(&zh).unwrap().contains("温差8℃"));
    let alternate = std::str::from_utf8(&zh)
        .unwrap()
        .replace("温差8℃", "温差008℃");
    let mut decoded = s.read("zh", alternate.as_bytes()).unwrap();
    decoded[0].set("high", b"24".to_vec()).unwrap();
    let new = s.write("zh", &decoded, true).unwrap();
    assert!(std::str::from_utf8(&new).unwrap().contains("温差9℃"));
    assert!(s
        .read("zh", alternate.replace("008", "007").as_bytes())
        .is_err());
}

#[test]
fn inspected_prefix_is_independent_of_tail_and_unrequested_forms() {
    let s = Schema::builtin().unwrap();
    let prefix = b"hangzhou,showers,14,23\n";
    let data = [prefix.as_slice(), b"\"an incomplete field"].concat();
    let mut visits = 0;
    assert_eq!(
        s.visit("weather-csv", &data, 1, |_| {
            visits += 1;
            Ok(())
        })
        .unwrap(),
        prefix.len()
    );
    assert_eq!(visits, 1);
    assert!(s.read("weather-csv", &data).is_err());
    assert_eq!(
        s.convert("weather-csv", "weather-csv", &data, 1, true)
            .unwrap(),
        prefix
    );
    // The binary projection must not force a city lookup. The CSV projection
    // must not solve the difference or narrow an i64 into an i16.
    let unknown = b"none,foo,-20,7\n";
    assert!(s
        .convert("weather-csv", "weather-bin", unknown, 1, true)
        .is_ok());
    assert!(s.convert("weather-csv", "zh", unknown, 1, true).is_err());
    let huge = b"hangzhou,clear,-9223372036854775808,1\n";
    assert_eq!(
        s.convert("weather-csv", "weather-csv", huge, 1, false)
            .unwrap(),
        huge
    );
    for form in ["weather-bin", "zh"] {
        assert!(s.convert("weather-csv", form, huge, 1, false).is_err());
    }
    let bin = s
        .convert("weather-csv", "weather-bin", prefix, 1, false)
        .unwrap();
    for i in 1..bin.len() {
        assert!(s.read("weather-bin", &bin[..i]).is_err());
    }
    assert!(s.read("archive", &u32::MAX.to_le_bytes()).is_err());
}

#[test]
fn csv_quotes_unambiguous_text_and_partial_edits() {
    let s = Schema::builtin().unwrap();
    let input = b"p,\"x,y\",\"say \"\"hi\"\"\r\nok\",a\r\n";
    let values = s.read("places-csv", input).unwrap();
    assert_eq!(values[0].get("zh").unwrap(), b"say \"hi\"\r\nok");
    assert_eq!(s.write("places-csv", &values, true).unwrap(), input);
    assert!(s.write("places-rows", &values, false).is_err());
    let text =
        "\u{feff}# 雨\r\nstory.article {\n    {template:zh}\n\n    {{p}-city:c}{{c}-district:"
            .as_bytes();
    let p = ontog_s0::Profile::builtin().unwrap();
    for end in 0..=text.len() {
        let x = &text[..end];
        let d = p.parse(x);
        let r = s.read("source", x).unwrap();
        assert_eq!(r.len(), d.pieces().len());
        for (row, piece) in r.iter().zip(d.pieces()) {
            assert_eq!(row.get("part").unwrap(), d.kind(piece).as_bytes());
            assert_eq!(row.get("spelling").unwrap(), d.spelling(piece));
        }
        let archive = s.write("archive", &r, false).unwrap();
        assert_eq!(s.read("archive", &archive).unwrap(), r);
        assert_eq!(
            s.convert("archive", "source", &archive, usize::MAX, false)
                .unwrap(),
            x
        );
    }
}

#[test]
fn source_class_and_segmentation_are_evidence() {
    let s = Schema::builtin().unwrap();
    let comment = b"# note";
    assert_eq!(
        s.convert("source", "source", comment, usize::MAX, false)
            .unwrap(),
        comment
    );
    assert!(s.convert("source", "source", comment, 1, true).is_err());
    assert_eq!(
        s.convert("source", "source", comment, 2, true).unwrap(),
        b"# "
    );
    let mut r = s.read("source", b"abc abc").unwrap();
    r[2].set("spelling", b"xyz".to_vec()).unwrap();
    assert_eq!(s.write("source", &r, true).unwrap(), b"abc xyz");
    r[0].set("part", b"comment".to_vec()).unwrap();
    assert!(s.write("source", &r, true).is_err());
    let encoded = s.write("archive", &r, false).unwrap();
    assert!(s
        .convert("archive", "source", &encoded, usize::MAX, false)
        .is_err());
    let x = s.read("source", b"x").unwrap();
    assert!(s
        .write("source", &[x[0].clone(), x[0].clone()], true)
        .is_err());
}

#[test]
fn data_control_structure_collection_direction_and_consistency() {
    // Introduce a new layout and reorder fields in data only.
    let extra=DEFAULT.replace("    single\n", "    span-first\n    readings\n    lines\n    {decimal:span}/{decimal:high}/{decimal:low}/{text:place}/{text:outlook}/{decimal:low}\n\n    single\n");
    let s = Schema::load(&extra).unwrap();
    let surface = s
        .convert("weather-csv", "span-first", WEATHER, 1, false)
        .unwrap();
    assert_eq!(surface, b"9/23/14/hangzhou/showers/14\n");
    assert!(s
        .read("span-first", b"9/23/14/hangzhou/showers/15")
        .is_err());
    assert!(s
        .read("span-first", b"8/23/14/hangzhou/showers/14")
        .is_err());
    let custom=DEFAULT.replacen("    forms.relation\n    forms.relation", "    forms.relation\n    other.relation",1)
    +"\nother.relation {\n    {name:form}｜{name:collection}｜{reading:frame}｜{template:pattern}\n\n    export\n    readings\n    lines\n    {decimal:high}/{decimal:low}/{text:place}/{text:outlook}\n}\n";
    let s = Schema::load(&custom).unwrap();
    assert_eq!(
        s.convert("weather-csv", "export", WEATHER, 1, false)
            .unwrap(),
        b"23/14/hangzhou/showers\n"
    );
    assert!(s.read("export", b"").is_err());
    assert!(s.convert("weather-csv", "zh", WEATHER, 1, false).is_err());
    for bad in [
        DEFAULT.replace("{csv:low},{csv:high}", "{csv:low}"),
        DEFAULT.replace("{decimal:low}℃，最高气温", "{decimal:low}"),
        DEFAULT.replace("    南京\n", "    杭州\n"),
        DEFAULT.replace("{integer:high}", "{text:high}"),
        DEFAULT.replace("    list\n    group", "    unknown\n    group"),
    ] {
        assert!(Schema::load(&bad).is_err());
    }
}

#[test]
fn reading_does_not_coalesce_duplicate_positions() {
    let s = Schema::builtin().unwrap();
    let rows = s.read("weather-csv", WEATHER).unwrap();
    for (g, index, expected, n) in [(0, 0, 0, 3), (0, 1, 1, 3), (0, 2, 2, 3), (1, 0, 3, 1)] {
        let mut draws = [(2, g), (n, index)].into_iter();
        let i = s
            .sample("weather-csv", &rows, |count| {
                let (size, j) = draws.next().unwrap();
                assert_eq!(count, size);
                j
            })
            .unwrap();
        assert_eq!(i, expected);
        assert!(draws.next().is_none());
    }
    let other =
        Schema::load(&DEFAULT.replace("    group\n    place\n", "    occurrence\n    place\n"))
            .unwrap();
    let other_rows = other.read("weather-csv", WEATHER).unwrap();
    assert_eq!(
        other
            .sample("weather-csv", &other_rows, |n| {
                assert_eq!(n, 4);
                3
            })
            .unwrap(),
        3
    );
}

#[test]
fn wd1_header_and_unquoted_field_safety() {
    let s = Schema::builtin().unwrap();
    let wd1 = s
        .convert("places-csv", "places-rows", PLACES, usize::MAX, false)
        .unwrap();
    assert!(wd1.starts_with("{text:province}｜{text:city}｜{text:zh}｜{text:en}\n\n".as_bytes()));
    for unsafe_word in ["# comment", "\\# heading", "", "\t", "　"] {
        let mut rows = s.read("places-csv", PLACES).unwrap();
        rows[0]
            .set("zh", unsafe_word.as_bytes().to_owned())
            .unwrap();
        assert!(s.write("places-rows", &rows, false).is_err());
    }
    assert!(s.read("places-rows", &wd1[1..]).is_err());
}

#[test]
fn add_a_shape_and_collection_in_the_profile_alone() {
    let p = DEFAULT
        .replace("    observation\n    {text:place}", "    station\n    {integer:code}｜{text:name}\n\n    observation\n    {text:place}")
        .replace("    gazetteer\n    place", "    stations\n    station\n    unique\n    occurrence\n    code\n\n    gazetteer\n    place")
        .replace("    places-csv\n", "    station-lines\n    stations\n    lines\n    {text:name} [{decimal:code}]\n\n    station-bin\n    stations\n    packed\n    {u8:code}{utf8le:name}\n\n    places-csv\n");
    let s = Schema::load(&p).unwrap();
    let x = b"North [9]\nSouth [7]\n";
    let packed = s
        .convert("station-lines", "station-bin", x, usize::MAX, false)
        .unwrap();
    assert_eq!(&packed, b"\x09\x05\0\0\0North\x07\x05\0\0\0South");
    assert_eq!(
        s.convert("station-bin", "station-lines", &packed, usize::MAX, false)
            .unwrap(),
        x
    );
    assert!(s.read("station-lines", b"A [9]\nB [+09]\n").is_err());
    let rows = s.read("station-lines", x).unwrap();
    assert_eq!(s.sample("station-lines", &rows, |n| n - 1).unwrap(), 1);
}
