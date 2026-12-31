//! O3. A finite transformation is a typed declaration. Identity tests are
//! inputs to a protocol. Substitutability is an independent output.
mod context;
mod domain;
mod program;
use context::Machine;
use domain::Space;
use program::{Compare, Program};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fmt::Write,
};
type Result<T> = std::result::Result<T, String>;
const PROFILE: &str = include_str!("../profile/transformations.ontog");

fn actions(space: &Space, word: &[usize]) -> String {
    if word.is_empty() {
        return "ε".into();
    }
    word.iter()
        .map(|&i| space.names[i].as_str())
        .collect::<Vec<_>>()
        .join(" ")
}
fn output(space: &Space, x: Option<usize>) -> String {
    x.map(|i| format!("ok({})", space.reading[i]))
        .unwrap_or_else(|| "rejected".into())
}
// Ordinary relation membership includes both directions and the diagonal
// when they hold. The comparison matrix separately lists only i < j.
fn emit(
    text: &mut String,
    scope: &str,
    protocol: &str,
    menu: &[String],
    edges: &context::Adjacency,
) {
    for (i, row) in edges.iter().enumerate() {
        for (j, &include) in row.iter().enumerate() {
            if include {
                writeln!(
                    text,
                    "\n    {scope}\n    {protocol}\n    {}\n    {}",
                    menu[i], menu[j]
                )
                .unwrap()
            }
        }
    }
}
fn report(p: &Program, mode: &str, args: &[String]) -> Result<String> {
    let mut text = String::from(match mode {
        "compare" => "scope\tprotocol\tleft\tright\tobservation\teffect\tcontext\n",
        "witnesses" => "scope\tprotocol\tleft\tright\tinput\tprefix\tsuffix\tleft-result\tright-result\n",
        "machines" => concat!("scope\tprotocol\tinitial\treachable\tconfigurations",
            "\tclasses\trefinements\taccepted-pairs\n"),
        "relation" => concat!("substitutions.relation {\n    {scope:within}｜{protocol:under}｜",
            "{transformation:left}｜{transformation:right}\n"),
        "successors" => concat!("successors.relation {\n    {scope:within}｜{protocol:under}｜",
            "{transformation:previous}｜{transformation:next}\n"),
        "run" if args.len() >= 3 => "",
        _ => return Err("expected compare, witnesses, machines, relation, successors or run <scope> <protocol> <input> [steps...]".into()),
    });
    if mode != "run" && args.len() > 2 {
        return Err("expected at most a scope and a protocol".into());
    }
    let mut found = false;
    for scope in &p.scopes {
        if args.first().is_some_and(|v| v != &scope.name) {
            continue;
        }
        let s = Space::build(p, scope)?;
        let mut known = Map::new();
        for policy in &p.protocols {
            if args.get(1).is_some_and(|v| v != &policy.name) {
                continue;
            }
            found = true;
            let (area, rule) = (&scope.name, &policy.name);
            let allowed = context::adjacency(&s, &p.protocols, policy, &mut known);
            if mode == "run" {
                let start = s
                    .inputs
                    .iter()
                    .position(|&x| s.labels[x] == args[2])
                    .ok_or("input is outside the initial set")?;
                let word = args[3..]
                    .iter()
                    .map(|a| {
                        s.names
                            .iter()
                            .position(|v| v == a)
                            .ok_or_else(|| format!("unknown action {a}"))
                    })
                    .collect::<Result<Vec<_>>>()?;
                return Ok(format!(
                    "{}\n",
                    output(&s, context::replay(&s, &allowed, s.inputs[start], &word))
                ));
            }
            if mode == "successors" {
                emit(&mut text, area, rule, &s.names, &allowed);
                continue;
            }
            let m = Machine::build(&s, &allowed);
            let pairs = m.relation();
            known.insert(rule.clone(), pairs.clone());
            if mode == "relation" {
                emit(&mut text, area, rule, &s.names, &pairs);
                continue;
            }
            let mut ok = 0;
            for (i, left) in s.names.iter().enumerate() {
                for j in i + 1..s.names.len() {
                    let right = &s.names[j];
                    let same = pairs[i][j];
                    if same {
                        ok += 1
                    }
                    match mode {
                        "compare" => writeln!(
                            text,
                            "{area}\t{rule}\t{left}\t{right}\t{}\t{}\t{}",
                            s.same(Compare::InitialReading, i, j),
                            s.same(Compare::ReachableState, i, j),
                            same
                        )
                        .unwrap(),
                        "witnesses" => {
                            if let Some(w) = m.witness(i, j) {
                                writeln!(
                                    text,
                                    "{area}\t{rule}\t{left}\t{right}\t{}\t{}\t{}\t{}\t{}",
                                    s.labels[w.input],
                                    actions(&s, &w.before),
                                    actions(&s, &w.after),
                                    output(&s, w.left),
                                    output(&s, w.right)
                                )
                                .unwrap()
                            }
                        }
                        _ => (),
                    }
                }
            }
            if mode == "machines" {
                let (n, c, r) = m.counts();
                writeln!(
                    text,
                    "{area}\t{rule}\t{}\t{}\t{n}\t{c}\t{r}\t{ok}",
                    s.inputs.len(),
                    s.labels.len()
                )
                .unwrap()
            }
        }
    }
    if !found {
        return Err("unknown scope or protocol".into());
    }
    if matches!(mode, "relation" | "successors") {
        text.push_str("}\n")
    }
    Ok(text)
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).peekable();
    let source = if args.peek().is_some_and(|a| a == "--profile") {
        args.next();
        Some(
            std::fs::read_to_string(args.next().ok_or("profile path required")?)
                .map_err(|e| e.to_string())?,
        )
    } else {
        None
    };
    let p = Program::read(source.as_deref().unwrap_or(PROFILE))?;
    let mode = args.next().unwrap_or_else(|| "compare".into());
    print!("{}", report(&p, &mode, &args.collect::<Vec<_>>())?);
    Ok(())
}
#[cfg(test)]
mod tests;
