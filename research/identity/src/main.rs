//! O1. Enumerate conclusions justified by a protocol, not a best assignment.
mod fixtures;
mod links;
use fixtures::{Pair, Record};
use links::Model;
use ontog_form::{schema::Schema, tables, term::parse};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fmt::Write,
};
type Result<T> = std::result::Result<T, String>;
const PROFILE: &str = include_str!("../profile/identity.ontog");
struct Report {
    cases: String,
    edges: String,
    expressions: String,
    closed: String,
    records: String,
}

fn candidate(pair: &Pair, keys: &[&str], closed: bool, pins: &[(&str, &str)]) -> Result<Model> {
    let Pair(old, new) = pair;
    if old.is_empty() || old.len() != new.len() || old.len() > 24 {
        return Err("unsupported snapshot sizes".into());
    }
    for snapshot in [old, new] {
        let mut seen = Set::new();
        for item in snapshot {
            if !seen.insert(&item.locator) {
                return Err("duplicate local locator".into());
            }
            for &k in keys {
                if !item.features.contains_key(k) {
                    return Err(format!("reading is unavailable: {k}"));
                }
            }
        }
    }
    let adjacency = old
        .iter()
        .map(|x| {
            new.iter().enumerate().fold(0, |m, (j, y)| {
                if keys.iter().all(|&k| x.features[k] == y.features[k]) {
                    m | (1 << j)
                } else {
                    m
                }
            })
        })
        .collect();
    let mut model = Model::new(adjacency, closed)?;
    let position = |items: &[Record], name: &str| {
        items
            .iter()
            .position(|r| r.locator == name)
            .ok_or_else(|| format!("unknown occurrence {name}"))
    };
    for &(a, b) in pins {
        model.pin(position(old, a)?, position(new, b)?);
    }
    Ok(model)
}

fn expressions(t: &tables::Tables, questions: &str) -> Result<String> {
    let s = Schema::builtin()?;
    let mut out =
        String::from("case\tsame-source\tsame-parsed-term\tsame-extension\tF0-proof\tcontrol\n");
    for [label, x, y] in t.rows(questions, ["case", "left", "right"])? {
        let (a, b) = (parse(x)?, parse(y)?);
        let ext = fixtures::extension(&s, x)? == fixtures::extension(&s, y)?;
        let ast = a == b;
        let (valid, witness) = match s.prove(&[("test-goal".into(), a, b)]) {
            Ok(_) => (true, "-".to_string()),
            Err(e) if e.contains(" counterexample ") => (false, e),
            Err(e) => return Err(e),
        };
        writeln!(out, "{label}\t{}\t{ast}\t{ext}\t{valid}\t{witness}", x == y).unwrap();
    }
    Ok(out)
}

fn graphs(out: &mut String) -> Result<()> {
    for n in 1..=3 {
        let mut histogram = Map::new();
        for mask in 0u32..1 << (n * n) {
            let rows = (0..n).map(|i| (mask >> (i * n)) & ((1 << n) - 1)).collect();
            let s = Model::new(rows, true)?.analyze()?;
            *histogram
                .entry((s.total, s.forced, s.possible))
                .or_insert(0usize) += 1;
        }
        for ((num, f, p), g) in histogram {
            writeln!(out, "graphs\t{n}\t{num}\t{f}\t{p}\t{g}").unwrap();
        }
    }
    Ok(())
}

fn evaluate(src: &str) -> Result<Report> {
    let t = tables::load(src)?;
    let root = t.rows(
        "identity.schema",
        ["cases", "invariants", "links", "questions"],
    )?;
    let &[[cases, features, anchors, questions]] = root.as_slice() else {
        return Err("one schema required".into());
    };
    let domains = Map::from([
        ("cities", fixtures::cities()?),
        ("divisors", fixtures::divisors()?),
        ("forms", fixtures::forms()?),
    ]);
    let mut readings: Map<&str, Vec<&str>> = Map::from([("none", vec![])]);
    for [p, k] in t.rows(features, ["name", "keep"])? {
        let list = readings.entry(p).or_default();
        if p == "none" || list.contains(&k) {
            return Err("repeated or reserved invariant".into());
        }
        list.push(k);
    }
    let mut sources: Map<_, Vec<_>> = Map::new();
    for [domain, name, from, to] in t.rows(anchors, ["over", "source", "before", "after"])? {
        let pair = domains.get(domain).ok_or("unknown link domain")?;
        candidate(pair, &[], false, &[(from, to)])?;
        let links = sources.entry((domain, name)).or_default();
        if name == "none" || links.contains(&(from, to)) {
            return Err("repeated or reserved evidence".into());
        }
        links.push((from, to));
    }
    let mut records = String::from("domain\toccurrence\tfeature\treading\n");
    for (domain, Pair(first, last)) in &domains {
        for r in first.iter().chain(last) {
            for (k, v) in &r.features {
                writeln!(records, "{domain}\t{}\t{k}\t{v}", r.locator).unwrap();
            }
        }
    }
    let mut all = String::from(
        "case\tcoverage\tassume-stable\tsupplied-link\tn\tmatchings\tforced\tpossible\tstatus\n",
    );
    let mut edges = String::from("case\tbefore\tafter\tstatus\tincluded\texcluded\n");
    let mut closed = String::from("case\tn\tmatchings\tforced\tpossible\tgraphs\n");
    let mut labels = Set::new();
    for [label, world, coverage, p, a] in
        t.rows(cases, ["name", "over", "coverage", "under", "given"])?
    {
        if !labels.insert(label) {
            return Err("duplicate comparison".into());
        }
        let d = domains.get(world).ok_or("missing domain")?;
        let complete = match coverage {
            "closed" => true,
            "open" => false,
            _ => return Err("unknown persistence policy".into()),
        };
        let keys = readings.get(p).ok_or("unknown observation family")?;
        let pins = if a == "none" {
            &[][..]
        } else {
            sources
                .get(&(world, a))
                .ok_or("missing source in this domain")?
                .as_slice()
        };
        let r = candidate(d, keys, complete, pins)?.analyze()?;
        let n = d.0.len();
        let (m, f, s) = (r.total, r.forced, r.possible);
        let status = match m {
            0 => "conflict",
            1 => "unique",
            _ => "ambiguous",
        };
        writeln!(
            all,
            "{label}\t{coverage}\t{p}\t{a}\t{n}\t{m}\t{f}\t{s}\t{status}"
        )
        .unwrap();
        if complete {
            writeln!(closed, "{label}\t{n}\t{m}\t{f}\t{s}\t1").unwrap();
        }
        for (i, j, num, state) in r.edges {
            writeln!(
                edges,
                "{label}\t{}\t{}\t{}\t{num}\t{}",
                d.0[i].locator,
                d.1[j].locator,
                state.label(),
                m - num
            )
            .unwrap();
        }
    }
    graphs(&mut closed)?;
    Ok(Report {
        cases: all,
        edges,
        expressions: expressions(&t, questions)?,
        closed,
        records,
    })
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let which = args.next().unwrap_or_else(|| "cases".into());
    let text = args
        .next()
        .map(std::fs::read_to_string)
        .transpose()
        .map_err(|e| e.to_string())?;
    if args.next().is_some() {
        return Err("too many arguments".into());
    }
    let r = evaluate(text.as_deref().unwrap_or(PROFILE))?;
    let output = match which.as_str() {
        "cases" => r.cases,
        "edges" => r.edges,
        "expressions" => r.expressions,
        "closed" => r.closed,
        "records" => r.records,
        _ => {
            return Err("expected cases, edges, expressions, closed or records, optionally followed by a profile".into());
        }
    };
    print!("{output}");
    Ok(())
}

#[cfg(test)]
mod tests;
