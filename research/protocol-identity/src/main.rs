//! O4. Compare the programs a protocol admits and the very different
//! question of which transformations can be substituted in such programs.
mod language;
mod profile;

use language::{Language, Op};
use ontog_transformation::{
    context::{adjacency, Adjacency},
    domain::Space,
    program::Scope,
    Result,
};
use profile::{Observe, Profile, Term, VARIABLES};
use std::{
    cell::OnceCell,
    collections::{BTreeMap as Map, BTreeSet as Set},
    fmt::Write,
    rc::Rc,
};

const PROFILE: &str = include_str!("../profile/protocols.ontog");
struct Policy {
    language: Language,
    substitution: OnceCell<Adjacency>,
    pairs: OnceCell<Adjacency>,
}
type Ref = Rc<Policy>;
impl Policy {
    fn new(language: Language) -> Ref {
        Rc::new(Self {
            language,
            substitution: OnceCell::new(),
            pairs: OnceCell::new(),
        })
    }
    fn substitutions(&self, s: &Space) -> &Adjacency {
        self.substitution
            .get_or_init(|| self.language.substitutions(s))
    }
    fn pairs(&self) -> &Adjacency {
        self.pairs.get_or_init(|| self.language.pairs())
    }
    fn same(&self, rhs: &Self, by: Observe, s: &Space) -> Result<bool> {
        Ok(match by {
            Observe::Name => std::ptr::eq(self, rhs), // one allocation per definition or term
            Observe::Substitutions => self.substitutions(s) == rhs.substitutions(s),
            Observe::Pairs => self.pairs() == rhs.pairs(),
            Observe::Language => self.language.witness(&rhs.language)?.is_none(),
        })
    }
    fn combine(&self, op: Op, rhs: &Self) -> Result<Ref> {
        self.language.combine(op, &rhs.language).map(Self::new)
    }
    fn run(&self, s: &Space, x: usize, word: &[usize]) -> String {
        if !self.language.accepts(word) {
            return "rejected".into();
        }
        let y = word.iter().fold(x, |v, &a| s.maps[a][v]);
        format!("ok({})", s.reading[y])
    }
}
struct Solver<'a> {
    profile: &'a Profile,
    space: Space,
    policies: Map<String, Ref>,
    known: Map<String, Adjacency>,
}
impl<'a> Solver<'a> {
    fn new(profile: &'a Profile, area: &Scope) -> Result<Self> {
        Ok(Self {
            profile,
            space: Space::build(&profile.base, area)?,
            policies: Map::new(),
            known: Map::new(),
        })
    }
    // Only visit the dependency cone of the requested protocol.
    fn get(&mut self, name: &str) -> Result<Ref> {
        if let Some(p) = self.policies.get(name) {
            return Ok(p.clone());
        }
        let p = if let Some(t) = self.profile.compounds.get(name) {
            self.get(&t.left)?
                .combine(t.op, self.get(&t.right)?.as_ref())?
        } else {
            let atoms = &self.profile.base.protocols;
            let atom = atoms
                .iter()
                .find(|p| p.name == name)
                .ok_or_else(|| format!("unknown protocol {name}"))?;
            let edges = adjacency(&self.space, atoms, atom, &mut self.known);
            Policy::new(Language::local(&edges))
        };
        self.policies.insert(name.to_string(), p.clone());
        Ok(p)
    }
}
fn actions(space: &Space, word: &[usize]) -> String {
    word.iter()
        .map(|&a| space.names[a].as_str())
        .collect::<Vec<_>>()
        .join(" ")
}
fn word(space: &Space, args: &[String]) -> Result<Vec<usize>> {
    args.iter()
        .map(|a| {
            space
                .names
                .iter()
                .position(|v| v == a)
                .ok_or_else(|| format!("unknown transformation {a}"))
        })
        .collect()
}

fn term(key: &str, terms: &Map<String, Term>, env: &mut Map<String, Ref>) -> Result<Ref> {
    if let Some(p) = env.get(key) {
        return Ok(p.clone());
    }
    let t = &terms[key];
    let p = term(&t.left, terms, env)?.combine(t.op, term(&t.right, terms, env)?.as_ref())?;
    env.insert(key.into(), p.clone());
    Ok(p)
}
fn dependencies<'a>(k: &'a str, terms: &'a Map<String, Term>, seen: &mut Set<&'a str>) {
    if seen.insert(k) {
        if let Some(t) = terms.get(k) {
            dependencies(&t.left, terms, seen);
            dependencies(&t.right, terms, seen);
        }
    }
}
fn laws(out: &mut String, area: &str, profile: &Profile, s: &Space, catalog: &[Ref]) -> Result<()> {
    for law in &profile.laws {
        let mut seen = Set::new();
        dependencies(&law.left, &profile.terms, &mut seen);
        dependencies(&law.right, &profile.terms, &mut seen);
        let vars = VARIABLES
            .into_iter()
            .filter(|v| seen.contains(v))
            .collect::<Vec<_>>();
        let mut failures = 0;
        let mut sample = None;
        let mut shortest: Option<Vec<usize>> = None;
        let total = catalog
            .len()
            .checked_pow(vars.len() as u32)
            .ok_or("too many law bindings")?;
        for i in 0..total {
            let mut n = i;
            let mut env = Map::new();
            let mut names = vec![];
            for v in &vars {
                let k = n % catalog.len();
                n /= catalog.len();
                names.push(format!("{v}={}", profile.names[k]));
                env.insert(v.to_string(), catalog[k].clone());
            }
            let left = term(&law.left, &profile.terms, &mut env)?;
            let right = term(&law.right, &profile.terms, &mut env)?;
            if left.same(&right, law.by, s)? {
                continue;
            }
            failures += 1;
            let w = left.language.witness(&right.language)?;
            if sample.is_none()
                || w.as_ref()
                    .is_some_and(|w| shortest.as_ref().is_none_or(|v| w.len() < v.len()))
            {
                sample = Some(names.join(" "));
                shortest = w;
            }
        }
        writeln!(
            out,
            "{area}\t{}\t{total}\t{failures}\t{}\t{}",
            law.name,
            sample.unwrap_or_else(|| "-".into()),
            shortest
                .as_deref()
                .map(|w| actions(s, w))
                .unwrap_or_else(|| "-".into())
        )
        .unwrap();
    }
    Ok(())
}
fn probes(out: &mut String, area: &str, p: &Profile, s: &Space, catalog: &[Ref]) -> Result<()> {
    for probe in &p.probes {
        let right = &catalog[p.names.iter().position(|n| *n == probe.right).unwrap()];
        let applied = catalog
            .iter()
            .map(|x| x.combine(probe.op, right))
            .collect::<Result<Vec<_>>>()?;
        for i in 0..catalog.len() {
            for j in i + 1..catalog.len() {
                if !catalog[i].same(&catalog[j], probe.check, s)?
                    || applied[i].same(&applied[j], probe.check, s)?
                {
                    continue;
                }
                let mut pair = String::new();
                if probe.check == Observe::Substitutions {
                    let (a, b) = (applied[i].substitutions(s), applied[j].substitutions(s));
                    'search: for x in 0..a.len() {
                        for y in x + 1..a.len() {
                            if a[x][y] != b[x][y] {
                                pair = format!(
                                    "{} {} {} {}",
                                    s.names[x], s.names[y], a[x][y], b[x][y]
                                );
                                break 'search;
                            }
                        }
                    }
                }
                writeln!(
                    out,
                    "{area}\t{}\t{}\t{}\t{}\t{}\t{pair}",
                    p.names[i], p.names[j], probe.by, probe.right, probe.identity
                )
                .unwrap();
            }
        }
    }
    Ok(())
}
fn report(p: &Profile, mode: &str, args: &[String]) -> Result<String> {
    let mut out=String::from(match mode {
        "compare"=>"scope\tleft\tright\tsubstitution\tpairs\ttrace\n",
        "witnesses"=>"scope\tleft\tright\tinput\tsteps\tleft-result\tright-result\n",
        "transformations"=>"scope\tprotocol\tleft\tright\tcontext\n",
        "probes"=>"scope\tleft\tright\tby\twith\tidentity\tfirst-difference\n",
        "laws"=>"scope\tlaw\tbindings\tfailures\tassignment\tsteps\n",
        "relation"=>"equivalences.relation {\n    {scope:within}｜{identity:by}｜{protocol:left}｜{protocol:right}\n",
        "run" if args.len()>=3=>"",
        "distinguish" if args.len()==3=>"",
        _=>return Err("expected compare, witnesses, transformations, probes, laws, relation [scope], distinguish <scope> <left> <right> or run <scope> <protocol> <input> [steps...]".into()),
    });
    if args.len() > 1 && !matches!(mode, "run" | "distinguish") {
        return Err("unexpected argument".into());
    }
    let mut found = false;
    for scope in &p.base.scopes {
        let area = &scope.name;
        if args.first().is_some_and(|v| v != area) {
            continue;
        }
        found = true;
        let mut solve = Solver::new(p, scope)?;
        if mode == "run" {
            let x = solve.get(&args[1])?;
            let s = &solve.space;
            let input = *s
                .inputs
                .iter()
                .find(|&&i| s.labels[i] == args[2])
                .ok_or("unknown initial input")?;
            return Ok(format!("{}\n", x.run(s, input, &word(s, &args[3..])?)));
        }
        if mode == "distinguish" {
            let (left, right) = (solve.get(&args[1])?, solve.get(&args[2])?);
            let s = &solve.space;
            return Ok(match left.language.witness(&right.language)? {
                None => "equivalent\n".into(),
                Some(w) => format!(
                    "{}\t{}\t{}\t{}\n",
                    s.labels[s.inputs[0]],
                    actions(s, &w),
                    left.run(s, s.inputs[0], &w),
                    right.run(s, s.inputs[0], &w)
                ),
            });
        }
        let all = p
            .names
            .iter()
            .map(|key| solve.get(key))
            .collect::<Result<Vec<_>>>()?;
        let s = &solve.space;
        if mode == "laws" {
            laws(&mut out, area, p, s, &all)?;
            continue;
        }
        if mode == "probes" {
            probes(&mut out, area, p, s, &all)?;
            continue;
        }
        for (i, left) in all.iter().enumerate() {
            let a = &p.names[i];
            if mode == "transformations" {
                for (x, row) in left.substitutions(s).iter().enumerate() {
                    for (y, ok) in row.iter().enumerate().skip(x + 1) {
                        writeln!(out, "{area}\t{a}\t{}\t{}\t{ok}", s.names[x], s.names[y]).unwrap();
                    }
                }
                continue;
            }
            for (j, right) in all.iter().enumerate() {
                let b = &p.names[j];
                if mode == "relation" {
                    for (key, by) in &p.identities {
                        if left.same(right, *by, s)? {
                            writeln!(out, "\n    {area}\n    {key}\n    {a}\n    {b}").unwrap();
                        }
                    }
                } else if i < j {
                    let witness = left.language.witness(&right.language)?;
                    if mode == "compare" {
                        writeln!(
                            out,
                            "{area}\t{a}\t{b}\t{}\t{}\t{}",
                            left.substitutions(s) == right.substitutions(s),
                            left.pairs() == right.pairs(),
                            witness.is_none()
                        )
                        .unwrap();
                    } else if let Some(w) = witness {
                        let x = s.inputs[0];
                        writeln!(
                            out,
                            "{area}\t{a}\t{b}\t{}\t{}\t{}\t{}",
                            s.labels[x],
                            actions(s, &w),
                            left.run(s, x, &w),
                            right.run(s, x, &w)
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
    if !found {
        return Err("unknown scope".into());
    }
    if mode == "relation" {
        out.push_str("}\n");
    }
    Ok(out)
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).peekable();
    let source = if args.peek().is_some_and(|a| a == "--profile") {
        args.next();
        Some(
            std::fs::read_to_string(args.next().ok_or("missing profile")?)
                .map_err(|e| e.to_string())?,
        )
    } else {
        None
    };
    let p = Profile::read(
        source.as_deref().unwrap_or(PROFILE),
        ontog_transformation::PROFILE,
    )?;
    print!(
        "{}",
        report(
            &p,
            &args.next().unwrap_or_else(|| "compare".into()),
            &args.collect::<Vec<_>>()
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests;
