//! S0 parses the file. The O3 reader still owns the transformation profile.
//! The declaration kind determines which typed rows may be used as protocols.
use super::{Map, Op, Result, Set};
use ontog_form::tables;
use ontog_transformation::program::{Program, Scope};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observe {
    Name,
    Substitutions,
    Pairs,
    Language,
}
#[derive(Clone)]
pub struct Term {
    pub left: String,
    pub op: Op,
    pub right: String,
}
pub struct Law {
    pub name: String,
    pub left: String,
    pub right: String,
    pub by: Observe,
}
pub struct Probe {
    pub by: String,
    pub op: Op,
    pub right: String,
    pub identity: String,
    pub check: Observe,
}
pub struct Profile {
    pub base: Program,
    pub names: Vec<String>,
    pub compounds: Map<String, Term>,
    pub identities: Vec<(String, Observe)>,
    pub probes: Vec<Probe>,
    pub terms: Map<String, Term>,
    pub laws: Vec<Law>,
}
fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'-' | b'_'))
}
fn insert<V>(map: &mut Map<String, V>, name: &str, value: V) -> Result<()> {
    if !identifier(name) || map.insert(name.to_string(), value).is_some() {
        return Err(format!("duplicate or invalid name {name}"));
    }
    Ok(())
}
// Check the graph before evaluating. No cyclic term is an equality premise.
fn validate<'a>(
    keys: impl IntoIterator<Item = &'a str>,
    terms: &Map<String, Term>,
    leaves: &Set<&str>,
) -> Result<()> {
    fn visit(
        key: &str,
        terms: &Map<String, Term>,
        leaves: &Set<&str>,
        active: &mut Set<String>,
        done: &mut Map<String, usize>,
    ) -> Result<usize> {
        if leaves.contains(key) {
            return Ok(0);
        }
        if let Some(n) = done.get(key) {
            return Ok(*n);
        }
        if active.len() >= 96 || !active.insert(key.into()) {
            return Err(format!("cyclic or too deep: {key}"));
        }
        let term = terms
            .get(key)
            .ok_or_else(|| format!("unknown protocol or term {key}"))?;
        let depth = 1 + visit(&term.left, terms, leaves, active, done)?.max(visit(
            &term.right,
            terms,
            leaves,
            active,
            done,
        )?);
        if depth > 96 {
            return Err("expression depth limit".into());
        }
        active.remove(key);
        done.insert(key.into(), depth);
        Ok(depth)
    }
    let mut done = Map::new();
    for name in keys {
        visit(name, terms, leaves, &mut Set::new(), &mut done)?;
    }
    Ok(())
}
pub const VARIABLES: [&str; 3] = ["first", "second", "third"];

impl Profile {
    pub fn read(source: &str, transformations: &str) -> Result<Self> {
        let doc = ontog_s0::Profile::builtin()?.parse(source.as_bytes());
        if let Some(issue) = doc.findings.first() {
            return Err(format!("{} at byte {}", issue.kind, issue.range.0));
        }
        if doc.references.iter().any(|r| r.kind == "import") {
            return Err("expected local definitions".into());
        }
        let read = |(a, b): ontog_s0::Span| source[a..b].trim();
        let mut rest = String::new();
        let mut names = vec![];
        let mut seen = Set::new();
        let mut atoms = vec![];
        let mut raw = vec![];
        for (id, def) in doc.definitions.iter().enumerate() {
            if !def.closed {
                return Err("unclosed declaration".into());
            }
            if read(def.kind) != "protocol" {
                rest.push_str(&source[def.start..def.end]);
                rest.push_str("\n\n");
                continue;
            }
            let key = read(def.name);
            if !identifier(key) || !seen.insert(key) {
                return Err(format!("duplicate or invalid protocol {key}"));
            }
            names.push(key.to_string());
            let mut rs = doc.records.iter().filter(|r| r.definition == id);
            let row = rs.next().ok_or("empty protocol")?;
            if rs.next().is_some() {
                return Err(format!("expected one definition of {key}"));
            }
            let fields = doc.fields[row.first_field..row.first_field + row.fields]
                .iter()
                .map(|s| read(*s))
                .collect::<Vec<_>>();
            match (
                read(def.header.ok_or("missing protocol header")?),
                fields.as_slice(),
            ) {
                ("{law:between}｜{identity:by}", [law, by]) => atoms.push([key, *law, *by]),
                ("{protocol:left}｜{composition:by}｜{protocol:right}", [l, op, r]) => {
                    raw.push((key, *l, *op, *r))
                }
                _ => return Err(format!("invalid protocol row in {key}")),
            }
        }
        let tables = tables::load(&rest)?;
        let root = tables.rows(
            "protocol.schema",
            [
                "composition",
                "identity",
                "menus",
                "probes",
                "terms",
                "laws",
            ],
        )?;
        let &[[co, id, menus, pr, tr, la]] = root.as_slice() else {
            return Err("expected one protocol schema".into());
        };
        let mut ops = Map::new();
        for [name, over, require] in tables.rows(co, ["name", "over", "require"])? {
            let op = match (over, require) {
                ("whole", "all") => Op::Both,
                ("whole", "any") => Op::Either,
                ("split", "all") => Op::Then,
                _ => return Err(format!("unknown composition {over}/{require}")),
            };
            insert(&mut ops, name, op)?;
        }
        let operator = |name: &str| {
            ops.get(name)
                .copied()
                .ok_or_else(|| format!("unknown composition {name}"))
        };
        let term = |l: &str, op: &str, r: &str| -> Result<Term> {
            Ok(Term {
                left: l.into(),
                op: operator(op)?,
                right: r.into(),
            })
        };
        let mut compounds = Map::new();
        for (key, l, op, r) in raw {
            insert(&mut compounds, key, term(l, op, r)?)?;
        }
        validate(
            seen.iter().copied(),
            &compounds,
            &atoms.iter().map(|v| v[0]).collect(),
        )?;
        let mut base = Program::with_rules(transformations, Some(atoms))?;
        let mut restricted = Vec::<Scope>::new();
        let mut from = Map::new();
        for [name, source, member] in tables.rows(menus, ["name", "from", "member"])? {
            let parent = base
                .scopes
                .iter()
                .find(|s| s.name == source)
                .ok_or("missing source scope")?;
            if !identifier(name)
                || base.scopes.iter().any(|s| s.name == name)
                || !parent.menu.iter().any(|a| a == member)
            {
                return Err(format!("invalid restricted menu {name}/{member}"));
            }
            let i = restricted
                .iter()
                .position(|s| s.name == name)
                .unwrap_or_else(|| {
                    restricted.push(Scope {
                        name: name.into(),
                        kind: parent.kind.clone(),
                        observe: parent.observe.clone(),
                        menu: vec![],
                    });
                    restricted.len() - 1
                });
            if from.insert(name, source).is_some_and(|prev| prev != source)
                || restricted[i].menu.iter().any(|a| a == member)
            {
                return Err(format!("inconsistent or duplicate menu {name}"));
            }
            restricted[i].menu.push(member.into());
        }
        base.scopes.extend(restricted);
        let mut ids = Map::new();
        let mut identities = vec![];
        for [name, observe] in tables.rows(id, ["name", "compare"])? {
            let value = match observe {
                "declaration" => Observe::Name,
                "substitutions" => Observe::Substitutions,
                "two-calls" => Observe::Pairs,
                "language" => Observe::Language,
                _ => return Err(format!("unknown observation {observe}")),
            };
            insert(&mut ids, name, value)?;
            identities.push((name.to_owned(), value));
        }
        let identity = |key: &str| {
            ids.get(key)
                .copied()
                .ok_or_else(|| format!("unknown identity {key}"))
        };
        let mut probes = vec![];
        for [op, right, key] in tables.rows(pr, ["by", "right", "compare"])? {
            if !seen.contains(right) {
                return Err(format!("unknown probe {right}"));
            }
            probes.push(Probe {
                by: op.into(),
                op: operator(op)?,
                right: right.into(),
                identity: key.into(),
                check: identity(key)?,
            });
        }
        let mut terms = Map::new();
        for [name, l, op, r] in tables.rows(tr, ["name", "left", "by", "right"])? {
            if VARIABLES.contains(&name) {
                return Err("shadowed variable".into());
            }
            insert(&mut terms, name, term(l, op, r)?)?;
        }
        let mut laws = vec![];
        let mut labels = Set::new();
        for [name, l, r, by] in tables.rows(la, ["name", "left", "right", "by"])? {
            if !identifier(name) || !labels.insert(name) {
                return Err(format!("bad law {name}"));
            }
            laws.push(Law {
                name: name.into(),
                left: l.into(),
                right: r.into(),
                by: identity(by)?,
            });
        }
        validate(
            terms.keys().map(String::as_str).chain(
                laws.iter()
                    .flat_map(|l| [l.left.as_str(), l.right.as_str()]),
            ),
            &terms,
            &Set::from(VARIABLES),
        )?;
        Ok(Self {
            base,
            names,
            compounds,
            identities,
            probes,
            terms,
            laws,
        })
    }
}
