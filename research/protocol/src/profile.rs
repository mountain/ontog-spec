//! Elaborate bindings before any evaluation. All tables are ordinary S0
//! records. Law templates bind functions, and steps follow occurrence order.
use ontog_form::tables;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
type Result<T> = std::result::Result<T, String>;
pub const PROFILE: &str = include_str!("../profile/protocol.ontog");
pub const FORMS: &[&str] = &["weather-csv", "places-csv", "brief-zh", "source"];

#[derive(Debug)]
pub struct Goal<'a> {
    pub law: &'a str,
    pub observation: &'a str,
    pub by: &'a str,
    pub independent: bool,
    pub left: Vec<&'a str>,
    pub right: Vec<&'a str>,
}
#[derive(Debug)]
pub struct Entry<'a> {
    pub name: &'a str,
    pub function: &'a str,
    pub protocol: &'a str,
    pub domain: &'a str,
    pub kind: &'a str,
    pub form: &'a str,
    pub samples: Vec<&'a str>,
    pub ops: Vec<&'a str>,
    pub goals: Vec<Goal<'a>>,
}
#[derive(Debug)]
pub struct Profile(pub tables::Tables);
fn check(name: &str) -> Result<()> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        Err(format!("invalid identifier {name}"))
    } else {
        Ok(())
    }
}
fn unique<'a, T>(map: &mut Map<&'a str, T>, key: &'a str, t: T) -> Result<()> {
    check(key)?;
    if map.insert(key, t).is_some() {
        return Err(format!("duplicate {key}"));
    }
    Ok(())
}
fn lookup<'b, T>(map: &'b Map<&str, T>, key: &str) -> Result<&'b T> {
    map.get(key).ok_or_else(|| format!("unresolved {key}"))
}
fn arity(template: &str) -> Result<usize> {
    if template == "{function:input}" {
        return Ok(0);
    }
    let mut rest = template;
    let mut n = 0;
    while let Some(t) = rest.strip_prefix("{function:f}") {
        n += 1;
        rest = t;
    }
    if !rest.is_empty() || !(1..=8).contains(&n) {
        return Err("expected one to eight uses of f or the input".into());
    }
    Ok(n)
}
struct Functions<'a> {
    defs: Map<&'a str, (&'a str, &'a str, &'a str)>,
    steps: Map<&'a str, Vec<&'a str>>,
    heights: Map<&'a str, usize>,
    plans: Map<&'a str, Vec<&'a str>>,
}
impl<'a> Functions<'a> {
    fn resolve(&mut self, name: &'a str, stack: &mut Set<&'a str>) -> Result<Vec<&'a str>> {
        if let Some(ops) = self.plans.get(name) {
            return Ok(ops.clone());
        }
        if stack.len() >= 64 || !stack.insert(name) {
            return Err(format!("recursive or deep composition {name}"));
        }
        let &(from, to, mode) = lookup(&self.defs, name)?;
        let ops = if mode == "compose" {
            let mut result = vec![];
            let mut kind = from;
            for child in lookup(&self.steps, name)?.clone() {
                let &(a, b, _) = lookup(&self.defs, child)?;
                if a != kind {
                    return Err(format!("type mismatch at {child} in {name}"));
                }
                result.extend(self.resolve(child, stack)?);
                if result.len() > 32 {
                    return Err("composition budget".into());
                }
                kind = b;
            }
            if kind != to || result.is_empty() {
                return Err(format!("wrong result for {name}"));
            }
            result
        } else {
            if !matches!(
                (mode, from, to),
                ("read", "wire", "annotated")
                    | ("forget", "annotated", "object")
                    | ("write", "object", "wire")
                    | ("restore", "annotated", "wire")
                    | ("contract", "tickets", "tickets")
            ) {
                return Err(format!("invalid native signature for {name}"));
            }
            vec![mode]
        };
        let depth = 1 + self
            .steps
            .get(name)
            .into_iter()
            .flatten()
            .map(|k| self.heights[k])
            .max()
            .unwrap_or(0);
        if depth > 64 {
            return Err("composition depth budget".into());
        }
        self.heights.insert(name, depth);
        stack.remove(name);
        self.plans.insert(name, ops.clone());
        Ok(ops)
    }
}
impl Profile {
    pub fn load(text: &str) -> Result<Self> {
        Ok(Self(tables::load(text)?))
    }
    pub fn entries(&self) -> Result<Vec<Entry<'_>>> {
        let t = &self.0;
        let roots = t.rows(
            "checking.schema",
            [
                "observations",
                "functions",
                "steps",
                "laws",
                "protocols",
                "domains",
                "bindings",
            ],
        )?;
        let &[[observations, functions, steps, laws, protocols, domains, bindings]] =
            roots.as_slice()
        else {
            return Err("expected one checking schema".into());
        };
        let mut obs = Map::new();
        for [name, subject, by] in t.rows(observations, ["name", "subject", "by"])? {
            if !matches!(
                (subject, by),
                ("wire", "decoded" | "bytes")
                    | ("object", "value")
                    | ("tickets", "set" | "mass" | "trace")
            ) {
                return Err("unknown observer or subject".into());
            }
            unique(&mut obs, name, (subject, by))?;
        }
        let mut fun = Functions {
            defs: Map::new(),
            steps: Map::new(),
            plans: Map::new(),
            heights: Map::new(),
        };
        for [name, a, b, mode] in t.rows(functions, ["name", "input", "output", "by"])? {
            unique(&mut fun.defs, name, (a, b, mode))?;
        }
        for [owner, child] in t.rows(steps, ["owner", "call"])? {
            if lookup(&fun.defs, owner)?.2 != "compose" {
                return Err("native step list".into());
            }
            fun.steps.entry(owner).or_default().push(child)
        }
        for name in fun.defs.keys().copied().collect::<Vec<_>>() {
            fun.resolve(name, &mut Set::new())?;
        }
        let mut templates = Map::new();
        for [name, given, left, right] in t.rows(laws, ["name", "given", "left", "right"])? {
            let two = match given {
                "same-input" => false,
                "same-object" => true,
                _ => return Err("unknown precondition".into()),
            };
            let (l, r) = (arity(left)?, arity(right)?);
            if l == r && (!two || l == 0) {
                return Err("vacuous law".into());
            }
            unique(&mut templates, name, (two, l, r))?;
        }
        let mut req = Map::new();
        for [p, law, view] in t.rows(protocols, ["name", "require", "through"])? {
            check(p)?;
            let (subject, _) = lookup(&obs, view)?;
            let (two, _, _) = lookup(&templates, law)?;
            if *two && *subject != "wire" {
                return Err("spelling comparison needs a wire".into());
            }
            let rows = req.entry(p).or_insert_with(Vec::new);
            if rows.contains(&(law, view)) {
                return Err("duplicate requirement".into());
            }
            rows.push((law, view));
        }
        let mut sources = Map::new();
        for [name, kind, source] in t.rows(domains, ["name", "kind", "source"])? {
            let samples = if kind == "tickets" {
                let mut seen = Set::new();
                let mut cases = vec![];
                for [s] in t.rows(source, ["population"])? {
                    if !(1..=6).contains(&s.len())
                        || !s.bytes().all(|b| matches!(b, b'A' | b'B'))
                        || !seen.insert(s)
                    {
                        return Err("duplicate or invalid population".into());
                    }
                    cases.push(s)
                }
                if cases.is_empty() {
                    return Err("empty domain".into());
                }
                cases
            } else if matches!(kind, "wire" | "object") && FORMS.contains(&source) {
                vec!["-"]
            } else {
                return Err("unknown domain source".into());
            };
            unique(&mut sources, name, (kind, source, samples))?;
        }
        let mut names = Set::new();
        let mut entries = vec![];
        for [name, function, protocol, domain] in
            t.rows(bindings, ["entry", "use", "under", "on"])?
        {
            check(name)?;
            if !names.insert(name) {
                return Err("duplicate entry".into());
            }
            let &(kind, form, ref samples) = lookup(&sources, domain)?;
            let &(a, b, _) = lookup(&fun.defs, function)?;
            if a != kind || b != kind {
                return Err(format!("expected an endomorphism of {kind}"));
            }
            let ops = lookup(&fun.plans, function)?.clone();
            let mut goals = vec![];
            for &(law, observation) in lookup(&req, protocol)? {
                let &(subject, by) = lookup(&obs, observation)?;
                if subject != kind {
                    return Err(format!("observer type mismatch for {name}"));
                }
                let &(independent, l, r) = lookup(&templates, law)?;
                goals.push(Goal {
                    law,
                    observation,
                    by,
                    independent,
                    left: ops.repeat(l),
                    right: ops.repeat(r),
                })
            }
            entries.push(Entry {
                name,
                function,
                protocol,
                domain,
                kind,
                form,
                samples: samples.clone(),
                ops,
                goals,
            });
        }
        if entries.is_empty() {
            return Err("no entries".into());
        }
        Ok(entries)
    }
}
