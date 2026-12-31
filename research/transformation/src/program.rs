//! S0 owns the source layout. O3 gives one additional kind a local reading.
//! The shared table reader continues to own .schema and .relation blocks.
use super::{Map, Result, Set};
use ontog_form::tables;

#[derive(Debug, Clone)]
pub enum Body {
    Steps(Vec<String>),
    Fields {
        kind: String,
        assignments: Vec<(String, String)>,
    },
}
pub struct Scope {
    pub name: String,
    pub kind: String,
    pub observe: String,
    pub menu: Vec<String>,
}
#[derive(Debug, Clone, Copy)]
pub enum Compare {
    Name,
    InitialReading,
    InitialState,
    ReachableReading,
    ReachableState,
}
#[derive(Clone)]
pub enum Basis {
    Direct(Compare),
    Substitution(String),
}
pub struct Protocol {
    pub name: String,
    pub by: Basis,
    pub allow: [bool; 2], // [distinct, equal]
}
pub struct Program {
    pub bodies: Map<String, Body>,
    pub scopes: Vec<Scope>,
    pub protocols: Vec<Protocol>,
    pub capitals: Map<String, String>,
}
fn unique<V>(m: &mut Map<String, V>, k: &str, v: V) -> Result<()> {
    if m.insert(k.to_string(), v).is_some() {
        return Err(format!("duplicate declaration {k}"));
    }
    Ok(())
}
fn decision(x: &str) -> Result<bool> {
    match x {
        "allow" => Ok(true),
        "reject" => Ok(false),
        _ => Err(format!("unknown decision {x}")),
    }
}
fn parse_bodies(text: &str) -> Result<(Map<String, Body>, tables::Tables)> {
    let doc = ontog_s0::Profile::builtin()?.parse(text.as_bytes());
    if let Some(issue) = doc.findings.first() {
        return Err(format!("{} at byte {}", issue.kind, issue.range.0));
    }
    if doc.references.iter().any(|r| r.kind == "import") {
        return Err("only local programs are supported".into());
    }
    let read = |(a, b): ontog_s0::Span| text[a..b].trim();
    let mut bodies = Map::new();
    let mut rest = String::new();
    for (i, d) in doc.definitions.iter().enumerate() {
        if !d.closed {
            return Err("unclosed declaration".into());
        }
        if read(d.kind) != "transformation" {
            rest.push_str(&text[d.start..d.end]);
            rest.push_str("\n\n");
            continue;
        }
        let name = read(d.name);
        let mut columns = Vec::new();
        let mut roles = Set::new();
        for h in read(d.header.ok_or("missing transformation header")?).split('｜') {
            let (kind, role) = h
                .strip_prefix('{')
                .and_then(|r| r.strip_suffix('}'))
                .and_then(|r| r.split_once(':'))
                .ok_or("expected typed fields")?;
            if !roles.insert(role) || kind.is_empty() || role.is_empty() {
                return Err(format!("invalid field in {name}"));
            }
            columns.push((kind, role))
        }
        let mut rows = Vec::new();
        for r in doc.records.iter().filter(|r| r.definition == i) {
            if r.fields != columns.len() {
                return Err(format!("width mismatch in {name}"));
            }
            rows.push(
                doc.fields[r.first_field..r.first_field + r.fields]
                    .iter()
                    .map(|span| read(*span).to_owned())
                    .collect::<Vec<_>>(),
            );
        }
        if rows.is_empty() {
            return Err(format!("empty transformation {name}"));
        }
        let body = if columns == [("transformation", "step")] {
            Body::Steps(rows.into_iter().flatten().collect())
        } else {
            let kind = columns[0].0;
            if columns.iter().any(|(k, _)| *k != kind) || rows.len() != 1 {
                return Err(format!("expected one output of one kind in {name}"));
            }
            Body::Fields {
                kind: kind.into(),
                assignments: columns
                    .into_iter()
                    .map(|(_, r)| r.to_owned())
                    .zip(rows.pop().unwrap())
                    .collect(),
            }
        };
        unique(&mut bodies, name, body)?;
    }
    Ok((bodies, tables::load(&rest)?))
}

impl Program {
    pub fn read(text: &str) -> Result<Self> {
        Self::with_rules(text, None)
    }

    /// An embedding may supply the protocol rows directly from typed declarations.
    pub fn with_rules(text: &str, rules_from: Option<Vec<[&str; 3]>>) -> Result<Self> {
        let (bodies, t) = parse_bodies(text)?;
        let root = t.rows(
            "transformation.schema",
            [
                "composition",
                "decisions",
                "identity",
                "protocols",
                "scopes",
                "menu",
                "capitals",
            ],
        )?;
        let &[[co, de, id, pr, sc, me, ca]] = root.as_slice() else {
            return Err("expected one transformation schema".into());
        };
        let mut rules = Map::new();
        for [name, equal, distinct] in t.rows(de, ["name", "equal", "distinct"])? {
            unique(&mut rules, name, [decision(distinct)?, decision(equal)?])?
        }
        let mut laws = Map::new();
        for [law, between] in t.rows(co, ["name", "between"])? {
            unique(
                &mut laws,
                law,
                *rules.get(between).ok_or("unknown adjacency relation")?,
            )?
        }
        let mut comparisons = Map::new();
        use Compare::*;
        for [key, over, compare] in t.rows(id, ["name", "over", "compare"])? {
            let by = match (over, compare) {
                ("declaration", "name") => Basis::Direct(Name),
                ("initial", "reading") => Basis::Direct(InitialReading),
                ("initial", "state") => Basis::Direct(InitialState),
                ("reachable", "reading") => Basis::Direct(ReachableReading),
                ("reachable", "state") => Basis::Direct(ReachableState),
                (under, "substitution") => Basis::Substitution(under.into()),
                _ => return Err(format!("unsupported identity basis {over}/{compare}")),
            };
            unique(&mut comparisons, key, by)?
        }
        let mut protocols = vec![];
        let mut names = Set::new();
        let rules = match rules_from {
            Some(rows) => rows,
            None => t.rows(pr, ["name", "law", "by"])?,
        };
        for [name, law, by] in rules {
            if !names.insert(name) {
                return Err("duplicate protocol".into());
            }
            protocols.push(Protocol {
                name: name.into(),
                by: comparisons.get(by).ok_or("unknown identity")?.clone(),
                allow: *laws.get(law).ok_or("unknown law")?,
            })
        }
        // A comparison may consume the result of a different protocol.
        // Cyclic premises, even indirect ones, cannot certify themselves.
        for root in &protocols {
            let mut seen = Set::new();
            let mut next = root;
            while let Basis::Substitution(source) = &next.by {
                if !seen.insert(&next.name) {
                    return Err("cyclic substitution premise".into());
                }
                next = protocols
                    .iter()
                    .find(|p| p.name == *source)
                    .ok_or("unknown source protocol")?;
            }
        }
        let mut scopes = Vec::new();
        let mut names = Set::new();
        for [name, kind, observe] in t.rows(sc, ["name", "input", "observe"])? {
            if !names.insert(name) {
                return Err("duplicate scope".into());
            }
            scopes.push(Scope {
                name: name.into(),
                kind: kind.into(),
                observe: observe.into(),
                menu: vec![],
            });
        }
        for [name, member] in t.rows(me, ["within", "member"])? {
            let s = scopes
                .iter_mut()
                .find(|s| s.name == name)
                .ok_or("unknown scope")?;
            if !bodies.contains_key(member) || s.menu.iter().any(|a| a == member) {
                return Err(format!("missing or duplicate transformation {member}"));
            }
            s.menu.push(member.into())
        }
        if scopes.is_empty() || protocols.is_empty() || scopes.iter().any(|s| s.menu.is_empty()) {
            return Err("empty scope or protocol list".into());
        }
        let mut capitals = Map::new();
        for [place, city] in t.rows(ca, ["province", "capital"])? {
            unique(&mut capitals, place, city.to_string())?
        }
        Ok(Self {
            bodies,
            scopes,
            protocols,
            capitals,
        })
    }
}
