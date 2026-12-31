//! S0 is an editor reader. The only input to parse is a byte slice.
//! Neither the interpreter nor a workspace, RNG or I/O provider is linked.
mod archive;
mod expr;
mod profile;
pub use expr::Expression;
use profile::{Action, Event, Reading, Result};
pub use profile::{Profile, DEFAULT};
use std::collections::HashMap;

pub type Span = (usize, usize);
pub(crate) const PARTS: [&str; 6] = ["text", "space", "line", "mark", "comment", "bom"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub start: usize,
    // A dictionary entry itself occupies at least one pointer. Three
    // low bits are available because an entry Box<[u8]> is two words.
    tagged: usize,
}
impl Piece {
    pub fn key(&self) -> usize {
        self.tagged >> 3
    }
    fn class(&self) -> usize {
        self.tagged & 7
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Definition {
    pub start: usize,
    pub end: usize,
    pub name: Span,
    pub kind: Span,
    pub closed: bool,
    pub header: Option<Span>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub definition: usize,
    pub first_field: usize,
    pub fields: usize,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Reference {
    pub kind: &'static str,
    pub range: Span,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub kind: &'static str,
    pub range: Span,
}
/// Byte ownership resides solely in the dictionary. All ranges are half-open.
/// No source text, file descriptor, parsed program or file path is retained.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Document {
    pub(crate) size: usize,
    pub(crate) words: Vec<Box<[u8]>>,
    pub(crate) pieces: Vec<Piece>,
    pub definitions: Vec<Definition>,
    pub records: Vec<Record>,
    pub fields: Vec<Span>,
    pub comments: Vec<Span>,
    pub references: Vec<Reference>,
    pub expressions: Vec<Expression>,
    pub findings: Vec<Finding>,
}
impl Document {
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }
    pub fn bytes(&self) -> usize {
        self.size
    }
    pub fn spelling(&self, p: &Piece) -> &[u8] {
        &self.words[p.key()]
    }
    pub fn kind(&self, p: &Piece) -> &'static str {
        PARTS[p.class()]
    }
    pub fn variables(&self) -> impl Iterator<Item = (usize, Span, &'static str)> + '_ {
        self.expressions.iter().enumerate().filter_map(|(i, e)| {
            if e.kind == "selector" {
                e.name.map(|s| (i, s, "selector"))
            } else {
                e.role.map(|s| (i, s, "role"))
            }
        })
    }
    /// Recover an editor region without any source look-up.
    pub fn slice(&self, (lo, hi): Span) -> Option<Vec<u8>> {
        if lo > hi || hi > self.size {
            return None;
        }
        let i = self
            .pieces
            .partition_point(|p| p.start <= lo)
            .saturating_sub(1);
        let mut result = Vec::with_capacity(hi - lo);
        for p in &self.pieces[i..] {
            if p.start >= hi {
                break;
            }
            let v = self.spelling(p);
            result.extend_from_slice(&v[lo.saturating_sub(p.start)..(hi - p.start).min(v.len())]);
        }
        Some(result)
    }
    fn finding(&mut self, kind: &'static str, range: Span) {
        self.findings.push(Finding { kind, range })
    }
}

struct Reader<'a> {
    p: &'a Profile,
    input: &'a [u8],
    dict: HashMap<&'a [u8], usize>,
    doc: Document,
    state: usize,
    current: Option<usize>,
    margin: &'a [u8],
    columns: Vec<Reading>,
    width: Option<usize>,
    active: Option<usize>,
}
fn horizontal(b: u8) -> bool {
    matches!(b, b' ' | b'\t')
}
fn bounds(line: &[u8]) -> (usize, usize) {
    let l = line
        .iter()
        .position(|&b| !horizontal(b))
        .unwrap_or(line.len());
    let r = line
        .iter()
        .rposition(|&b| !horizontal(b))
        .map_or(l, |n| n + 1);
    (l, r)
}
fn declaration(s: &[u8]) -> Option<(usize, usize)> {
    let name = s.strip_suffix(b"{")?;
    if !name.last().copied().is_some_and(horizontal) {
        return None;
    }
    let end = bounds(name).1;
    let dot = name[..end].iter().position(|&b| b == b'.')?;
    (dot != 0 && dot + 1 < end && !name[..end].iter().copied().any(horizontal))
        .then_some((dot, end))
}
impl Profile {
    pub fn parse(&self, input: &[u8]) -> Document {
        let mut r = Reader {
            p: self,
            input,
            dict: HashMap::new(),
            doc: Document {
                size: input.len(),
                ..Default::default()
            },
            state: self.start,
            current: None,
            margin: &[],
            columns: vec![],
            width: None,
            active: None,
        };
        let mut offset = 0;
        if input.starts_with(b"\xef\xbb\xbf") {
            r.push(0, 3, 5);
            offset = 3;
        }
        for line in input[offset..].split_inclusive(|&b| b == b'\n') {
            let end = offset + line.len();
            let stop = end
                - if line.ends_with(b"\r\n") {
                    2
                } else {
                    usize::from(line.ends_with(b"\n"))
                };
            r.read(offset, stop);
            if end != stop {
                r.push(stop, end, 2)
            }
            offset = end;
        }
        r.finish_record();
        if let Some(id) = r.current {
            let start = r.doc.definitions[id].start;
            r.doc.finding("open-definition", (start, input.len()));
        }
        r.doc
    }
    pub fn render(&self, doc: &Document) -> Result<Vec<u8>> {
        let mut buf = Vec::with_capacity(doc.size);
        for piece in &doc.pieces {
            self.print[piece.class()].write(doc.spelling(piece), &mut buf, usize::MAX)?;
        }
        Ok(buf)
    }
}
impl<'a> Reader<'a> {
    fn push(&mut self, start: usize, end: usize, kind: usize) {
        let bytes = &self.input[start..end];
        let spelling = *self.dict.entry(bytes).or_insert_with(|| {
            let id = self.doc.words.len();
            self.doc.words.push(bytes.into());
            id
        });
        self.doc.pieces.push(Piece {
            start,
            tagged: (spelling << 3) | kind,
        });
    }
    fn tokenize(&mut self, lo: usize, hi: usize, note: bool) {
        let mut i = lo;
        let classify = |i: usize| {
            let b = self.input[i];
            if b.is_ascii_whitespace() {
                return (1, 1);
            }
            // Non-ASCII White_Space characters in UTF-8 take two or three
            // bytes. A malformed continuation remains ordinary source data.
            if matches!(b, 0xc2 | 0xe1 | 0xe2 | 0xe3) {
                let len = if b == 0xc2 { 2 } else { 3 };
                if hi - i >= len
                    && std::str::from_utf8(&self.input[i..i + len])
                        .is_ok_and(|s| s.trim().is_empty())
                {
                    return (1, len);
                }
            }
            if note {
                return (4, 1);
            }
            if matches!(b, b'{' | b'}' | b'[' | b']' | b'(' | b')' | b':') {
                (3, 1)
            } else {
                (0, 1)
            }
        };
        while i < hi {
            let (k, len) = classify(i);
            let start = i;
            i += len;
            if k != 3 {
                while i < hi {
                    let (class, n) = classify(i);
                    if class != k {
                        break;
                    }
                    i += n;
                }
            }
            self.push(start, i, k);
        }
    }
    fn finish_record(&mut self) {
        if let Some(i) = self.active.take() {
            let record = &self.doc.records[i];
            if let Some(n) = self.width {
                if n != record.fields {
                    self.doc.finding(
                        if record.fields < n {
                            "short-record"
                        } else {
                            "extra-field"
                        },
                        (
                            self.doc.fields[record.first_field].0,
                            self.doc.fields[record.first_field + record.fields - 1].1,
                        ),
                    )
                }
            }
        }
    }
    fn expressions(&mut self, start: usize, end: usize) {
        let first = self.doc.expressions.len();
        expr::scan(
            &self.input[start..end],
            start,
            &self.p.pairs,
            self.p.role,
            &mut self.doc.expressions,
        );
        for i in first..self.doc.expressions.len() {
            let e = &self.doc.expressions[i];
            if let Some(range) = e.name {
                self.doc.references.push(Reference {
                    kind: e.kind,
                    range,
                });
            }
            if !e.closed || e.kind == "unknown" {
                self.doc.findings.push(Finding {
                    kind: if e.kind == "unmatched" {
                        "stray-closer"
                    } else if !e.closed {
                        "open-expression"
                    } else {
                        "unknown-expression"
                    },
                    range: (e.start, e.end),
                })
            }
            // A missing binding and a missing closer are separate edits.
            let until = e.end - usize::from(e.closed);
            if until > e.start + 1 && e.role.is_none() && self.input[until - 1] == self.p.role {
                self.doc.findings.push(Finding {
                    kind: "missing-role",
                    range: (until, until),
                })
            }
        }
    }
    fn header(&mut self, id: usize, a: usize, b: usize) {
        self.doc.definitions[id].header = Some((a, b));
        self.expressions(a, b);
        self.columns.clear();
        self.width = None;
        let Some(&(open, close, _)) = self.p.pairs.iter().find(|x| x.2 == "text") else {
            return;
        };
        let Ok(s) = std::str::from_utf8(&self.input[a..b]) else {
            return;
        };
        for field in s.split(&self.p.divider) {
            let Some(inner) = field
                .strip_prefix(open as char)
                .and_then(|t| t.strip_suffix(close as char))
            else {
                return;
            };
            let Some((ty, role)) = inner.split_once(self.p.role as char) else {
                return;
            };
            if ty.is_empty() || role.is_empty() || inner.contains([open as char, close as char]) {
                return;
            }
            self.columns
                .push(*self.p.columns.get(ty).unwrap_or(&self.p.columns["any"]));
        }
        self.width = Some(self.columns.len());
    }
    fn field(&mut self, id: usize, a: usize, b: usize, raw: Span) {
        let i = *self.active.get_or_insert_with(|| {
            let i = self.doc.records.len();
            self.doc.records.push(Record {
                definition: id,
                first_field: self.doc.fields.len(),
                fields: 0,
            });
            i
        });
        let rec = &mut self.doc.records[i];
        let col = rec.fields;
        rec.fields += 1;
        self.doc.fields.push(raw);
        let mode = self
            .width
            .and_then(|_| self.columns.get(col))
            .copied()
            .unwrap_or(Reading::Expression);
        match mode {
            Reading::Literal => {}
            // A line containing only an indented or escaped block terminator
            // can be a mathematical constant, not a template closer.
            Reading::Expression
                if self.input[a..b]
                    .iter()
                    .skip_while(|&&c| c == b'\\')
                    .copied()
                    .eq([b'}']) => {}
            Reading::Expression => self.expressions(a, b),
            Reading::Reference => self.doc.references.push(Reference {
                kind: "relation",
                range: (a, b),
            }),
        }
    }
    fn read(&mut self, lo: usize, hi: usize) {
        let line = &self.input[lo..hi];
        let (l, r) = bounds(line);
        let a = lo + l;
        let b = lo + r;
        let text = &line[l..r];
        let open = declaration(text);
        let event =
            if text.is_empty() || std::str::from_utf8(text).is_ok_and(|s| s.trim().is_empty()) {
                Event::Blank
            } else if line[l] == self.p.comment && line.get(l + 1).is_some_and(|&c| horizontal(c)) {
                Event::Comment
            } else if open.is_some() {
                Event::Open
            } else if text == b"}" && &line[..l] == self.margin {
                Event::Close
            } else if text.starts_with(b"{") && text.ends_with(b".ontog}") {
                Event::Import
            } else {
                Event::Content
            };
        let (action, next) = self.p.steps[self.state][event as usize];
        self.state = next;
        self.tokenize(lo, hi, action == Action::Note);
        if let Err(err) = std::str::from_utf8(line) {
            let addr = lo + err.valid_up_to();
            self.doc
                .finding("non-utf8", (addr, err.error_len().map_or(hi, |n| addr + n)));
        }
        if !matches!(action, Action::Note | Action::Extend) {
            self.finish_record()
        }
        use Action::*;
        match (action, self.current) {
            (Skip, _) => {}
            (Note, _) => self.doc.comments.push((a, hi)),
            (Include, _) if event == Event::Import => self.doc.references.push(Reference {
                kind: "import",
                range: (a + 1, b - 1),
            }),
            (Enter, None) if open.is_some() => {
                let (dot, end) = open.unwrap();
                self.margin = &line[..l];
                self.width = None;
                self.columns.clear();
                self.current = Some(self.doc.definitions.len());
                self.doc.definitions.push(Definition {
                    start: a,
                    end: self.input.len(),
                    name: (a, a + dot),
                    kind: (a + dot + 1, a + end),
                    closed: false,
                    header: None,
                });
            }
            (Leave, Some(id)) => {
                let d = &mut self.doc.definitions[id];
                d.closed = true;
                d.end = b;
                if d.header.is_none() {
                    self.doc.finding("missing-header", (a, a))
                }
                self.current = None;
                self.margin = &[];
            }
            (Header, Some(id)) => self.header(id, a, b),
            (Begin | Extend | MissingGap, Some(id)) => {
                if action == MissingGap {
                    self.doc.finding("missing-gap", (a, a))
                }
                self.field(id, a, b, (lo, hi))
            }
            _ => {
                let kind = if text.starts_with(b"{") && !text.ends_with(b"}") {
                    "open-import"
                } else {
                    "fragment"
                };
                self.doc.finding(kind, (a, b));
                self.expressions(a, b)
            }
        }
    }
}
