//! Compile ordinary, role-addressed WD1 tables from a trusted profile.
//! S0 supplies only physical source structure. No imports or execution.
use crate::{atom::Atom, lex::Lexer, Result};
use std::{
    collections::{BTreeMap as Map, BTreeSet},
    sync::Arc,
};

#[derive(Debug)]
struct Table {
    cols: Vec<String>,
    data: Vec<Vec<String>>,
}

fn slot(s: &str) -> Result<(&str, &str)> {
    let (t, r) = s
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .and_then(|s| s.split_once(':'))
        .ok_or_else(|| format!("expected named slot: {s}"))?;
    let valid = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    };
    if !valid(t) || !valid(r) {
        return Err(format!("bad slot {s}"));
    }
    Ok((t, r))
}
fn fields(s: &str) -> Result<Vec<(&str, &str)>> {
    let mut seen = BTreeSet::new();
    s.split('｜')
        .map(|s| {
            let pair = slot(s)?;
            if !seen.insert(pair.1) {
                return Err(format!("duplicate role {}", pair.1));
            }
            Ok(pair)
        })
        .collect()
}
impl Table {
    fn column(&self, key: &str) -> Result<usize> {
        self.cols
            .iter()
            .position(|s| s == key)
            .ok_or_else(|| format!("missing column {key}"))
    }
    fn rows<const N: usize>(&self, keys: [&str; N]) -> Result<Vec<[&str; N]>> {
        if self.cols.len() != N {
            return Err(format!("expected {keys:?}"));
        }
        let mut indices = [0; N];
        for (i, &k) in keys.iter().enumerate() {
            indices[i] = self.column(k)?;
        }
        Ok(self
            .data
            .iter()
            .map(|row| indices.map(|i| row[i].as_str()))
            .collect())
    }
}

fn tables(text: &str) -> Result<Map<String, Table>> {
    let d = ontog_s0::Profile::builtin()?.parse(text.as_bytes());
    if !d.findings.is_empty() || d.references.iter().any(|r| r.kind == "import") {
        return Err(format!(
            "expected a complete, local profile: {:?}",
            d.findings.first()
        ));
    }
    let slice = |(a, b)| text[a..b].trim();
    let mut tables = Map::new();
    let mut rows = d.records.iter().peekable();
    for (i, def) in d.definitions.iter().enumerate() {
        let name = format!("{}.{}", slice(def.name), slice(def.kind));
        let cols = fields(slice(def.header.ok_or("missing header")?))?
            .into_iter()
            .map(|(_, r)| r.to_owned())
            .collect::<Vec<_>>();
        let mut data = vec![];
        while let Some(row) = rows.next_if(|row| row.definition == i) {
            if row.fields != cols.len() {
                return Err(format!("wrong width of {name}"));
            }
            data.push(
                d.fields[row.first_field..row.first_field + row.fields]
                    .iter()
                    .map(|&s| slice(s).to_owned())
                    .collect(),
            );
        }
        if tables.insert(name.clone(), Table { cols, data }).is_some() {
            return Err(format!("duplicate {name}"));
        }
    }
    Ok(tables)
}
#[derive(Debug)]
pub(crate) struct Dict {
    pub from: Map<Vec<u8>, Vec<u8>>,
    pub to: Map<Vec<u8>, Vec<u8>>,
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Type {
    Text,
    Int,
    Bytes,
}
#[derive(Debug)]
pub(crate) struct Shape {
    pub name: String,
    pub roles: Vec<String>,
    pub types: Vec<Type>,
    pub laws: Vec<(String, usize, usize)>,
}
impl Shape {
    pub fn index(&self, role: &str) -> Result<usize> {
        self.roles
            .iter()
            .position(|r| r == role)
            .ok_or_else(|| format!("unknown role {role}"))
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Bind {
    Field(usize),
    Diff(usize, usize),
}
#[derive(Debug)]
pub(crate) struct Field {
    pub atom: Atom,
    pub dict: Option<Arc<Dict>>,
    pub bind: Bind,
    pub after: Vec<u8>,
}
#[derive(Debug)]
pub(crate) enum Frame {
    Lines,
    Csv,
    Paragraphs,
    Document,
    Packed,
    Tokens(Box<Lexer>, usize),
}
#[derive(Debug)]
pub(crate) struct Collection {
    pub shape: Arc<Shape>,
    pub keep: String,
    pub choose: String,
    pub key: usize,
}
#[derive(Debug)]
pub(crate) struct Plan {
    pub collection: Arc<Collection>,
    pub frame: Frame,
    pub header: Vec<u8>,
    pub before: Vec<u8>,
    pub fields: Vec<Field>,
}
#[derive(Debug)]
pub struct Schema {
    pub(crate) read: Map<String, Arc<Plan>>,
    pub(crate) write: Map<String, Arc<Plan>>,
}
pub const DEFAULT: &str = concat!(
    include_str!("../profile/io.ontog"),
    "\n",
    include_str!("../profile/lexical.ontog")
);
impl Schema {
    pub fn builtin() -> Result<Self> {
        Self::load(DEFAULT)
    }
    pub fn load(text: &str) -> Result<Self> {
        let all = tables(text)?;
        let get = |key: &str| {
            all.get(key)
                .ok_or_else(|| format!("missing relation {key}"))
        };
        let roots = get("io.schema")?.rows([
            "reader",
            "writer",
            "structure",
            "collection",
            "labels",
            "laws",
        ])?;
        let &[[reader, writer, structures, collections, labels, laws]] = roots.as_slice() else {
            return Err("expected one interface".into());
        };
        let mut shapes = Map::new();
        for [name, header] in get(structures)?.rows(["structure", "fields"])? {
            let mut shape = Shape {
                name: name.into(),
                roles: vec![],
                types: vec![],
                laws: vec![],
            };
            for (t, r) in fields(header)? {
                shape.roles.push(r.to_owned());
                shape.types.push(match t {
                    "text" => Type::Text,
                    "integer" => Type::Int,
                    "bytes" => Type::Bytes,
                    _ => return Err(format!("bad type {t}")),
                });
            }
            if shapes.insert(name, shape).is_some() {
                return Err("duplicate structure".into());
            }
        }
        for [name, op, a, b, c] in
            get(laws)?.rows(["structure", "use", "left", "right", "result"])?
        {
            let shape = shapes.get_mut(name).ok_or("unknown shape")?;
            let (i, j) = (shape.index(a)?, shape.index(b)?);
            if op != "difference"
                || shape.types[i] != Type::Int
                || shape.types[j] != Type::Int
                || shape.index(c).is_ok()
                || shape.laws.iter().any(|l| l.0 == c)
            {
                return Err("invalid or conflicting law".into());
            }
            shape.laws.push((c.into(), i, j));
        }
        let shapes = shapes
            .into_iter()
            .map(|(k, s)| (k, Arc::new(s)))
            .collect::<Map<_, _>>();
        let mut groups = Map::new();
        for [name, s, keep, choose, key] in
            get(collections)?.rows(["collection", "structure", "keep", "choose", "key"])?
        {
            let shape = shapes.get(s).ok_or("unknown structure")?.clone();
            let key = shape.index(key)?;
            if !matches!(keep, "one" | "list" | "unique")
                || !matches!(choose, "occurrence" | "group" | "none")
            {
                return Err("unknown collection rule".into());
            }
            let c = Collection {
                shape,
                key,
                keep: keep.into(),
                choose: choose.into(),
            };
            if groups.insert(name, Arc::new(c)).is_some() {
                return Err("duplicate collection".into());
            }
        }
        let mut dicts = Map::new();
        for [codec, name, key, label] in get(labels)?.rows(["codec", "table", "key", "label"])? {
            let table = get(name)?;
            let (a, b) = (table.column(key)?, table.column(label)?);
            let mut d = Dict {
                from: Map::new(),
                to: Map::new(),
            };
            for row in &table.data {
                let (k, v) = (row[a].as_bytes(), row[b].as_bytes());
                if d.from.insert(v.to_vec(), k.to_vec()).is_some()
                    || d.to.insert(k.to_vec(), v.to_vec()).is_some()
                {
                    return Err(format!(
                        "ambiguous scalar {codec}, include a disambiguating key"
                    ));
                }
            }
            if Atom::from_name(codec).is_ok() || dicts.insert(codec, Arc::new(d)).is_some() {
                return Err("duplicate codec".into());
            }
        }
        let compile = |name| -> Result<Map<String, Arc<Plan>>> {
            let mut plans = Map::new();
            for [form, group, frame, pattern] in
                get(name)?.rows(["form", "collection", "frame", "pattern"])?
            {
                let collection = groups.get(group).ok_or("unknown collection")?.clone();
                let shape = &collection.shape;
                let frame = match frame {
                    "document" if collection.keep == "one" => Frame::Document,
                    "lines" => Frame::Lines,
                    "csv" => Frame::Csv,
                    "packed" => Frame::Packed,
                    "paragraphs" => Frame::Paragraphs,
                    k => {
                        let rows = get(k)?
                            .rows(["rule", "match", "part"])?
                            .into_iter()
                            .map(|r| r.map(String::from).to_vec())
                            .collect::<Vec<_>>();
                        Frame::Tokens(Box::new(Lexer::compile(&rows)?), shape.index("part")?)
                    }
                };
                let plan = Plan::compile(collection, frame, pattern, &dicts)?;
                if plans.insert(form.into(), Arc::new(plan)).is_some() {
                    return Err("duplicate form".into());
                }
            }
            Ok(plans)
        };
        let read = compile(reader)?;
        let write = if writer == reader {
            read.clone()
        } else {
            compile(writer)?
        };
        Ok(Self { read, write })
    }
}

impl Plan {
    fn compile(
        collection: Arc<Collection>,
        frame: Frame,
        pattern: &str,
        dicts: &Map<&str, Arc<Dict>>,
    ) -> Result<Self> {
        let shape = &collection.shape;
        let mut covered = vec![false; shape.roles.len()];
        if let Frame::Tokens(_, part) = frame {
            covered[part] = true;
        }
        // A canonical WD1 table has an explicit header, one line per field.
        let header = if matches!(frame, Frame::Paragraphs) {
            let slots = fields(pattern)?;
            if !slots
                .iter()
                .map(|s| s.1)
                .eq(shape.roles.iter().map(String::as_str))
            {
                return Err("table layout must name every field once, in order".into());
            }
            format!("{pattern}\n\n").into_bytes()
        } else {
            vec![]
        };
        let pattern = if matches!(frame, Frame::Document) {
            pattern.replace('｜', "\n\n")
        } else if matches!(frame, Frame::Paragraphs) {
            pattern.replace('｜', "\n")
        } else {
            pattern.to_owned()
        };
        let mut rest = pattern.as_str();
        let before = rest[..rest.find('{').ok_or("layout without fields")?]
            .as_bytes()
            .to_vec();
        if before.contains(&b'}') {
            return Err("stray closer".into());
        }
        rest = &rest[before.len()..];
        let mut fields = vec![];
        while !rest.is_empty() {
            let end = rest.find('}').ok_or("unfinished layout")? + 1;
            let (codec, role) = slot(&rest[..end])?;
            rest = &rest[end..];
            let n = rest.find('{').unwrap_or(rest.len());
            let after = rest.as_bytes()[..n].to_vec();
            rest = &rest[n..];
            if after.contains(&b'}') {
                return Err("stray closer".into());
            }
            let dict = dicts.get(codec).cloned();
            let atom = if dict.is_some() {
                Atom::Text
            } else {
                Atom::from_name(codec)?
            };
            let (bind, ty) = if let Ok(i) = shape.index(role) {
                covered[i] = true;
                (Bind::Field(i), shape.types[i])
            } else {
                let (_, a, b) = shape
                    .laws
                    .iter()
                    .find(|l| l.0 == role)
                    .ok_or_else(|| format!("unbound {role}"))?;
                (Bind::Diff(*a, *b), Type::Int)
            };
            if !match ty {
                Type::Int => atom.numeric() || atom == Atom::Csv,
                Type::Text => matches!(atom, Atom::Text | Atom::Utf8le | Atom::Csv),
                Type::Bytes => matches!(atom, Atom::Bytesle | Atom::Raw),
            } {
                return Err(format!("incompatible field {role}"));
            }
            match frame {
                Frame::Csv
                    if atom != Atom::Csv
                        || !before.is_empty()
                        || after
                            != if rest.is_empty() {
                                b"".as_slice()
                            } else {
                                b","
                            } =>
                {
                    return Err("expected comma-separated csv slots".into())
                }
                Frame::Packed if atom.delimited() => {
                    return Err("packed slot must be self-delimiting".into())
                }
                Frame::Lines | Frame::Document | Frame::Paragraphs
                    if !matches!(atom, Atom::Text | Atom::Decimal) =>
                {
                    return Err("expected line-safe atom".into())
                }
                _ => {}
            }
            if atom.delimited() && after.is_empty() && !rest.is_empty() {
                return Err("adjacent variable-width slots".into());
            }
            fields.push(Field {
                atom,
                dict,
                bind,
                after,
            });
        }
        if covered.contains(&false) {
            return Err("lossy layout: missing field".into());
        }
        if let Frame::Tokens(_, part) = frame {
            if fields.len() != 1
                || !before.is_empty()
                || !fields[0].after.is_empty()
                || fields[0].atom != Atom::Raw
                || shape.types[part] != Type::Text
            {
                return Err("lexical layout expects a tag and raw payload".into());
            }
        }
        Ok(Self {
            collection,
            frame,
            header,
            before,
            fields,
        })
    }
}
