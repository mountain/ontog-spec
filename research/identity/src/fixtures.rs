//! Snapshot adapters. Observations are explicitly exposed. No identifier
//! from the source CSV or cross-time lookup table enters a reading.
use super::Result;
use ontog_form::{
    schema::{Schema, PROFILE},
    tables,
    term::parse,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Record {
    pub locator: String,
    pub features: BTreeMap<String, String>,
}
pub struct Pair(pub Vec<Record>, pub Vec<Record>);

fn row(t: usize, i: usize) -> Record {
    Record {
        locator: format!("t{t}-{}", i + 1),
        features: BTreeMap::new(),
    }
}

pub fn cities() -> Result<Pair> {
    let adapter = ontog_r0::Schema::builtin()?;
    let first = adapter.read("places-csv", include_bytes!("../../r0/examples/places.csv"))?;
    let mut later = first.clone();
    later.reverse();
    for (i, r) in later.iter_mut().enumerate() {
        r.set("city", format!("revision-{}", i + 1).into_bytes())?;
    }
    let wire = adapter.write("places-bin", &later, false)?;
    let second = adapter.read("places-bin", &wire)?;
    if second != later {
        return Err("inconsistent R0 transfer".into());
    }
    let records = |t, rows: &[ontog_r0::Row<'_>]| {
        rows.iter()
            .enumerate()
            .map(|(i, r)| {
                let mut entry = row(t, i);
                for (slot, name) in [("en", "english"), ("province", "province")] {
                    entry.features.insert(
                        name.into(),
                        std::str::from_utf8(r.get(slot)?)
                            .map_err(|e| e.to_string())?
                            .into(),
                    );
                }
                Ok(entry)
            })
            .collect::<Result<Vec<_>>>()
    };
    Ok(Pair(records(0, &first)?, records(1, &second)?))
}

pub fn divisors() -> Result<Pair> {
    let ds = tables::load(include_str!("../../foundation/profile/divisors.ontog"))?
        .rows("divisors.relation", ["d"])?
        .into_iter()
        .map(|[s]| s.parse::<u32>().map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>>>()?;
    if ds != (1..=360).filter(|d| 360 % d == 0).collect::<Vec<_>>() {
        return Err("unexpected O0 domain".into());
    }
    // Generate the second representation from the exponent box alone.
    // Only normalization and ordinary tests may read its mathematical value.
    let mut reps = vec![];
    for c in (0..=1).rev() {
        for b in 0..=2 {
            for a in 0..=3 {
                reps.push(2u32.pow(a) * 3u32.pow(b) * 5u32.pow(c));
            }
        }
    }
    let rows = |t, xs: &[u32]| {
        xs.iter()
            .enumerate()
            .map(|(i, x)| {
                let mut entry = row(t, i);
                entry.features.insert("value".into(), x.to_string());
                for (name, k) in [
                    ("two", 2),
                    ("four", 4),
                    ("eight", 8),
                    ("three", 3),
                    ("nine", 9),
                    ("five", 5),
                ] {
                    entry
                        .features
                        .insert(format!("by-{name}"), (x % k == 0).to_string());
                }
                entry
            })
            .collect()
    };
    Ok(Pair(rows(0, &ds), rows(1, &reps)))
}

pub fn second_profile() -> Result<String> {
    let mut text = PROFILE.to_string();
    for (role, from, to) in [("b", "marked", "unmarked"), ("c", "unmarked", "marked")] {
        let head = format!("    {role}\n    hangzhou\n    ");
        let old = format!("{head}{from}\n");
        if text.matches(&old).count() != 1 {
            return Err("expected F0 indication not found".into());
        }
        text = text.replace(&old, &format!("{head}{to}\n"));
    }
    Ok(text)
}
pub fn extension(s: &Schema, expr: &str) -> Result<String> {
    let term = parse(expr)?;
    let mut points = s.select(&term).collect::<Result<Vec<_>>>()?;
    points.sort_unstable();
    Ok(points.join(","))
}
pub fn forms() -> Result<Pair> {
    let roles = |t, s: &Schema| {
        ["a", "b", "c"]
            .into_iter()
            .enumerate()
            .map(|(i, role)| {
                let mut entry = row(t, i);
                entry.features.insert("role".into(), role.into());
                entry
                    .features
                    .insert("extension".into(), extension(s, role)?);
                Ok(entry)
            })
            .collect::<Result<Vec<_>>>()
    };
    Ok(Pair(
        roles(0, &Schema::builtin()?)?,
        roles(1, &Schema::load(&second_profile()?)?)?,
    ))
}
