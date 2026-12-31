//! O0 finite semantics. The example adapters supply points and primitive
//! readings. OntoG relations determine observation families and questions.
use ontog_form::{
    schema::Schema,
    tables,
    term::{parse, variables},
};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
use std::fmt::Write;

const PROFILE: &str = include_str!("../profile/observations.ontog");
const LIST: &str = include_str!("../profile/divisors.ontog");
type Result<T> = std::result::Result<T, String>;
type Row = Map<String, String>;

fn read<'a>(row: &'a Row, key: &str) -> Result<&'a str> {
    row.get(key)
        .map(String::as_str)
        .ok_or_else(|| format!("missing feature {key}"))
}

fn put(row: &mut Row, key: &str, value: impl ToString) -> Result<()> {
    if row.insert(key.into(), value.to_string()).is_some() {
        return Err(format!("duplicate feature {key}"));
    }
    Ok(())
}

#[derive(Debug)]
struct Partition<'a> {
    classes: usize,
    conflict: Option<(&'a str, &'a str, &'a str, &'a str)>,
}

// Grouping does not replace records. The first conflict is a pair with
// identical readings and different answers. Otherwise the map defines the
// answer on the image of the observation, with no extrapolation.
fn partition<'a>(rows: &'a [Row], obs: &[&str], question: &str) -> Result<Partition<'a>> {
    let mut groups = Map::new();
    let mut conflict = None;
    let mut ids = Set::new();
    for r in rows {
        let id = read(r, "id")?;
        if !ids.insert(id) {
            return Err(format!("duplicate point {id}"));
        }
        let sig = obs.iter().map(|f| read(r, f)).collect::<Result<Vec<_>>>()?;
        let value = read(r, question)?;
        let (first, ans) = *groups.entry(sig).or_insert((id, value));
        if conflict.is_none() && ans != value {
            conflict = Some((first, id, ans, value))
        }
    }
    Ok(Partition {
        classes: groups.len(),
        conflict,
    })
}

fn cities() -> Result<Vec<Row>> {
    let s = ontog_r0::Schema::builtin()?;
    let records = s.read("places-csv", include_bytes!("../../r0/examples/places.csv"))?;
    records
        .iter()
        .map(|place| {
            let mut row = Row::new();
            for key in ["city", "province", "zh", "en"] {
                let raw = std::str::from_utf8(place.get(key)?).map_err(|e| e.to_string())?;
                put(&mut row, if key == "city" { "id" } else { key }, raw)?;
            }
            let predicate = read(&row, "province")? == "zhejiang";
            put(&mut row, "in-zhejiang", predicate)?;
            Ok(row)
        })
        .collect()
}

fn extension(s: &Schema, form: &str) -> Result<Vec<String>> {
    let term = parse(form)?;
    s.select(&term).map(|v| v.map(String::from)).collect()
}

fn points(s: &Schema) -> Result<Vec<Row>> {
    let mut out = Vec::new();
    let mut indicator = Map::new();
    for key in ["a", "b", "c"] {
        indicator.insert(key, extension(s, key)?.into_iter().collect::<Set<_>>());
    }
    for id in extension(s, "()")? {
        let mut row = Row::new();
        put(&mut row, "id", &id)?;
        for (key, selected) in &indicator {
            put(&mut row, key, selected.contains(&id))?;
        }
        put(&mut row, "just-ningbo", id == "ningbo")?;
        out.push(row);
    }
    Ok(out)
}

fn divisors() -> Result<Vec<i32>> {
    let listed = tables::load(LIST)?;
    let values = listed
        .rows("divisors.relation", ["d"])?
        .iter()
        .map(|[x]| x.parse::<i32>().map_err(|_| format!("invalid divisor {x}")))
        .collect::<Result<Vec<_>>>()?;
    if values != (1..=360).filter(|d| 360 % d == 0).collect::<Vec<_>>() {
        return Err("L1 extension and positive divisor test disagree".into());
    }
    Ok(values)
}

fn numbers(
    s: &Schema,
    t: &tables::Tables,
    tests: &str,
    forms: &str,
    values: &[i32],
) -> Result<Vec<Row>> {
    let inputs = t.rows(tests, ["test", "factor", "as"])?;
    let mut expressions = vec![];
    for [name, form] in t.rows(forms, ["feature", "expression"])? {
        expressions.push((name, parse(form)?));
    }
    values
        .iter()
        .map(|&n| {
            let mut row = Row::new();
            put(&mut row, "id", n)?;
            put(&mut row, "magnitude", n.abs())?;
            put(&mut row, "positive", n > 0)?;
            let mut bindings = Map::new();
            for &[key, raw, role] in &inputs {
                let k = raw
                    .parse::<i32>()
                    .ok()
                    .filter(|k| *k > 0)
                    .ok_or("expected positive threshold")?;
                let [r @ b'a'..=b'z'] = *role.as_bytes() else {
                    return Err("invalid role".into());
                };
                let state = n % k == 0;
                if bindings.insert(r, state).is_some() {
                    return Err("duplicate role".into());
                }
                put(&mut row, key, state)?;
            }
            for (key, term) in &expressions {
                if variables(term.vars()).any(|r| !bindings.contains_key(&r)) {
                    return Err(format!("unknown local role in {key}"));
                }
                put(
                    &mut row,
                    key,
                    s.evaluate(term, &mut |r| bindings.get(&r).copied())?,
                )?;
            }
            Ok(row)
        })
        .collect()
}

fn report(profile: &str) -> Result<String> {
    let t = tables::load(profile)?;
    let root = t.rows(
        "comparison.schema",
        ["observations", "questions", "tests", "forms", "admissions"],
    )?;
    let &[[observations, questions, tests, forms, admissions]] = root.as_slice() else {
        return Err("expected one schema".into());
    };
    let s = Schema::builtin()?;
    let ds = divisors()?;
    let mut extended = ds.clone();
    extended.push(16);
    let mut signed = ds.clone();
    signed.extend(ds.iter().map(|d| -d));
    let nums = |xs: &[i32]| numbers(&s, &t, tests, forms, xs);
    let domains = Map::from([
        ("cities", cities()?),
        ("points", points(&s)?),
        ("divisors", nums(&ds)?),
        ("extended", nums(&extended)?),
        ("signed", nums(&signed)?),
    ]);
    let mut families = Map::<_, Vec<_>>::new();
    for [name, read] in t.rows(observations, ["by", "read"])? {
        let family = families.entry(name).or_default();
        if family.contains(&read) {
            return Err(format!("repeated observation {name}/{read}"));
        }
        family.push(read);
    }
    let mut out = String::from("domain\tobservation\tquestion\tpoints\tclasses\tdetermined\tfirst\tsecond\tanswer1\tanswer2\n");
    for [domain, by, ask] in t.rows(questions, ["domain", "by", "ask"])? {
        let rows = domains.get(domain).ok_or("unresolved domain")?;
        let obs = families.get(by).ok_or("unknown observation")?;
        let result = partition(rows, obs, ask)?;
        let (a, b, u, v) = result.conflict.unwrap_or(("-", "-", "-", "-"));
        writeln!(
            out,
            "{domain}\t{by}\t{ask}\t{}\t{}\t{}\t{a}\t{b}\t{u}\t{v}",
            rows.len(),
            result.classes,
            result.conflict.is_none()
        )
        .unwrap();
    }
    let mut adopted = Set::new();
    for [kind, feature] in t.rows(admissions, ["accept", "when"])? {
        if !adopted.insert(kind) {
            return Err("ambiguous kind admission".into());
        }
        let mut accepted = vec![];
        for r in &domains["divisors"] {
            match read(r, feature)? {
                "true" => accepted.push(read(r, "id")?),
                "false" => (),
                _ => return Err("admission must be binary".into()),
            }
        }
        writeln!(
            out,
            "# {kind} via {feature}: {} of {} [{}]",
            accepted.len(),
            ds.len(),
            accepted.join(",")
        )
        .unwrap();
    }
    Ok(out)
}

fn main() -> Result<()> {
    let path = std::env::args().nth(1);
    let custom = path
        .map(std::fs::read_to_string)
        .transpose()
        .map_err(|e| e.to_string())?;
    print!("{}", report(custom.as_deref().unwrap_or(PROFILE))?);
    Ok(())
}
#[cfg(test)]
mod tests;
