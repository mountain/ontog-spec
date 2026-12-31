//! Differential test only. The R0 crate does not link these three runtimes.
use ontog::{PyRandom, Trace};
use ontog_kind::{source, Args, Library};
use ontog_r0::{choose::choose, Schema};
use ontog_wd1::{Bundle, Table};
use std::{collections::BTreeSet, env, io, path::Path};

const SEEDS: u64 = 1024;

fn occurrence<T: Ord>(rng: &mut PyRandom, keys: &[T]) -> usize {
    choose(keys, "occurrence", |n| rng.below(n)).unwrap()
}

fn places(corpus: &Path) -> io::Result<()> {
    let pkg = Bundle::load(corpus)?;
    let engine = pkg.engine()?;
    let weighted = engine.id("geo/cn/weighted.vocabulary")?;
    let place = engine.id("weather/place.article")?;
    let rows = |name: &str| {
        &pkg.catalog.files[&format!("geo/cn/{name}.vocabulary")]
            .data
            .rows
    };
    let mut weights = [0; 3];
    let mut places = BTreeSet::new();
    for seed in 0..SEEDS {
        let mut old = PyRandom::new(seed);
        let mut new = old.clone();
        let (pair, trace) = engine.traced(weighted, &mut old);
        let i = occurrence(&mut new, rows("weighted"));
        assert_eq!(
            trace,
            Trace {
                row: i,
                children: vec![]
            }
        );
        assert_eq!(pair.as_slice(), rows("weighted")[i]);
        assert_eq!(old.state(), new.state());
        weights[i] += 1;

        // Follow only the selected province and city, including the one-row
        // article and the one-row city vocabulary. Both consume draws.
        let mut old = PyRandom::new(seed);
        let mut new = old.clone();
        let (pair, trace) = engine.traced(place, &mut old);
        let root = occurrence(&mut new, &[()]);
        let provinces = rows("province");
        let p = occurrence(&mut new, provinces);
        let province = provinces[p][1].to_ascii_lowercase();
        let cities = rows(&format!("{province}-city"));
        let c = occurrence(&mut new, cities);
        let city = cities[c][1].to_ascii_lowercase();
        let districts = rows(&format!("{province}-{city}-district"));
        let d = occurrence(&mut new, districts);
        let mut cursor = &trace;
        for expected in [root, p, c] {
            assert_eq!(cursor.row, expected);
            assert_eq!(cursor.children.len(), 1);
            cursor = &cursor.children[0];
        }
        assert_eq!(cursor.row, d);
        assert!(cursor.children.is_empty());
        assert_eq!(old.state(), new.state());
        assert_eq!(
            pair[0],
            format!("{}{}{}", provinces[p][0], cities[c][0], districts[d][0])
        );
        assert_eq!(
            pair[1],
            format!("{}, {}, {}", districts[d][1], cities[c][1], provinces[p][1])
        );
        places.insert(pair[0].clone());
    }
    assert!(weights.iter().all(|&n| n > 0));
    assert_eq!(places.len(), 3);
    println!("WD1 weighted | {SEEDS} seeds, Hangzhou/Hangzhou/Ningbo position counts {weights:?}");
    println!(
        "WD1 cascade | {SEEDS} seeds, {} leaves under two Suzhou branches",
        places.len()
    );
    Ok(())
}

fn weather(examples: &Path) -> io::Result<()> {
    let mut lib = Library::new(examples);
    let page = lib.page("page.ontog", "bulletin.relation")?;
    let src = source::parse(&source::show(examples, "weather.ontog")?)?;
    let name = "observations.forecast";
    let observations = Table::parse(name, &src.definitions[name])?;
    assert_eq!(observations.rows[0], observations.rows[1]);
    let schema = Schema::builtin().unwrap();
    let rows = schema
        .read("weather-csv", include_bytes!("../examples/weather.csv"))
        .unwrap();
    assert_eq!(rows.len(), observations.rows.len());
    for (r, original) in rows.iter().zip(&observations.rows) {
        for (role, col) in [("place", 0), ("outlook", 3), ("low", 6), ("high", 7)] {
            assert_eq!(r.get(role).unwrap(), original[col].as_bytes());
        }
    }
    for (arg, filter, role, expected) in [
        ("", "", "place", 4),
        ("city", "hangzhou", "place", 3),
        ("outlook", "showers", "outlook", 2),
        ("city", "nanjing", "place", 1),
    ] {
        let mut args = Args::new();
        if !arg.is_empty() {
            args.insert(arg.into(), filter.into());
        }
        let eligible: Vec<_> = rows
            .iter()
            .filter(|row| filter.is_empty() || row.get(role).unwrap() == filter.as_bytes())
            .cloned()
            .collect();
        assert_eq!(eligible.len(), expected);
        let mut counts = vec![0; expected];
        for seed in 0..SEEDS {
            let mut original = lib.session(seed);
            let mut rng = PyRandom::new(seed);
            let mut draws = vec![];
            let i = schema
                .sample("weather-csv", &eligible, |n| {
                    let j = rng.below(n);
                    draws.push((j, n));
                    j
                })
                .unwrap();
            counts[i] += 1;
            let chosen = &eligible[i..=i];
            for (port, form) in [("zh", "brief-zh"), ("en", "brief-en")] {
                let out = original.project(&page, port, &args)?;
                let written = schema.write(form, chosen, false).unwrap();
                assert_eq!(written.as_slice(), &*out.bytes);
                let restored = schema.read(form, &out.bytes).unwrap();
                assert_eq!(restored, chosen);
                assert_eq!(schema.write(form, &restored, true).unwrap(), written);
                assert_eq!(original.trace.draws, draws);
                // The duplicate shower rows have identical bytes. Independently
                // verify their actual position, including the filtered cases.
                let [(group, _), (rank, _)] = original.trace.draws[..] else {
                    panic!("weather trace")
                };
                match group {
                    0 => assert_eq!(i, rank),
                    1 => assert_eq!((eligible.len(), i, rank), (4, 3, 0)),
                    _ => panic!("unexpected weather group"),
                }
                assert_eq!(original.trace.calls, 1);
                assert_eq!(original.trace.solved.len(), 1);
                assert_eq!(original.rng().state(), rng.state());
            }
        }
        assert!(counts.iter().all(|&n| n > 0));
        let label = if filter.is_empty() { "all" } else { filter };
        println!("OntoG weather {label} | {SEEDS} seeds, eligible row counts {counts:?}");
    }
    Ok(())
}

fn geography() -> io::Result<()> {
    let profile = ontog_r0::Schema::builtin().unwrap();
    let original = include_bytes!("../examples/places.csv");
    let wd = profile
        .convert("places-csv", "places-rows", original, usize::MAX, false)
        .unwrap();
    let table = Table::parse("places.relation", std::str::from_utf8(&wd).unwrap())?;
    let owned = profile.read("places-csv", original).unwrap();
    assert_eq!(table.rows.len(), owned.len());
    for (row, decoded) in table.rows.iter().zip(owned) {
        for ((_, role), value) in table.keys.iter().zip(row) {
            assert_eq!(decoded.get(role).unwrap(), value.as_bytes());
        }
    }
    println!(
        "WD1 geography | {} R0 records, all four columns matched by the independent reader",
        table.rows.len()
    );
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().collect();
    geography()?;
    places(Path::new(&args[1]))?;
    weather(Path::new(&args[2]))?;
    println!(
        "{} R0 weather read-backs of the original bilingual bytes matched the sampled objects.",
        8 * SEEDS
    );
    println!(
        "{} paired runs: bilingual bytes, selected paths and final 624 RNG words + index matched.",
        6 * SEEDS
    );
    Ok(())
}
