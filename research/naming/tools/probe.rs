//! Compare names through the published readers and the S0 editor API.
//! Fixtures live in temporary roots. No original or installed profile is edited.
use ontog::PyRandom;
use ontog_kind::{source, Args, Library};
use ontog_s0::{Profile, DEFAULT};
use ontog_wd1::{Bundle, Table};
use std::{collections::BTreeSet, env, fs, io, path::Path};

type Result<T> = io::Result<T>;
fn cp(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir(dst)?;
    for e in fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            cp(&e.path(), &to)?;
        } else {
            fs::copy(e.path(), to)?;
        }
    }
    Ok(())
}
fn replace(path: &Path, from: &str, to: &str) -> Result<()> {
    let text = fs::read_to_string(path)?;
    assert!(text.contains(from));
    fs::write(path, text.replace(from, to))
}
fn unpack(raw: &str, root: &Path) -> Result<()> {
    fs::create_dir(root)?;
    let module = source::parse(raw)?;
    assert!(module.imports.is_empty());
    for (name, body) in module.definitions {
        fs::write(root.join(name), body)?;
    }
    Ok(())
}
fn reverse(
    pkg: &Bundle,
    name: &str,
    zh: Option<&str>,
    en: Option<&str>,
    count: &str,
    mass: &str,
) -> Result<()> {
    let engine = pkg.engine()?;
    let f = engine.reverse(engine.id(name)?, zh, en)?;
    assert_eq!(f.count().to_string(), count);
    assert_eq!(f.mass().to_string(), mass);
    Ok(())
}
fn places(spec: &Path, engine: &Path, work: &Path) -> Result<()> {
    let raw = include_str!("../examples/places.ontog");
    let local = work.join("local");
    unpack(raw, &local)?;
    let b = Bundle::load(&local)?;
    let lookup = |name: &str| b.catalog.resolve("main", name);
    assert!(lookup("city")
        .unwrap_err()
        .to_string()
        .contains("ambiguous"));
    assert_eq!(lookup("hangzhou")?, "main/hangzhou.city");
    assert_eq!(lookup("city.concept")?, "main/city.concept");
    let table = |n: &str| -> Result<&Table> { Ok(&b.catalog.get(lookup(n)?)?.data) };
    let hz = table("hangzhou.city")?.one(&[], "id")?;
    assert_eq!(hz, "zhejiang-hangzhou");
    assert_eq!(table("city.concept")?.one(&[], "zh")?, "城市");
    let cities = table("cities")?.column("member")?;
    assert_eq!(cities.as_slice(), [hz, "zhejiang-ningbo"]);
    assert_eq!(
        table("province-city")?.select(&[("p", "zhejiang")], "c")?,
        cities
    );
    reverse(
        &b,
        lookup("city.vocabulary")?,
        Some("杭州"),
        Some("Hangzhou"),
        "2",
        "2/3",
    )?;
    let check_arrival = |pkg: &Bundle| {
        reverse(
            pkg,
            "main/arrival.article",
            Some("抵达杭州。"),
            Some("Arriving in Hangzhou."),
            "2",
            "2/3",
        )
    };
    check_arrival(&b)?;
    let article = local.join("arrival.article");
    replace(&article, "city.vocabulary:", "city:")?;
    let e = Bundle::load(&local).err().expect("ambiguous slot");
    // The paired engine omits ambiguous short keys from its class map.
    // Its error is less specific than the catalog error checked above.
    assert!(
        e.to_string().contains("Unknown class city") || e.to_string().contains("ambiguous"),
        "{e}"
    );
    replace(&article, "city:", "cities.vocabulary:")?;
    // Plural and singular vocabulary have the same rows and operation.
    fs::rename(
        local.join("city.vocabulary"),
        local.join("cities.vocabulary"),
    )?;
    let plural = Bundle::load(&local)?;
    assert_eq!(plural.catalog.resolve("main", "city")?, "main/city.concept");
    assert!(plural
        .catalog
        .resolve("main", "cities")
        .unwrap_err()
        .to_string()
        .contains("ambiguous"));
    reverse(
        &plural,
        "main/cities.vocabulary",
        Some("杭州"),
        Some("Hangzhou"),
        "2",
        "2/3",
    )?;
    check_arrival(&plural)?;
    println!("Slot | explicit kind in arrival.article keeps bilingual mass 2/3; ambiguous short slot rejected");
    // A plural noun does not imply uniqueness. Test the actual facts reader.
    let rows = fs::read_to_string(local.join("cities.relation"))?;
    fs::write(local.join("cities.relation"), format!("{rows}\n\n{hz}\n"))?;
    let repeated = Bundle::load(&local)?;
    let run = repeated.run(
        "main/cities.relation",
        &Default::default(),
        &mut PyRandom::new(3),
    )?;
    let members = run.output.rows()?;
    let ids = members.column("member")?;
    assert_eq!(ids.len(), 3);
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), 2);
    assert!(run.draws.is_empty());
    println!("Identity | city.concept + city.vocabulary: ambiguous city; both explicit names work");
    println!("Multiplicity | vocabulary: 2 paths, mass 2/3 before and after pluralization; facts: 3 occurrences, 2 IDs");
    fs::write(local.join("cities.set"), &rows)?;
    let no_set = Bundle::load(&local).err().expect("no implicit set reading");
    assert!(
        no_set.to_string().contains("no reading for set"),
        "{no_set}"
    );
    println!("Set | no implicit .set reading in the facts/vocabulary profile");
    let geo = fs::read_to_string(engine.join("catalog/sources/research/l1/data/geo/geo.ontog"))?;
    let g = source::parse(&geo)?;
    let geo = Table::parse("geo-cities.relation", &g.definitions["geo-cities.relation"])?;
    let distinct = |col: &str| -> Result<usize> {
        Ok(geo.column(col)?.into_iter().collect::<BTreeSet<_>>().len())
    };
    assert_eq!(
        (
            distinct("c")?,
            geo.column("cityEn")?.len(),
            distinct("cityEn")?
        ),
        (9, 9, 8)
    );
    assert_eq!(
        geo.select(&[("cityEn", "Suzhou")], "c")?,
        ["jiangsu-suzhou", "anhui-suzhou"]
    );
    println!("Projection | L1: 9 city IDs, 9 English occurrences, 8 distinct spellings, 2 IDs for Suzhou");
    let root = spec.join("conformance/corpus");
    let original = Bundle::load(&root)?;
    let new = work.join("geo");
    cp(&root, &new)?;
    let place = new.join("reports/place.article");
    replace(&place, "{province:p}", "{province:region}")?;
    replace(&place, "{{p}-city:c}", "{{region}-city:city}")?;
    replace(&place, "{{c}-district:d}", "{{city}-district:district}")?;
    let renamed = Bundle::load(&new)?;
    let id = "weather/place.article";
    let pairs = [
        ("江苏苏州姑苏区", "Gusu, Suzhou, Jiangsu", "1/4"),
        ("江苏苏州吴中区", "Wuzhong, Suzhou, Jiangsu", "1/4"),
        ("安徽宿州埇桥区", "Yongqiao, Suzhou, Anhui", "1/2"),
    ];
    for pkg in [&original, &renamed] {
        for (zh, en, mass) in pairs {
            reverse(pkg, id, Some(zh), Some(en), "1", mass)?;
        }
        reverse(pkg, id, Some(pairs[0].0), Some(pairs[2].1), "0", "0")?;
    }
    let a = original.engine()?;
    let b = renamed.engine()?;
    let mut all = BTreeSet::new();
    for seed in 0..256 {
        let mut left = PyRandom::new(seed);
        let mut right = left.clone();
        let old = a.traced(a.id(id)?, &mut left);
        let new = b.traced(b.id(id)?, &mut right);
        assert_eq!(old, new);
        assert_eq!(left.state(), right.state());
        all.insert(old.0[0].to_string());
    }
    assert_eq!(all.len(), 3);
    println!("Cascade | 256 seeds equal text, choice trees and next RNG state; paired reverse 1/4, 1/4, 1/2; inconsistent pair 0");
    // Two aliases of a single definition are one binding only with the same role.
    let double = "weather/double.article";
    reverse(&original, double, Some("江苏与安徽"), None, "0", "0")?;
    replace(
        &new.join("reports/double.article"),
        "{region:p}",
        "{region:other}",
    )?;
    let split = Bundle::load(&new)?;
    reverse(&split, double, Some("江苏与安徽"), None, "1", "1/4")?;
    println!("Sharing | two aliases, one role: mixed provinces mass 0; two roles: 1/4");
    Ok(())
}

fn weather(engine: &Path, work: &Path) -> Result<()> {
    let old = engine.join("research/ontog-kind/examples");
    let new = work.join("weather");
    cp(&old, &new)?;
    let file = new.join("weather.ontog");
    // First rename a definition and its references, not the selected value.
    replace(&file, "observations.forecast", "observation.forecast")?;
    let mut a = Library::new(&old);
    let mut b = Library::new(&new);
    let page = a.page("page.ontog", "bulletin.relation")?;
    let calls = Table::parse(
        "calls.relation",
        "{text:zh}｜{text:en}\n\n{(weather.ontog):w}\n{(weather.ontog):other}",
    )?;
    let cases = [
        Args::new(),
        Args::from([("city".into(), "hangzhou".into())]),
    ];
    // A group choice followed by an occurrence choice. Check every possible path,
    // including both indistinguishable copies of the rainy forecast.
    let expected = [
        vec![(0, 0), (0, 1), (0, 2), (1, 0)],
        vec![(0, 0), (0, 1), (0, 2)],
    ];
    for (case, args) in cases.iter().enumerate() {
        let mut paths = BTreeSet::new();
        for seed in 0..256 {
            let mut s = a.session(seed);
            let mut t = b.session(seed);
            let mut texts = vec![];
            for name in ["headline", "zh", "en"] {
                let v = s.project(&page, name, args)?;
                assert_eq!(v, t.project(&page, name, args)?);
                assert_eq!(s.trace, t.trace);
                assert_eq!(s.rng().state(), t.rng().state());
                assert_eq!(s.trace.calls, 1);
                assert_eq!(s.trace.solved.len(), usize::from(name != "headline"));
                texts.push(String::from_utf8(v.bytes.to_vec()).unwrap());
            }
            let [(city, n), (row, m)] = s.trace.draws[..] else {
                panic!("wrong draw count")
            };
            assert_eq!(n, 2 - case);
            assert_eq!(m, if city == 0 { 3 } else { 1 });
            paths.insert((city, row));
            let (zh, en, span) = match (city, row) {
                (0, 0 | 1) => ("杭州今日阵雨", "Showers in Hangzhou", 9),
                (0, 2) => ("杭州今日晴", "Clear skies in Hangzhou", 14),
                (1, 0) => ("南京今日多云", "Cloudy skies in Nanjing", 10),
                _ => panic!("unexpected branch"),
            };
            assert!(texts[0].contains(zh) && texts[1].contains(zh) && texts[2].contains(en));
            assert!(texts[1].contains(&format!("温差{span}℃")));
            assert!(texts[2].contains(&format!("by {span}°C")));
        }
        assert_eq!(paths.into_iter().collect::<Vec<_>>(), expected[case]);
    }
    println!("Weather | 512 paired runs, one shared invocation, no law for headline, one for bilingual span; identical projections, traces and RNG state");
    println!("Mass | Hangzhou showers: 2 x (1/2 x 1/3) = 1/3; conditioned on Hangzhou: 2 x (1/1 x 1/3) = 2/3");
    let mut s = a.session(42);
    for name in ["zh", "en"] {
        s.project(&calls, name, &Args::new())?;
    }
    assert_eq!(s.trace.calls, 2);
    println!("Call role | w and other: 2 separate invocations");
    // A role selected in a different file is a contract, even if it is one letter.
    replace(&file, "{city:c}", "{city:city}")?;
    let err = Library::new(&new)
        .load("weather.ontog")
        .err()
        .expect("stale choice must fail");
    assert!(err.to_string().contains("unknown role c"), "{err}");
    let choices = fs::read_to_string(engine.join("wd1/profile/choices.schemeta"))?;
    let mut weather = fs::read_to_string(&file)?;
    weather.push_str("\nchoices.schemeta {\n");
    for row in choices.replace("{city:c}", "{city:city}").lines() {
        weather.push_str(&format!("    {row}\n"));
    }
    weather.push_str("}\n");
    fs::write(&file, weather)?;
    let mut c = Library::new(&new);
    for args in &cases {
        for seed in 0..256 {
            let mut s = a.session(seed);
            let mut t = c.session(seed);
            for name in ["headline", "zh", "en"] {
                assert_eq!(s.project(&page, name, args)?, t.project(&page, name, args)?);
                assert_eq!(s.trace, t.trace);
                assert_eq!(s.rng().state(), t.rng().state());
            }
        }
    }
    println!("Key role | c to city without by-city: rejected (unknown role c); synchronized local choices: 512 paired runs identical");
    Ok(())
}

fn static_source(work: &Path) -> Result<()> {
    let seed = include_str!("../examples/registry.ontog");
    let suffix = DEFAULT.split_once("\nsource.schema {").unwrap().1;
    let candidate = format!("{seed}\nsource.schema {{{suffix}");
    let profile = Profile::builtin().unwrap();
    let new = Profile::load(&candidate).unwrap();
    let references = |p: &Profile, text: &str| {
        let doc = p.parse(text.as_bytes());
        assert!(doc.findings.is_empty());
        assert_eq!(
            p.restore(&p.export(&doc).unwrap()).unwrap(),
            text.as_bytes()
        );
        doc.references
            .iter()
            .filter(|r| r.kind == "relation")
            .map(|r| String::from_utf8(doc.slice(r.range).unwrap()).unwrap())
            .collect::<Vec<_>>()
    };
    let old = references(&profile, DEFAULT);
    let typed = DEFAULT.replace("{name:schema}", "{relation:schema}");
    let refs = references(&Profile::load(&typed).unwrap(), &typed);
    assert_eq!(&refs[..2], ["source.schema", "presentation.schema"]);
    assert_eq!(refs[2..], old);
    assert_eq!(references(&new, &candidate), refs);
    let recovered = new
        .restore(&new.export(&new.parse(candidate.as_bytes())).unwrap())
        .unwrap();
    let second = Profile::load(std::str::from_utf8(&recovered).unwrap()).unwrap();
    assert_eq!(new.parse(&recovered), second.parse(&recovered));
    assert!(Profile::load(&candidate.replace("{relation:schema}", "{relation:schemata}")).is_err());
    // Read the experimental self-row with a second implementation. Only the
    // WD1 harness tests a true change of the embedded bootstrap entry point.
    let members = source::parse(&candidate)?.definitions;
    let key = "schemata.schema";
    let raw = &members[key];
    let catalog = Table::parse(key, raw)?;
    let pattern = catalog.one(&[("source", key)], "pattern")?;
    let (head, body) = raw.trim().split_once('\n').unwrap();
    assert_eq!(pattern, head);
    assert_eq!(catalog, Table::parse(key, &format!("{pattern}\n{body}"))?);
    let root = work.join("s0");
    unpack(seed, &root)?;
    let mut parts = fs::read_to_string(work.join("local/parts.schemeta"))?;
    parts.push_str("\n\nschema\nfacts\n");
    fs::write(root.join("parts.schemeta"), parts)?;
    let b = Bundle::load(root)?;
    assert!(b
        .catalog
        .resolve("main", "schemata")
        .unwrap_err()
        .to_string()
        .contains("ambiguous"));
    for name in [key, "schemata.relation"] {
        assert_eq!(b.catalog.resolve("main", name)?, format!("main/{name}"));
    }
    println!("S0 | relation references {} -> {}; two added targets: source.schema, presentation.schema; profile reload identical; changed schema role rejected",old.len(),refs.len());
    println!("Self-description | seed reproduces header; schemata is ambiguous across kinds, both explicit names resolve");
    Ok(())
}
fn main() -> Result<()> {
    let args = env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect::<Vec<_>>();
    let [spec, engine, work] = &args[..] else {
        panic!("spec engine work")
    };
    places(spec, engine, work)?;
    weather(engine, work)?;
    static_source(work)
}
