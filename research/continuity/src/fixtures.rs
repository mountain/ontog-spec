//! Local observations only. Domain adapters neither access the protocols
//! nor emit cross-edition pairs. Each record has a display label outside
//! the feature map, which the solver cannot use to infer an assignment.
use super::{Map, Result};
use ontog_form::{
    schema::{Schema, PROFILE},
    tables,
    term::parse,
};

#[derive(Clone, Debug)]
pub struct Row {
    pub label: String,
    pub fields: Map<String, String>,
}
pub type Snapshot = Vec<Row>;
fn row<const N: usize>(label: String, fields: [(&str, String); N]) -> Row {
    Row {
        label,
        fields: fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
    }
}
fn cities() -> Result<(Snapshot, Snapshot)> {
    let s = ontog_r0::Schema::builtin()?;
    let data = s.read("places-csv", include_bytes!("../../r0/examples/places.csv"))?;
    let mut names = data
        .iter()
        .map(|r| String::from_utf8(r.get("en")?.to_vec()).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>>>()?;
    let encode = |names: &[String]| {
        names
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let front = names[..=i].iter().filter(|y| *y == x).count();
                let back = names[i..].iter().filter(|y| *y == x).count();
                row(
                    format!("{x}-{front}"),
                    [
                        ("english", x.clone()),
                        ("front", front.to_string()),
                        ("back", back.to_string()),
                    ],
                )
            })
            .collect()
    };
    let source = encode(&names);
    names.sort();
    Ok((source, encode(&names)))
}
fn divisors() -> Result<Snapshot> {
    let ds = tables::load(include_str!("../../foundation/profile/divisors.ontog"))?
        .rows("divisors.relation", ["d"])?
        .into_iter()
        .map(|[d]| d.parse::<u32>().map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>>>()?;
    if ds != (1..=360).filter(|x| 360 % x == 0).collect::<Vec<_>>() {
        return Err("incomplete divisor domain".into());
    }
    Ok(ds
        .into_iter()
        .map(|d| {
            let flag = |x| if d % x == 0 { '1' } else { '0' };
            let prefix = [2, 4, 8, 3, 9].into_iter().map(flag).collect();
            row(
                d.to_string(),
                [("first-five", prefix), ("by-five", flag(5).to_string())],
            )
        })
        .collect())
}
fn forms() -> Result<(Snapshot, Snapshot)> {
    let mut second = PROFILE.to_owned();
    for (role, before, after) in [("b", "marked", "unmarked"), ("c", "unmarked", "marked")] {
        let anchor = format!("    {role}\n    hangzhou\n    ");
        let old = format!("{anchor}{before}\n");
        if second.matches(&old).count() != 1 {
            return Err("changed F0 indication format".into());
        }
        second = second.replace(&old, &format!("{anchor}{after}\n"));
    }
    let decode = |s: Schema| -> Result<Snapshot> {
        ["a", "b", "c"]
            .into_iter()
            .map(|name| {
                let term = parse(name)?;
                let mut points = s.select(&term).collect::<Result<Vec<_>>>()?;
                points.sort_unstable();
                Ok(row(
                    name.to_owned(),
                    [("role", name.to_owned()), ("region", points.join(","))],
                ))
            })
            .collect()
    };
    Ok((decode(Schema::builtin()?)?, decode(Schema::load(&second)?)?))
}
pub fn inputs() -> Result<Map<&'static str, Snapshot>> {
    let (source, sorted) = cities()?;
    let (initial, exchanged) = forms()?;
    Ok(Map::from([
        ("source", source),
        ("sorted", sorted),
        ("codes", divisors()?),
        ("initial", initial),
        ("exchanged", exchanged),
    ]))
}
