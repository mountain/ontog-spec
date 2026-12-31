//! Lexical candidates in a single line. An occurrence in a formula or a
//! literal field need not denote an executable slot. Resolution belongs to
//! the reader of that field.

/// Absolute, half-open byte ranges. The outer range includes delimiters.
/// A dependent name includes its selector. A call name omits parentheses.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Expression {
    pub start: usize,
    pub end: usize,
    pub form: &'static str,
    pub kind: &'static str,
    pub closed: bool,
    pub name: Option<(usize, usize)>,
    pub role: Option<(usize, usize)>,
}

struct Frame {
    index: usize,
    close: u8,
    separator: Option<usize>,
    nested_name: bool,
    substitution: bool,
    malformed: bool,
}

impl Frame {
    // Inspect only the edges of the name. Rescanning each nested substring
    // would make a line of unfinished opening braces quadratic.
    fn finish(self, line: &[u8], base: usize, until: usize, nested: bool, item: &mut Expression) {
        let mut begin = item.start - base + 1;
        let mut end = self.separator.unwrap_or(until);
        let name = &line[begin..end];
        let range = |lo, hi| (lo < hi).then_some((base + lo, base + hi));
        item.end = base + until + usize::from(item.closed);
        item.role = self.separator.and_then(|i| range(i + 1, until));
        item.kind = if self.malformed || name.is_empty() {
            "unknown"
        } else if self.substitution {
            "substitution"
        } else if self.nested_name {
            "dependent"
        } else if name.starts_with(b"(") {
            begin += 1;
            if name.ends_with(b")") {
                end -= 1;
                "call"
            } else if !item.closed && self.separator.is_none() {
                "call"
            } else {
                "unknown"
            }
        } else if matches!(name, b"_get" | b"_put") {
            "port"
        } else if item.form == "bytes" {
            if self.separator.is_some() {
                "port"
            } else {
                "asset"
            }
        } else if nested && self.separator.is_none() {
            "selector"
        } else {
            "slot"
        };
        item.name = range(begin, end);
    }
}

/// Append in source order, parent before children. The profile supplies
/// distinct single-byte punctuation. Recovery stops at the end of the line.
pub(crate) fn scan(
    line: &[u8],
    base: usize,
    pairs: &[(u8, u8, &'static str)],
    separator: u8,
    out: &mut Vec<Expression>,
) {
    let mut delimiters = [None; 256];
    for pair in pairs {
        delimiters[pair.0 as usize] = Some(pair);
        delimiters[pair.1 as usize] = Some(pair);
    }
    // Count outstanding openers by expected closer. A stray closer never
    // needs to search down the stack. Each frame is popped exactly once.
    let mut awaiting = [0usize; 256];
    let mut stack: Vec<Frame> = Vec::new();
    for (i, &byte) in line.iter().enumerate() {
        let Some(&(open, close, form)) = delimiters[byte as usize] else {
            if byte == separator {
                if let Some(frame) = stack.last_mut() {
                    if frame.separator.is_some() {
                        frame.malformed = true;
                    } else {
                        frame.separator = Some(i);
                    }
                }
            }
            continue;
        };
        if byte == open {
            if let Some(parent) = stack.last_mut() {
                parent.malformed |= parent.separator.is_some();
                parent.nested_name = true;
                parent.substitution |= line[i - 1] == b'_';
            }
            awaiting[close as usize] += 1;
            stack.push(Frame {
                index: out.len(),
                close,
                separator: None,
                nested_name: false,
                substitution: false,
                malformed: false,
            });
        } else if awaiting[byte as usize] != 0 {
            // Recover an unfinished inner expression before the matching
            // outer delimiter, e.g. the inner slot in "[{name]".
            while let Some(frame) = stack.pop() {
                awaiting[frame.close as usize] -= 1;
                let item = &mut out[frame.index];
                item.closed = frame.close == byte;
                frame.finish(line, base, i, !stack.is_empty(), item);
                if item.closed {
                    break;
                }
            }
            continue;
        }
        out.push(Expression {
            start: base + i,
            end: base + i + 1,
            form,
            kind: "unmatched",
            closed: false,
            name: None,
            role: None,
        });
    }
    while let Some(frame) = stack.pop() {
        let item = &mut out[frame.index];
        frame.finish(line, base, line.len(), !stack.is_empty(), item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAIRS: &[(u8, u8, &str)] = &[(b'{', b'}', "text"), (b'[', b']', "bytes")];

    fn candidates(s: &str) -> Vec<Expression> {
        let mut out = vec![];
        scan(s.as_bytes(), 0, PAIRS, b':', &mut out);
        out
    }

    #[test]
    fn unicode_and_offsets() {
        let s = "在{词项:变量}。";
        let mut out = vec![];
        scan(s.as_bytes(), 7, PAIRS, b':', &mut out);
        assert_eq!(
            out,
            [Expression {
                start: 10,
                end: 25,
                form: "text",
                kind: "slot",
                closed: true,
                name: Some((11, 17)),
                role: Some((18, 24)),
            }]
        );
        scan(b"{p}", 40, PAIRS, b':', &mut out);
        assert_eq!(out[1].name, Some((41, 42)));
        assert_eq!(out[1].kind, "slot");
    }

    #[test]
    fn delimiters_and_separators_remain_local() {
        let s = "{{{province:p}-city:c}-district:d}{{p}-city:c}{program-minus_{max}_{min}}";
        let out = candidates(s);
        let part = |x: Option<(usize, usize)>| x.map(|(lo, hi)| &s[lo..hi]);
        let fields: Vec<_> = out
            .iter()
            .map(|e| (e.kind, part(e.name).unwrap(), part(e.role)))
            .collect();
        assert_eq!(
            fields,
            [
                ("dependent", "{{province:p}-city:c}-district", Some("d")),
                ("dependent", "{province:p}-city", Some("c")),
                ("slot", "province", Some("p")),
                ("dependent", "{p}-city", Some("c")),
                ("selector", "p", None),
                ("substitution", "program-minus_{max}_{min}", None),
                ("selector", "max", None),
                ("selector", "min", None),
            ]
        );
        assert!(out.iter().all(|e| e.closed));
    }

    #[test]
    fn calls_assets_and_ports() {
        let line = "{(weather.ontog):w}[(geometry.ontog):q][asset]{_get:stdin}[_put:stdout]";
        let out = candidates(line);
        let fields: Vec<_> = out
            .iter()
            .map(|e| {
                let (lo, hi) = e.name.unwrap();
                (e.form, e.kind, &line[lo..hi])
            })
            .collect();
        assert_eq!(
            fields,
            [
                ("text", "call", "weather.ontog"),
                ("bytes", "call", "geometry.ontog"),
                ("bytes", "asset", "asset"),
                ("text", "port", "_get"),
                ("bytes", "port", "_put"),
            ]
        );
        assert_eq!(out[0].role, Some((17, 18)));
    }

    #[test]
    fn edits_and_unknown_forms_survive() {
        let out = candidates("}[]{x:y:z}[{a]{(weather");
        let kinds: Vec<_> = out.iter().map(|e| (e.kind, e.closed)).collect();
        assert_eq!(
            kinds,
            [
                ("unmatched", false),
                ("unknown", true),
                ("unknown", true),
                ("dependent", true),
                ("selector", false),
                ("call", false),
            ]
        );
        assert_eq!((out[0].start, out[0].end), (0, 1));
        assert_eq!(out[4].end + 1, out[3].end);
        assert_eq!(out[5].name, Some((16, 23)));
        for s in [
            "{",
            "{}",
            "{:",
            "{city:",
            "{(a.ontog):",
            "[(geo",
            "{{p}-city:c",
        ] {
            let parsed = candidates(s);
            assert_eq!(parsed[0].end, s.len());
            assert!(parsed.iter().all(|e| e.start < e.end && e.end <= s.len()));
        }
    }

    #[test]
    fn profile_replaces_delimiters() {
        let mut out = vec![];
        scan(b"{a:b}<x=y>", 0, &[(b'<', b'>', "custom")], b'=', &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].form, "custom");
        assert_eq!(out[0].role, Some((8, 9)));
    }

    #[test]
    fn deeply_unfinished_lines_need_no_recursive_walk() {
        let n = 50_000;
        let out = candidates(&("{".repeat(n) + &"]".repeat(n)));
        assert_eq!(out.len(), 2 * n);
        assert_eq!(out[0].end, 2 * n);
        assert_eq!(out[n - 1].end, 2 * n);
        assert!(out[n..].iter().all(|e| e.kind == "unmatched"));
    }
}
