//! One schema, two orientations. Layouts bind roles and check repeated uses.
//! Only the profile loader uses S0. A data stream cannot install a new profile.
mod atom;
pub mod choose;
mod lex;
mod schema;
use atom::Atom;
use schema::{Bind, Collection, Frame, Plan, Shape, Type};
pub use schema::{Schema, DEFAULT};
use std::{borrow::Cow, collections::HashSet, sync::Arc};

pub type Result<T> = std::result::Result<T, String>;
type Bytes<'a> = Cow<'a, [u8]>;

/// A record's value is independent of its input spelling. Only exceptional
/// lexemes and boundaries, never a copy of the record, survive as annotations.
#[derive(Clone, Debug)]
pub struct Row<'a> {
    plan: &'a Plan,
    values: Vec<Option<Bytes<'a>>>,
    variants: Vec<(usize, &'a [u8])>,
    ending: &'a [u8],
}
impl PartialEq for Row<'_> {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (self.shape(), other.shape());
        a.name == b.name && a.roles == b.roles && a.types == b.types && self.values == other.values
    }
}
impl Eq for Row<'_> {}
impl<'a> Row<'a> {
    fn empty(plan: &'a Plan) -> Self {
        Self {
            plan,
            values: vec![None; plan.collection.shape.roles.len()],
            variants: vec![],
            ending: b"",
        }
    }
    fn reset(&mut self) {
        self.values.fill(None);
        self.variants.clear();
        self.ending = b"";
    }
    fn shape(&self) -> &Shape {
        &self.plan.collection.shape
    }
    fn at(&self, i: usize) -> Result<&[u8]> {
        self.values[i]
            .as_deref()
            .ok_or_else(|| format!("missing {}", self.shape().roles[i]))
    }
    pub fn get(&self, role: &str) -> Result<&[u8]> {
        self.at(self.shape().index(role)?)
    }
    pub fn variant_count(&self) -> usize {
        self.variants.len()
    }
    pub fn set(&mut self, role: &str, value: Vec<u8>) -> Result<()> {
        let i = self.shape().index(role)?;
        let v = normalize(self.shape().types[i], Cow::Owned(value))?;
        if self.values[i].as_deref() == Some(&*v) {
            return Ok(());
        }
        self.values[i] = Some(v);
        self.variants
            .retain(|(j, _)| match self.plan.fields[*j].bind {
                Bind::Field(k) => i != k,
                Bind::Diff(a, b) => i != a && i != b,
            });
        Ok(())
    }
    fn difference(&self, a: usize, b: usize) -> Result<Vec<u8>> {
        let high = number(self.at(a)?)?;
        let low = number(self.at(b)?)?;
        high.checked_sub(low)
            .map(|v| v.to_string().into_bytes())
            .ok_or("difference overflow".into())
    }
}
fn number(v: &[u8]) -> Result<i64> {
    std::str::from_utf8(v)
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or("invalid integer".into())
}
fn normalize(ty: Type, v: Bytes) -> Result<Bytes> {
    match ty {
        Type::Text => {
            std::str::from_utf8(&v).map_err(|_| "expected UTF-8")?;
        }
        Type::Int => {
            let n = number(&v)?;
            if v.starts_with(b"+") || v.starts_with(b"-0") || (v.len() > 1 && v.starts_with(b"0")) {
                return Ok(Cow::Owned(n.to_string().into_bytes()));
            }
        }
        Type::Bytes => {}
    }
    Ok(v)
}
fn take<'a>(rest: &mut &'a [u8], literal: &[u8]) -> Result<()> {
    *rest = rest.strip_prefix(literal).ok_or("literal mismatch")?;
    Ok(())
}

// Return one record, its terminator, and the untouched suffix. A newline
// within a quoted CSV cell is data. The surrounding parser checks quoting.
fn frame<'a>(mode: &Frame, input: &'a [u8]) -> Result<(&'a [u8], &'a [u8], &'a [u8])> {
    if matches!(mode, Frame::Document) {
        return Ok((input, &[], &[]));
    }
    let mut quoted = false;
    for (i, &c) in input.iter().enumerate() {
        if matches!(mode, Frame::Csv) && c == b'"' {
            quoted = !quoted;
        }
        if c != b'\n' || quoted {
            continue;
        }
        let mut stop = i + 1;
        let end = if matches!(mode, Frame::Paragraphs) {
            if input.get(i + 1) != Some(&b'\n') {
                continue;
            }
            stop += 1;
            i
        } else {
            i - usize::from(i > 0 && input[i - 1] == b'\r')
        };
        return Ok((&input[..end], &input[end..stop], &input[stop..]));
    }
    if quoted {
        return Err("unfinished quoted record".into());
    }
    Ok((input, &[], &[]))
}

#[derive(Default)]
struct Membership {
    count: usize,
    seen: HashSet<Vec<u8>>,
}
impl Membership {
    fn push(&mut self, c: &Collection, row: &Row) -> Result<()> {
        if !Arc::ptr_eq(&c.shape, &row.plan.collection.shape) {
            return Err("incompatible structure".into());
        }
        self.count += 1;
        match c.keep.as_str() {
            "one" if self.count > 1 => Err("expected a single record".into()),
            "unique" if !self.seen.insert(row.at(c.key)?.to_vec()) => Err("duplicate key".into()),
            _ => Ok(()),
        }
    }
    fn finish(&self, c: &Collection) -> Result<()> {
        if c.keep == "one" && self.count != 1 {
            Err("expected one record".into())
        } else {
            Ok(())
        }
    }
}
// Deliberately restrict the WD1 body to unescaped, non-comment fields.
fn plain_line(value: &[u8]) -> Result<()> {
    let t = std::str::from_utf8(value)
        .map_err(|_| "expected UTF-8")?
        .trim_start_matches([' ', '\t']);
    if t.trim().is_empty()
        || t.starts_with("# ")
        || t.starts_with("#\t")
        || (t.starts_with('\\') && t.trim_start_matches('\\').starts_with('#'))
    {
        Err("table requires an unescaped, non-comment field".into())
    } else {
        Ok(())
    }
}
impl Plan {
    fn bind<'a>(&'a self, input: &'a [u8], row: &mut Row<'a>) -> Result<usize> {
        let mut rest = input;
        let mut checks = vec![];
        take(&mut rest, &self.before)?;
        for (j, f) in self.fields.iter().enumerate() {
            let (mut val, n) = f.atom.read(rest, &f.after)?;
            let raw = &rest[..n];
            if f.atom == Atom::Text && raw.iter().any(|b| matches!(b, b'\n' | b'\r')) {
                return Err("unescaped newline".into());
            }
            if !self.header.is_empty() {
                plain_line(raw)?;
            }
            rest = &rest[n..];
            take(&mut rest, &f.after)?;
            if let Some(d) = &f.dict {
                val = Cow::Borrowed(d.from.get(val.as_ref()).ok_or("unknown label")?);
            }
            let ty = match f.bind {
                Bind::Field(i) => self.collection.shape.types[i],
                Bind::Diff(..) => Type::Int,
            };
            if f.atom == Atom::Csv {
                val = normalize(ty, val)?;
            }
            if (f.atom == Atom::Csv && raw.starts_with(b"\""))
                || (ty == Type::Int && matches!(f.atom, Atom::Csv | Atom::Decimal) && raw != &*val)
            {
                let mut encoded = vec![];
                f.atom.write(&val, &mut encoded)?;
                if raw != encoded {
                    row.variants.push((j, raw))
                }
            }
            match f.bind {
                Bind::Field(i) => {
                    if let Some(existing) = &row.values[i] {
                        if existing != &val {
                            return Err("inconsistent repeated role".into());
                        }
                    } else {
                        row.values[i] = Some(val)
                    }
                }
                Bind::Diff(a, b) => checks.push((a, b, val)),
            }
        }
        // Conditions may precede their inputs in a layout.
        for (a, b, given) in checks {
            if row.difference(a, b)?.as_slice() != given.as_ref() {
                return Err("inconsistent derived value".into());
            }
        }
        Ok(input.len() - rest.len())
    }

    fn visit<'a>(
        &'a self,
        input: &'a [u8],
        limit: usize,
        mut yield_row: impl FnMut(&Row<'a>) -> Result<()>,
    ) -> Result<usize> {
        if limit == 0 {
            return Ok(0);
        }
        let mut row = Row::empty(self);
        let mut m = Membership::default();
        if let Frame::Tokens(lexer, part) = &self.frame {
            // Plan::compile proves that these two fields cover the shape.
            // Both are borrowed and overwritten at each step, with no variants.
            let Bind::Field(payload) = self.fields[0].bind else {
                return Err("expected raw token".into());
            };
            let mut consumed = 0;
            for (tag, raw) in lexer.iter(input) {
                row.values[*part] = Some(Cow::Borrowed(tag.as_bytes()));
                row.values[payload] = Some(Cow::Borrowed(raw));
                m.push(&self.collection, &row)?;
                yield_row(&row)?;
                consumed += raw.len();
                if m.count >= limit {
                    return Ok(consumed);
                }
            }
            m.finish(&self.collection)?;
            return Ok(consumed);
        }
        let mut tail = input
            .strip_prefix(&*self.header)
            .ok_or("wrong table header")?;
        while !tail.is_empty() {
            row.reset();
            let before = tail.len();
            if matches!(self.frame, Frame::Packed) {
                let n = self.bind(tail, &mut row)?;
                tail = &tail[n..]
            } else {
                let (raw, end, next) = frame(&self.frame, tail)?;
                let n = self.bind(raw, &mut row)?;
                if n != raw.len() {
                    return Err("unexpected record suffix".into());
                }
                row.ending = end;
                tail = next;
            }
            if tail.len() >= before {
                return Err("reader made no progress".into());
            }
            m.push(&self.collection, &row)?;
            yield_row(&row)?;
            if m.count >= limit {
                return Ok(input.len() - tail.len());
            }
        }
        m.finish(&self.collection)?;
        Ok(input.len())
    }

    fn emit(&self, row: &Row, preserve: bool, out: &mut Vec<u8>) -> Result<()> {
        if !Arc::ptr_eq(&self.collection.shape, &row.plan.collection.shape) {
            return Err("incompatible structure".into());
        }
        let exact = preserve && std::ptr::eq(self, row.plan);
        let start = out.len();
        out.extend_from_slice(&self.before);
        for (j, f) in self.fields.iter().enumerate() {
            if let Some((_, spelling)) = row.variants.iter().find(|(id, _)| exact && *id == j) {
                out.extend_from_slice(spelling);
            } else {
                let computed;
                let mut value = match f.bind {
                    Bind::Field(i) => row.at(i)?,
                    Bind::Diff(a, b) => {
                        computed = row.difference(a, b)?;
                        &computed
                    }
                };
                if let Some(d) = &f.dict {
                    value = d.to.get(value).ok_or("unknown dictionary key")?;
                }
                if matches!(f.atom, Atom::Text | Atom::Decimal) {
                    if value.iter().any(|b| matches!(b, b'\n' | b'\r'))
                        || (!f.after.is_empty()
                            && value.windows(f.after.len()).any(|w| w == f.after))
                    {
                        return Err("unescaped separator".into());
                    }
                }
                if !self.header.is_empty() {
                    plain_line(value)?;
                }
                // Also catch a suffix of the value overlapping a periodic
                // separator, e.g. a field ending in ':' followed by '::'.
                if f.atom.delimited() && f.atom != Atom::Csv && f.after.len() > 1 {
                    for n in 1..=value.len().min(f.after.len() - 1) {
                        if value.ends_with(&f.after[..n])
                            && f.after[n..] == f.after[..f.after.len() - n]
                        {
                            return Err("overlapping separator".into());
                        }
                    }
                }
                f.atom.write(value, out)?;
            }
            out.extend_from_slice(&f.after);
        }
        if matches!(self.frame, Frame::Lines | Frame::Csv | Frame::Paragraphs) {
            if exact {
                out.extend_from_slice(row.ending);
            } else if matches!(self.frame, Frame::Paragraphs) {
                out.extend_from_slice(b"\n\n");
            } else {
                out.push(b'\n');
            }
        }
        if out.len() == start {
            return Err("empty unframed record".into());
        }
        Ok(())
    }
}

impl Schema {
    fn reader(&self, form: &str) -> Result<&Plan> {
        self.read
            .get(form)
            .map(AsRef::as_ref)
            .ok_or_else(|| format!("no reader {form}"))
    }
    fn writer(&self, form: &str) -> Result<&Plan> {
        self.write
            .get(form)
            .map(AsRef::as_ref)
            .ok_or_else(|| format!("no writer {form}"))
    }

    /// Stop at a record boundary without decoding, validating or drawing from the tail.
    pub fn visit<'a>(
        &'a self,
        form: &str,
        input: &'a [u8],
        limit: usize,
        consume: impl FnMut(&Row<'a>) -> Result<()>,
    ) -> Result<usize> {
        self.reader(form)?.visit(input, limit, consume)
    }
    pub fn read<'a>(&'a self, form: &str, input: &'a [u8]) -> Result<Vec<Row<'a>>> {
        let mut result = vec![];
        self.visit(form, input, usize::MAX, |row| {
            result.push(row.clone());
            Ok(())
        })?;
        Ok(result)
    }

    /// Build an object independently of any source representation.
    pub fn record<'a>(&'a self, form: &str, values: &[(&str, &[u8])]) -> Result<Row<'a>> {
        let plan = self.writer(form)?;
        let mut row = Row::empty(plan);
        for &(k, v) in values {
            if row.get(k).is_ok() {
                return Err("duplicate field".into());
            }
            row.set(k, v.to_vec())?;
        }
        if row.values.iter().any(Option::is_none) {
            return Err("incomplete record".into());
        }
        row.ending = if matches!(plan.frame, Frame::Paragraphs) {
            b"\n\n"
        } else {
            b"\n"
        };
        Ok(row)
    }

    /// Preserve exceptional spellings only for an unchanged field of the original layout.
    pub fn write(&self, form: &str, rows: &[Row], preserve: bool) -> Result<Vec<u8>> {
        let plan = self.writer(form)?;
        let mut out = plan.header.clone();
        let mut m = Membership::default();
        for (i, row) in rows.iter().enumerate() {
            m.push(&plan.collection, row)?;
            if preserve
                && std::ptr::eq(plan, row.plan)
                && row.ending.is_empty()
                && i + 1 != rows.len()
                && matches!(plan.frame, Frame::Csv | Frame::Lines | Frame::Paragraphs)
            {
                return Err("unterminated record moved before final position".into());
            }
            plan.emit(row, preserve, &mut out)?;
        }
        m.finish(&plan.collection)?;
        verify_tokens(plan, &out, |check| {
            for row in rows {
                check(row)?;
            }
            Ok(())
        })?;
        Ok(out)
    }

    /// Bound intermediate storage by one row, plus the output and any explicit key index.
    pub fn convert(
        &self,
        from: &str,
        to: &str,
        input: &[u8],
        limit: usize,
        preserve: bool,
    ) -> Result<Vec<u8>> {
        let (reader, writer) = (self.reader(from)?, self.writer(to)?);
        if !Arc::ptr_eq(&reader.collection.shape, &writer.collection.shape) {
            return Err("incompatible structure".into());
        }
        let mut m = Membership::default();
        let mut out = writer.header.clone();
        let consumed = reader.visit(input, limit, |row| {
            m.push(&writer.collection, row)?;
            writer.emit(row, preserve, &mut out)
        })?;
        m.finish(&writer.collection)?;
        // A complete pass through the very same lexical plan has already
        // witnessed every boundary. Even a prefix can change the final tag
        // (e.g. cutting "# " after '#'), so keep all other checks.
        if !std::ptr::eq(reader, writer) || consumed != input.len() {
            verify_tokens(writer, &out, |check| {
                reader.visit(input, limit, check).map(|_| ())
            })?;
        }
        Ok(out)
    }

    pub fn sample(
        &self,
        form: &str,
        rows: &[Row],
        draw: impl FnMut(usize) -> usize,
    ) -> Result<usize> {
        let c = &self.reader(form)?.collection;
        if rows.iter().any(|r| !Arc::ptr_eq(&r.plan.collection, c)) {
            return Err("unexpected sample population".into());
        }
        let keys = rows
            .iter()
            .map(|r| r.at(c.key))
            .collect::<Result<Vec<_>>>()?;
        choose::choose(&keys, &c.choose, draw)
    }
}

// Without this condition a malicious archive could merge adjacent pieces,
// split a UTF-8 character, or pretend the payload of a text token is a comment.
fn verify_tokens(
    plan: &Plan,
    bytes: &[u8],
    visit: impl FnOnce(&mut dyn FnMut(&Row) -> Result<()>) -> Result<()>,
) -> Result<()> {
    let Frame::Tokens(lexer, part) = &plan.frame else {
        return Ok(());
    };
    let Bind::Field(value) = plan.fields[0].bind else {
        return Err("expected raw token".into());
    };
    let mut tokens = lexer.iter(bytes);
    visit(&mut |r| {
        if tokens.next()
            != Some((
                std::str::from_utf8(r.at(*part)?).map_err(|_| "invalid token class")?,
                r.at(value)?,
            ))
        {
            return Err("noncanonical token stream".into());
        }
        Ok(())
    })?;
    if tokens.next().is_some() {
        return Err("missing tokens".into());
    }
    Ok(())
}
