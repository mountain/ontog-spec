//! O2. Compare what a change produces with what actually continues.
mod fixtures;
mod profile;
mod solve;
use profile::Schema;
use solve::{solve, At};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fmt::Write,
};
type Result<T> = std::result::Result<T, String>;
const PROFILE: &str = include_str!("../profile/continuity.ontog");

fn describe(v: Option<&[usize]>) -> String {
    v.map(|x| x.iter().map(usize::to_string).collect::<Vec<_>>().join(","))
        .unwrap_or_else(|| "empty".into())
}

fn report(text: &str, view: &str, filter: Option<&str>) -> Result<String> {
    let tables = ontog_form::tables::load(text)?;
    let schema = Schema::read(&tables)?;
    let data = fixtures::inputs()?;
    let mut output = String::from(match view {
        "cases" => concat!(
            "case\tn\thistories\tmiddle-maps\tend-maps\tforced-middle\tforced-end",
            "\tpossible-end\torigin-maps\tforced-origin\tpeak-states\tstatus\n"
        ),
        "links" => "case\tquestion\tsource\ttarget\tfrom\tto\tyes\tno\tverdict\n",
        "traces" => "case\texample\thistories\tcontrol\tsignal\torigin\tmiddle\tend\n",
        "records" => "snapshot\tposition\tlabel\tfeature\treading\n",
        _ => return Err("expected cases, links, traces or records".into()),
    });
    if view == "records" {
        for (k, rows) in data {
            for (pos, r) in rows.iter().enumerate() {
                for (field, v) in &r.fields {
                    writeln!(output, "{k}\t{pos}\t{}\t{field}\t{v}", r.label).unwrap()
                }
            }
        }
        return Ok(output);
    }
    let mut seen = Set::new();
    let mut found = false;
    for &q @ [route, policy, bridge, log] in &schema.cases {
        let mut id = format!("{route}-{policy}-{bridge}");
        if log != "none" {
            id.push('-');
            id.push_str(log)
        }
        if !seen.insert(id.clone()) {
            return Err("case name collision".into());
        }
        if filter.is_some_and(|f| f != id) {
            continue;
        }
        found = true;
        let a = solve(&schema, &data, q)?;
        let n = a.n;
        let num = a.total()?;
        match view {
            "cases" => {
                let (f, p) = a.stats(At::End);
                let status = if num == 0 {
                    "conflict"
                } else if f == n {
                    "all-forced"
                } else if p == 0 {
                    "all-ended"
                } else {
                    "underdetermined"
                };
                writeln!(
                    output,
                    "{id}\t{n}\t{num}\t{}\t{}\t{}\t{f}\t{p}\t{}\t{}\t{}\t{status}",
                    a.maps(At::Middle).len(),
                    a.maps(At::End).len(),
                    a.stats(At::Middle).0,
                    a.maps(At::Origin).len(),
                    a.stats(At::Origin).0,
                    a.peak
                )
                .unwrap()
            }
            "traces" => {
                for (state, e) in &a.states {
                    writeln!(
                        output,
                        "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        e.example,
                        e.count,
                        state.control,
                        state.signal.unwrap_or("-"),
                        describe(state.read(At::Origin)),
                        describe(state.read(At::Middle)),
                        describe(state.read(At::End))
                    )
                    .unwrap();
                }
            }
            _ => {
                let route = &schema.routes[route];
                for (question, k, at) in [
                    ("middle", 1, At::Middle),
                    ("end", route.len() - 1, At::End),
                    ("origin", route.len() - 1, At::Origin),
                ] {
                    for (i, row) in a.edges(at).iter().enumerate() {
                        for (j, &yes) in row.iter().enumerate() {
                            let no = num - yes;
                            let verdict = if num == 0 {
                                "conflict"
                            } else if yes == 0 {
                                "excluded"
                            } else if no == 0 {
                                "forced"
                            } else {
                                "contingent"
                            };
                            let x = &data[route[0]][i].label;
                            let y = &data[route[k]][j].label;
                            writeln!(
                                output,
                                "{id}\t{question}\t{i}\t{j}\t{x}\t{y}\t{yes}\t{no}\t{verdict}"
                            )
                            .unwrap()
                        }
                    }
                }
            }
        }
    }
    if !found {
        return Err("unknown case".into());
    }
    Ok(output)
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let view = args.next().unwrap_or_else(|| "cases".into());
    let text = args
        .next()
        .map(std::fs::read_to_string)
        .transpose()
        .map_err(|e| e.to_string())?;
    let filter = args.next();
    if args.next().is_some() {
        return Err("expected view, optional profile and case".into());
    }
    print!(
        "{}",
        report(text.as_deref().unwrap_or(PROFILE), &view, filter.as_deref())?
    );
    Ok(())
}
#[cfg(test)]
mod tests;
