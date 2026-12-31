//! One canonical .ontog module. Rows use WD1 field headers, not JSON or
//! embedded source files. Derived views have no authority over the printer.
use crate::{
    profile::{get, tables, Result},
    Document, Profile, Span, PARTS,
};
use std::fmt::Write;
pub(crate) const RESERVED: &[&str] = &[
    "document.relation",
    "definitions.relation",
    "headers.relation",
    "records.relation",
    "fields.relation",
    "references.relation",
    "expressions.relation",
    "variables.relation",
    "comments.relation",
    "incomplete.relation",
];
fn open(s: &mut String, name: &str, header: &str) {
    writeln!(s, "{name} {{\n    {header}").unwrap()
}
fn close(s: &mut String) {
    s.push_str("}\n\n")
}
macro_rules! row {($s:expr,$($x:expr),+)=>{{ $s.push('\n'); $(writeln!($s,"    {}",$x).unwrap();)+ }}}
// All line-breaking, whitespace-only and malformed spellings have a
// visible ASCII representation. Prefix '=' protects literal '#' and '}'.
fn encoded(s: &mut String, bytes: &[u8]) {
    if let Ok(t) = std::str::from_utf8(bytes) {
        if t.trim() == t && !t.chars().any(char::is_control) && t != "\u{feff}" {
            s.push('=');
            s.push_str(t);
            return;
        }
    }
    s.push('x');
    let hex = b"0123456789abcdef";
    for &b in bytes {
        s.push(hex[(b >> 4) as usize] as char);
        s.push(hex[(b & 15) as usize] as char)
    }
}
fn decode(value: &str) -> Result<Vec<u8>> {
    if let Some(v) = value.strip_prefix('=') {
        return Ok(v.as_bytes().to_vec());
    }
    let s = value.strip_prefix('x').ok_or("missing spelling tag")?;
    if s.len() % 2 != 0 {
        return Err("odd hex spelling".into());
    }
    let digit = |v: u8| {
        (v as char)
            .to_digit(16)
            .map(|n| n as u8)
            .ok_or("invalid hex digit")
    };
    s.as_bytes()
        .chunks_exact(2)
        .map(|v| Ok(digit(v[0])? * 16 + digit(v[1])?))
        .collect()
}
fn num(s: &str) -> Result<usize> {
    s.parse::<usize>()
        .map_err(|_| "bad unsigned integer".into())
}
fn label(doc: &Document, span: Span) -> String {
    // Deeply nested names may cover many child references. Never duplicate
    // their full substrings. The span remains authoritative for display.
    if span.1 - span.0 > 96 {
        return "range".into();
    }
    let mut s = String::new();
    encoded(&mut s, &doc.slice(span).unwrap());
    s
}
impl Profile {
    pub fn export(&self, doc: &Document) -> Result<String> {
        let mut s = String::new();
        open(
            &mut s,
            "document.relation",
            "{integer:bytes}｜{integer:pieces}｜{integer:spellings}",
        );
        row!(s, doc.size, doc.pieces.len(), doc.words.len());
        close(&mut s);
        open(&mut s, &self.dictionary, "{integer:key}｜{word:spelling}");
        for (i, word) in doc.words.iter().enumerate() {
            write!(s, "\n    {i}\n    ").unwrap();
            encoded(&mut s, word);
            s.push('\n')
        }
        close(&mut s);
        open(
            &mut s,
            &self.stream,
            "{byte:start}｜{kind:part}｜{integer:key}",
        );
        for piece in &doc.pieces {
            row!(s, piece.start, doc.kind(piece), piece.key())
        }
        close(&mut s);
        open(
            &mut s,
            "definitions.relation",
            "{integer:id}｜{word:instance}｜{word:kind}｜{byte:start}｜{byte:end}｜{bool:closed}",
        );
        for (i, d) in doc.definitions.iter().enumerate() {
            row!(
                s,
                i,
                label(doc, d.name),
                label(doc, d.kind),
                d.start,
                d.end,
                d.closed
            )
        }
        close(&mut s);
        open(
            &mut s,
            "headers.relation",
            "{integer:definition}｜{byte:start}｜{byte:end}",
        );
        for (i, d) in doc.definitions.iter().enumerate() {
            if let Some((a, b)) = d.header {
                row!(s, i, a, b)
            }
        }
        close(&mut s);
        open(
            &mut s,
            "records.relation",
            "{integer:id}｜{integer:definition}｜{integer:first}｜{integer:count}",
        );
        for (i, r) in doc.records.iter().enumerate() {
            row!(s, i, r.definition, r.first_field, r.fields)
        }
        close(&mut s);
        open(
            &mut s,
            "fields.relation",
            "{integer:id}｜{byte:start}｜{byte:end}",
        );
        for (i, (a, b)) in doc.fields.iter().enumerate() {
            row!(s, i, a, b)
        }
        close(&mut s);
        open(
            &mut s,
            "references.relation",
            "{kind:kind}｜{word:name}｜{byte:start}｜{byte:end}",
        );
        for r in &doc.references {
            row!(s, r.kind, label(doc, r.range), r.range.0, r.range.1)
        }
        close(&mut s);
        open(
            &mut s,
            "expressions.relation",
            "{integer:id}｜{form:form}｜{kind:kind}｜{byte:start}｜{byte:end}｜{bool:closed}",
        );
        for (i, e) in doc.expressions.iter().enumerate() {
            row!(s, i, e.form, e.kind, e.start, e.end, e.closed)
        }
        close(&mut s);
        open(
            &mut s,
            "variables.relation",
            "{integer:expression}｜{kind:use}｜{word:name}｜{byte:start}｜{byte:end}",
        );
        for (i, r, k) in doc.variables() {
            row!(s, i, k, label(doc, r), r.0, r.1)
        }
        close(&mut s);
        open(&mut s, "comments.relation", "{byte:start}｜{byte:end}");
        for (a, b) in &doc.comments {
            row!(s, a, b)
        }
        close(&mut s);
        open(
            &mut s,
            "incomplete.relation",
            "{kind:kind}｜{byte:start}｜{byte:end}",
        );
        for f in &doc.findings {
            row!(s, f.kind, f.range.0, f.range.1)
        }
        close(&mut s);
        Ok(s)
    }

    /// Reconstruct using ONLY three physical relations. Ignore editor
    /// annotations, which need to be recomputed after edits. A count never
    /// asks the allocator to reserve memory on the archive's authority.
    pub fn restore(&self, archive: &str) -> Result<Vec<u8>> {
        self.restore_limited(archive, usize::MAX)
    }

    /// Limit both the represented source and the actual projection. Hosts
    /// accepting external dictionaries must also bound the input separately.
    pub fn restore_limited(&self, archive: &str, max_bytes: usize) -> Result<Vec<u8>> {
        let all = tables(archive)?;
        let mut counts = None;
        get(&all, "document.relation")?.rows(["bytes", "pieces", "spellings"], |[b, p, w]| {
            if counts.replace((num(b)?, num(p)?, num(w)?)).is_some() {
                return Err("duplicate document".into());
            }
            Ok(())
        })?;
        let (bytes, pieces, words) = counts.ok_or("no document")?;
        if bytes > max_bytes {
            return Err("source exceeds output budget".into());
        }
        let mut dict = vec![];
        get(&all, &self.dictionary)?.rows(["key", "spelling"], |[k, v]| {
            let word = decode(v)?;
            if word.is_empty() || num(k)? != dict.len() {
                return Err("empty or misnumbered spelling".into());
            }
            dict.push(word);
            Ok(())
        })?;
        if dict.len() != words {
            return Err("wrong dictionary length".into());
        }
        let mut out = Vec::new();
        let (mut end, mut count) = (0usize, 0usize);
        get(&all, &self.stream)?.rows(["start", "part", "key"], |[offset, kind, id]| {
            if num(offset)? != end {
                return Err("overlapping, missing or reordered piece".into());
            }
            let key = num(id)?;
            let word = dict.get(key).ok_or("unknown spelling")?;
            let k = PARTS
                .iter()
                .position(|x| *x == kind)
                .ok_or("unknown part")?;
            end = end
                .checked_add(word.len())
                .filter(|v| *v <= bytes)
                .ok_or("piece outside document")?;
            count += 1;
            self.print[k].write(word, &mut out, max_bytes)?;
            Ok(())
        })?;
        if end != bytes || count != pieces {
            return Err("incomplete piece stream".into());
        }
        Ok(out)
    }
}
