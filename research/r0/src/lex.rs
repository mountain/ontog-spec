//! A borrowing framer for lexical streams. Its six rules are independent
//! of any parser or interpretation of the input. Lookahead is bounded.
#[derive(Debug, Clone)]
pub struct Lexer {
    signature: Vec<u8>,
    pre_eol: Option<u8>,
    eol: u8,
    unicode: bool,
    marker: u8,
    separate: [bool; 256],
    labels: [String; 6],
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Signature,
    Line,
    Space,
    Comment,
    Mark,
    Other,
}

fn octets(s: &str) -> Result<Vec<u8>, String> {
    s.split_ascii_whitespace()
        .map(|n| n.parse::<u8>().map_err(|_| format!("invalid byte {n}")))
        .collect()
}

impl Lexer {
    /// Each row is a rule, a pattern and the emitted part name.
    pub fn compile(rows: &[Vec<String>]) -> Result<Self, String> {
        let rules = [
            "signature",
            "line",
            "whitespace",
            "comment",
            "separate",
            "otherwise",
        ];
        if rows.len() != rules.len()
            || rows
                .iter()
                .any(|row| row.len() != 3 || row.iter().any(String::is_empty))
        {
            return Err("expected six triples of lexical rules".into());
        }
        // Exact cardinality plus coverage also rejects duplicates and unknown rules.
        let mut labels = [const { String::new() }; 6];
        let mut patterns = [""; 6];
        for (i, rule) in rules.iter().enumerate() {
            let row = rows
                .iter()
                .find(|r| r[0] == *rule)
                .ok_or_else(|| format!("missing lexical rule {rule}"))?;
            patterns[i] = &row[1];
            labels[i] = row[2].clone();
        }
        let [prefix, ending, spaces, comment, marks, fallback] = patterns;
        let signature = octets(prefix)?;
        let line = octets(ending)?;
        if signature.is_empty()
            || signature.len() > 8
            || !(1..=2).contains(&line.len())
            || !line.is_ascii()
            || !matches!(spaces, "ascii" | "unicode")
            || fallback != "any"
        {
            return Err("invalid signature, line, whitespace or fallback rule".into());
        }
        if comment.len() != 1
            || !comment.as_bytes()[0].is_ascii_graphic()
            || !marks.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err("expected a printable ASCII comment marker and punctuation".into());
        }
        let mut separate = [false; 256];
        for b in marks.bytes() {
            separate[b as usize] = true;
        }
        Ok(Self {
            signature,
            pre_eol: (line.len() == 2).then_some(line[0]),
            eol: line[line.len() - 1],
            unicode: spaces == "unicode",
            marker: comment.as_bytes()[0],
            separate,
            labels,
        })
    }

    #[inline]
    fn unit(&self, s: &[u8], note: bool) -> (Part, usize) {
        let b = s[0];
        if self.pre_eol == Some(b) && s.get(1) == Some(&self.eol) {
            return (Part::Line, 2);
        }
        if b == self.eol {
            return (Part::Line, 1);
        }
        if b.is_ascii_whitespace() {
            return (Part::Space, 1);
        }
        // UTF-8 White_Space uses only these lead bytes outside ASCII.
        // Malformed and partial sequences remain ordinary bytes.
        if self.unicode && matches!(b, 0xc2 | 0xe1 | 0xe2 | 0xe3) {
            let n = if b == 0xc2 { 2 } else { 3 };
            if s.get(..n)
                .and_then(|x| std::str::from_utf8(x).ok())
                .is_some_and(|x| x.trim().is_empty())
            {
                return (Part::Space, n);
            }
        }
        if note {
            (Part::Comment, 1)
        } else if self.separate[b as usize] {
            (Part::Mark, 1)
        } else {
            (Part::Other, 1)
        }
    }

    /// Emit one nonempty piece at a time without inspecting the rest of a
    /// line. The only special case at byte zero is the configured signature.
    pub fn iter<'a>(
        &'a self,
        mut input: &'a [u8],
    ) -> impl Iterator<Item = (&'a str, &'a [u8])> + 'a {
        let mut first = true;
        let mut indent = true;
        let mut note = false;
        std::iter::from_fn(move || {
            let &b = input.first()?;
            let signature = first && input.starts_with(&self.signature);
            first = false;
            if indent && b == self.marker && matches!(input.get(1), Some(b' ' | b'\t')) {
                note = true;
            }
            let (part, mut n) = if signature {
                (Part::Signature, self.signature.len())
            } else {
                self.unit(input, note)
            };
            if matches!(part, Part::Space | Part::Other | Part::Comment) {
                while n < input.len() {
                    let (next, size) = self.unit(&input[n..], note);
                    if next != part {
                        break;
                    }
                    n += size;
                }
            }
            let (piece, rest) = input.split_at(n);
            input = rest;
            match part {
                Part::Signature | Part::Line => {
                    indent = true;
                    note = false;
                }
                Part::Space if indent => indent = piece.iter().all(|c| matches!(c, b' ' | b'\t')),
                _ => indent = false,
            }
            Some((self.labels[part as usize].as_str(), piece))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows() -> Vec<Vec<String>> {
        include_str!("../profile/lexical.ontog")
            .split_once("tokens.relation {\n")
            .unwrap()
            .1
            .split("\n\n")
            .skip(1)
            .map(|s| s.lines().take(3).map(|v| v.trim().to_owned()).collect())
            .collect()
    }
    #[test]
    fn stream_and_rule_changes() {
        let mut rules = rows();
        let l = Lexer::compile(&rules).unwrap();
        let input = b"\xef\xbb\xbf\t# :\r\n\xe3\x80\x80# x\r\n\xef\xbb";
        assert_eq!(
            l.iter(input).map(|(p, _)| p).collect::<Vec<_>>(),
            [
                "bom", "space", "comment", "space", "comment", "line", "space", "text", "space",
                "text", "line", "text"
            ]
        );
        for cut in 0..=input.len() {
            assert!(l
                .iter(&input[..cut])
                .flat_map(|(_, w)| w.iter())
                .eq(input[..cut].iter()));
        }
        rules.reverse();
        let comment = rules.iter_mut().find(|r| r[0] == "comment").unwrap();
        comment[1] = "!".into();
        comment[2] = "note".into();
        let changed = Lexer::compile(&rules).unwrap();
        assert_eq!(
            changed
                .iter(b"! [x]\n# [x]")
                .map(|(p, _)| p)
                .collect::<Vec<_>>(),
            ["note", "space", "note", "line", "text", "space", "mark", "text", "mark"]
        );
        rules[0][0] = "comment".into();
        assert!(Lexer::compile(&rules).is_err());
    }
}
