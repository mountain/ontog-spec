//! Adapters supply local records and initial states. Transformations are
//! evaluated from their declared output fields, never from their names.
use super::{
    program::{Body, Compare, Program, Scope},
    Map, Result, Set,
};
use ontog_form::{schema::Schema as Forms, tables, term::parse};

struct Row {
    label: String,
    fields: Map<String, String>,
}
fn row<const N: usize>(label: String, fields: [(&str, String); N]) -> Row {
    Row {
        label,
        fields: fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
    }
}
impl Row {
    fn get(&self, key: &str) -> Result<&str> {
        self.fields
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| format!("unknown field {key}"))
    }
}
struct Domain {
    rows: Vec<Row>,
    starts: Vec<usize>,
    forms: Option<Forms>,
}
fn cities(program: &Program) -> Result<Domain> {
    let schema = ontog_r0::Schema::builtin()?;
    let data = schema.read("places-csv", include_bytes!("../../r0/examples/places.csv"))?;
    let mut rows = vec![];
    let spellings = data
        .iter()
        .map(|r| r.get("en"))
        .collect::<Result<Vec<_>>>()?;
    for (i, r) in data.iter().enumerate() {
        let text = |k: &str| String::from_utf8(r.get(k)?.to_vec()).map_err(|e| e.to_string());
        let front = spellings[..=i]
            .iter()
            .filter(|x| **x == spellings[i])
            .count();
        let back = spellings[i..]
            .iter()
            .filter(|x| **x == spellings[i])
            .count();
        let province = text("province")?;
        let capital = program
            .capitals
            .get(&province)
            .ok_or("no capital for province")?;
        rows.push(row(
            text("zh")?,
            [
                ("english", text("en")?),
                ("province", province),
                ("capital", capital.clone()),
                ("front", front.to_string()),
                ("back", back.to_string()),
            ],
        ));
    }
    Ok(Domain {
        starts: (0..rows.len()).collect(),
        rows,
        forms: None,
    })
}
fn divisors() -> Result<Domain> {
    let list = tables::load(include_str!("../../foundation/profile/divisors.ontog"))?;
    let ds = list
        .rows("divisors.relation", ["d"])?
        .into_iter()
        .map(|[x]| x.parse::<i32>().map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>>>()?;
    if ds != (1..=360).filter(|x| 360 % x == 0).collect::<Vec<_>>() {
        return Err("unexpected O0 divisor list".into());
    }
    let mut rows = vec![];
    for (factor, sign, opposite) in [(1, "positive", "negative"), (-1, "negative", "positive")] {
        for &d in &ds {
            let x = (factor * d).to_string();
            rows.push(row(
                x.clone(),
                [
                    ("magnitude", d.to_string()),
                    ("sign", sign.into()),
                    ("opposite", opposite.into()),
                    ("value", x),
                ],
            ));
        }
    }
    Ok(Domain {
        starts: (0..ds.len()).collect(),
        rows,
        forms: None,
    })
}
fn forms() -> Result<Domain> {
    let f = Forms::builtin()?;
    let selected = |name| -> Result<Set<String>> {
        let term = parse(name)?;
        f.select(&term).map(|x| x.map(str::to_string)).collect()
    };
    let b = selected("b")?;
    let c = selected("c")?;
    let points = selected("()")?;
    let mut rows = vec![];
    let mut starts = vec![];
    for (u, v) in [(true, false), (false, true), (true, true), (false, false)] {
        if points
            .iter()
            .any(|p| b.contains(p) == u && c.contains(p) == v)
        {
            starts.push(rows.len())
        }
        let x = u8::from(u).to_string();
        let y = u8::from(v).to_string();
        rows.push(row(format!("{x}{y}"), [("b", x), ("c", y)]));
    }
    Ok(Domain {
        rows,
        starts,
        forms: Some(f),
    })
}
impl Domain {
    fn field(&self, src: &Row, expr: &str) -> Result<String> {
        if let Some(f) = &self.forms {
            let term = parse(expr)?;
            if term.vars() & !6 != 0 {
                return Err("unbound F0 variable".into());
            }
            let val = f.evaluate(&term, &mut |v| {
                src.get(&(v as char).to_string()).ok().map(|x| x == "1")
            })?;
            Ok(u8::from(val).to_string())
        } else if let Some(k) = expr.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
            Ok(src.get(k)?.into())
        } else if expr.contains(['{', '}']) {
            Err("expected a literal or one slot".into())
        } else {
            Ok(expr.into())
        }
    }
    fn apply(&self, index: usize, assignments: &[(String, String)]) -> Result<usize> {
        let mut candidates = (0..self.rows.len()).collect::<Vec<_>>();
        for (dest, expr) in assignments {
            let wanted = self.field(&self.rows[index], expr)?;
            self.rows[0].get(dest)?;
            candidates.retain(|&i| self.rows[i].fields[dest] == wanted);
        }
        match candidates.as_slice() {
            [i] => Ok(*i),
            [] => Err("no destination".into()),
            _ => Err("ambiguous destination".into()),
        }
    }
}

// Cache by (declaration, input). A sequence may reuse earlier calls, but
// expanding a recursive one would need a separate termination policy.
struct Compiler<'a> {
    program: &'a Program,
    kind: &'a str,
    domain: Domain,
    memo: Map<(String, usize), usize>,
    active: Set<String>,
}
impl Compiler<'_> {
    fn call(&mut self, name: &str, x: usize) -> Result<usize> {
        let key = (name.to_owned(), x);
        if !self.active.insert(name.into()) {
            return Err(format!("cyclic composition {name}"));
        }
        if self.active.len() > 96 {
            return Err("composition depth limit".into());
        }
        if let Some(&v) = self.memo.get(&key) {
            self.active.remove(name);
            return Ok(v);
        }
        let value = match self
            .program
            .bodies
            .get(name)
            .ok_or_else(|| format!("unknown step {name}"))?
        {
            Body::Steps(steps) => {
                let mut v = x;
                for a in steps {
                    v = self.call(a, v)?
                }
                v
            }
            Body::Fields { kind, assignments } => {
                if self.kind != kind {
                    return Err(format!("incompatible input kind for {name}"));
                }
                self.domain
                    .apply(x, assignments)
                    .map_err(|e| format!("{name} at {}: {e}", self.domain.rows[x].label))?
            }
        };
        self.active.remove(name);
        self.memo.insert(key, value);
        Ok(value)
    }
}

pub struct Space {
    pub names: Vec<String>,
    pub inputs: Vec<usize>,
    pub labels: Vec<String>,
    pub reading: Vec<String>,
    pub maps: Vec<Vec<usize>>,
}
impl Space {
    pub fn build(program: &Program, scope: &Scope) -> Result<Self> {
        let domain = match scope.kind.as_str() {
            "city" => cities(program)?,
            "divisor" => divisors()?,
            "form" => forms()?,
            other => return Err(format!("unknown adapter {other}")),
        };
        if scope.menu.len() > 64 || domain.starts.is_empty() {
            return Err("unsupported menu or empty input set".into());
        }
        let mut order = domain.starts.clone();
        let inputs = (0..order.len()).collect();
        let mut compile = Compiler {
            program,
            kind: &scope.kind,
            domain,
            memo: Map::new(),
            active: Set::new(),
        };
        let mut maps = vec![vec![]; scope.menu.len()];
        // Compute the ambient closure before comparing any transformations.
        let mut pos = 0;
        while pos < order.len() {
            for (i, op) in scope.menu.iter().enumerate() {
                let dest = compile.call(op, order[pos])?;
                let j = order.iter().position(|&x| x == dest).unwrap_or_else(|| {
                    order.push(dest);
                    order.len() - 1
                });
                maps[i].push(j);
            }
            pos += 1;
        }
        let rows = &compile.domain.rows;
        let labels = order.iter().map(|&i| rows[i].label.clone()).collect();
        let reading = order
            .iter()
            .map(|&i| rows[i].get(&scope.observe).map(str::to_owned))
            .collect::<Result<_>>()?;
        Ok(Self {
            names: scope.menu.clone(),
            inputs,
            labels,
            reading,
            maps,
        })
    }
    pub fn same(&self, by: Compare, a: usize, b: usize) -> bool {
        use Compare::*;
        let (f, g) = (&self.maps[a], &self.maps[b]);
        let visible = |i: usize| self.reading[f[i]] == self.reading[g[i]];
        match by {
            Name => a == b,
            InitialReading => self.inputs.iter().all(|&x| visible(x)),
            InitialState => self.inputs.iter().all(|&x| f[x] == g[x]),
            ReachableReading => (0..self.labels.len()).all(visible),
            ReachableState => f == g,
        }
    }
}
