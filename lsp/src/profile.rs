//! Closed bootstrap for literal field tables. It never resolves an import.
//! The source being edited is data, even when it looks like this profile.
use std::collections::{HashMap, HashSet};

pub(crate) type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy)]
pub(crate) struct Table<'a> {
    pub header: &'a str,
    body: &'a str,
}
pub(crate) type Tables<'a> = HashMap<&'a str, Table<'a>>;

// The bootstrap reads a small canonical subset of v0.0.2. The tolerant
// reader below is not needed in order to install its own transition table.
pub(crate) fn tables(mut s: &str) -> Result<Tables<'_>> {
    s = s.strip_prefix('\u{feff}').unwrap_or(s);
    let mut out = HashMap::new();
    while !s.is_empty() {
        let (head, tail) = s.split_once('\n').unwrap_or((s, ""));
        s = tail;
        let head = head.strip_suffix('\r').unwrap_or(head);
        if head.trim().is_empty() || head.trim_start().starts_with("# ") {
            continue;
        }
        let key = head
            .strip_suffix(" {")
            .ok_or("expected a table name followed by an opening brace")?;
        let (raw, tail) = s.split_once("\n}").ok_or("unterminated table")?;
        if !tail.is_empty() && !tail.starts_with('\n') && !tail.starts_with("\r\n") {
            return Err("junk after table".into());
        }
        let raw = raw.trim_start_matches('\n');
        let (header, body) = raw.split_once('\n').unwrap_or((raw, ""));
        if out
            .insert(
                key,
                Table {
                    header: header.trim(),
                    body,
                },
            )
            .is_some()
        {
            return Err(format!("duplicate table {key}"));
        }
        s = tail;
    }
    Ok(out)
}
pub(crate) fn get<'a>(t: &Tables<'a>, k: &str) -> Result<Table<'a>> {
    t.get(k)
        .copied()
        .ok_or_else(|| format!("missing relation {k}"))
}
impl<'a> Table<'a> {
    pub fn rows<const N: usize>(
        &self,
        keys: [&str; N],
        mut emit: impl FnMut([&'a str; N]) -> Result<()>,
    ) -> Result<()> {
        let mut indices = [0; N];
        let mut seen = [false; N];
        for (j, slot) in self.header.split('｜').enumerate() {
            let role = slot
                .strip_prefix('{')
                .and_then(|s| s.strip_suffix('}'))
                .and_then(|s| s.split_once(':'))
                .ok_or("bad header")?
                .1;
            let i = keys
                .iter()
                .position(|k| *k == role)
                .ok_or_else(|| format!("unexpected column {role}"))?;
            if seen[i] {
                return Err(format!("duplicate column {role}"));
            }
            indices[i] = j;
            seen[i] = true;
        }
        if seen.contains(&false) {
            return Err(format!("missing column in {}", self.header));
        }
        let mut row = [""; N];
        let mut len = 0;
        for raw in self.body.lines().chain([""]) {
            let s = raw.trim();
            if s.is_empty() {
                if len == 0 {
                    continue;
                }
                if len != N {
                    return Err("short record".into());
                }
                emit(std::array::from_fn(|i| row[indices[i]]))?;
                len = 0;
            } else if !s.starts_with("# ") && !s.starts_with("#\t") {
                if len >= N {
                    return Err("long record".into());
                }
                row[len] = s;
                len += 1;
            }
        }
        Ok(())
    }
    fn one<const N: usize>(&self, keys: [&str; N]) -> Result<[&'a str; N]> {
        let mut ans = None;
        self.rows(keys, |row| {
            if ans.replace(row).is_some() {
                return Err("expected one row".into());
            }
            Ok(())
        })?;
        ans.ok_or_else(|| "missing schema row".into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    Blank,
    Comment,
    Open,
    Close,
    Import,
    Content,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Skip,
    Note,
    Enter,
    Leave,
    Include,
    Header,
    Begin,
    Extend,
    MissingGap,
    Fragment,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reading {
    Expression,
    Reference,
    Literal,
}
#[derive(Debug, Clone)]
pub(crate) struct Print {
    pub before: Vec<u8>,
    pub value: bool,
    pub after: Vec<u8>,
}
impl Print {
    fn compile(s: &str) -> Result<Self> {
        let slot = "{text:value}";
        let (before, value, after) = match s.split_once(slot) {
            Some((a, b)) => (a, true, b),
            None => (s, false, ""),
        };
        if before.contains(['{', '}']) || after.contains(['{', '}']) {
            return Err("expected at most one value slot".into());
        }
        Ok(Self {
            before: before.into(),
            value,
            after: after.into(),
        })
    }
    pub fn write(&self, value: &[u8], out: &mut Vec<u8>, limit: usize) -> Result<()> {
        let need = self.before.len() + self.after.len() + if self.value { value.len() } else { 0 };
        if need > limit.saturating_sub(out.len()) {
            return Err("rendering exceeds output budget".into());
        }
        out.try_reserve(need)
            .map_err(|_| "cannot allocate output")?;
        out.extend_from_slice(&self.before);
        if self.value {
            out.extend_from_slice(value)
        }
        out.extend_from_slice(&self.after);
        Ok(())
    }
}

#[derive(Debug)]
pub struct Profile {
    pub(crate) steps: Vec<[(Action, usize); 6]>,
    pub(crate) start: usize,
    pub(crate) comment: u8,
    pub(crate) role: u8,
    pub(crate) divider: String,
    pub(crate) pairs: Vec<(u8, u8, &'static str)>,
    pub(crate) columns: HashMap<String, Reading>,
    pub(crate) print: Vec<Print>,
    pub(crate) stream: String,
    pub(crate) dictionary: String,
}
pub const DEFAULT: &str = include_str!("../profile/source.ontog");
impl Profile {
    pub fn builtin() -> Result<Self> {
        Self::load(DEFAULT)
    }
    pub fn load(source: &str) -> Result<Self> {
        let t = tables(source)?;
        let mut catalog = HashMap::new();
        get(&t, "schemata.relation")?.rows(["use", "schema"], |[op, k]| {
            if catalog.insert(op, k).is_some() {
                return Err(format!("duplicate operation {op}"));
            }
            Ok(())
        })?;
        let schema = |name| get(&t, catalog.get(name).ok_or("missing schema")?);
        let [start, steps, pairs, columns, comment, role, divider] = schema("read")?.one([
            "start", "steps", "pairs", "columns", "comment", "role", "divider",
        ])?;
        let [stream, dictionary, layout] =
            schema("render")?.one(["stream", "dictionary", "layout"])?;
        let single = |s: &str| match s.as_bytes() {
            [b] if b.is_ascii_graphic() => Ok(*b),
            _ => Err("expected one ASCII marker"),
        };
        let mut rules = Vec::new();
        let mut states = vec![start];
        let events = ["blank", "comment", "open", "close", "import", "content"];
        get(&t, steps)?.rows(["from", "on", "apply", "to"], |[from, on, apply, to]| {
            if from != "any" && !states.contains(&from) {
                states.push(from)
            }
            if on != "any" && !events.contains(&on) {
                return Err(format!("unknown event {on}"));
            }
            use Action::*;
            let a = match apply {
                "skip" => Skip,
                "note" => Note,
                "enter" => Enter,
                "leave" => Leave,
                "include" => Include,
                "header" => Header,
                "begin" => Begin,
                "extend" => Extend,
                "missing-gap" => MissingGap,
                "fragment" => Fragment,
                _ => return Err(format!("unknown line operation {apply}")),
            };
            rules.push((from, on, a, to));
            Ok(())
        })?;
        let mut program = vec![[(Action::Skip, 0); 6]; states.len()];
        for (i, state) in states.iter().enumerate() {
            for (j, e) in events.iter().enumerate() {
                let (_, _, a, to) = rules
                    .iter()
                    .find(|(f, on, _, _)| (*f == "any" || f == state) && (*on == "any" || on == e))
                    .ok_or_else(|| format!("no transition for {state}/{e}"))?;
                let n = if *to == "same" {
                    i
                } else {
                    states
                        .iter()
                        .position(|k| k == to)
                        .ok_or_else(|| format!("unknown state {to}"))?
                };
                program[i][j] = (*a, n);
            }
        }
        let mut delimiters = Vec::new();
        let mut used = HashSet::new();
        get(&t, pairs)?.rows(["form", "open", "close"], |[form, l, r]| {
            let form = match form {
                "text" => "text",
                "bytes" => "bytes",
                _ => return Err("unknown delimiter form".into()),
            };
            let mut byte = |s: &str| {
                s.parse::<u8>()
                    .ok()
                    .filter(|v| v.is_ascii_graphic() && used.insert(*v))
                    .ok_or("bad or repeated delimiter")
            };
            delimiters.push((byte(l)?, byte(r)?, form));
            Ok(())
        })?;
        let mut readings = HashMap::new();
        get(&t, columns)?.rows(["column", "as"], |[col, as_]| {
            let v = match as_ {
                "expression" => Reading::Expression,
                "reference" => Reading::Reference,
                "literal" => Reading::Literal,
                _ => return Err("unknown column reading".into()),
            };
            if readings.insert(col.to_owned(), v).is_some() {
                return Err(format!("duplicate column reading for {col}"));
            }
            Ok(())
        })?;
        if !readings.contains_key("any") {
            return Err("missing fallback column reading".into());
        }
        let mut patterns = Vec::new();
        get(&t, layout)?.rows(["part", "render"], |[part, render]| {
            patterns.push((part, Print::compile(render)?));
            Ok(())
        })?;
        let print = crate::PARTS
            .iter()
            .map(|k| {
                patterns
                    .iter()
                    .find(|(p, _)| *p == "any" || p == k)
                    .map(|(_, v)| v.clone())
                    .ok_or_else(|| format!("missing printer for {k}"))
            })
            .collect::<Result<_>>()?;
        if ![stream, dictionary].iter().all(|n| {
            n.strip_suffix(".relation").is_some_and(|v| {
                !v.is_empty() && v.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            })
        }) || stream == dictionary
            || [stream, dictionary]
                .iter()
                .any(|n| crate::archive::RESERVED.contains(n))
        {
            return Err("expected two distinct, unused relation names".into());
        }
        Ok(Self {
            steps: program,
            start: 0,
            comment: single(comment)?,
            role: single(role)?,
            divider: divider.into(),
            pairs: delimiters,
            columns: readings,
            print,
            stream: stream.into(),
            dictionary: dictionary.into(),
        })
    }
}
