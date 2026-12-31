//! One field at a time. Binary lengths count bytes, and reads validate bounds
//! before slicing or allocating. Numeric objects use canonical i64 decimal ASCII.
//! Original signs, zero padding and optional quoting belong to the representation.
use std::{borrow::Cow, str};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Atom {
    I16le,
    U8,
    U32le,
    Text,
    Decimal,
    Csv,
    Utf8le,
    Bytesle,
    Raw,
}

fn utf8(bytes: &[u8]) -> Result<&str, String> {
    str::from_utf8(bytes).map_err(|_| "invalid UTF-8 field".into())
}

fn number(bytes: &[u8]) -> Result<i64, String> {
    utf8(bytes)?
        .parse()
        .map_err(|_| "invalid or out-of-range integer".into())
}

// Called only after a successful parse.
fn canonical(bytes: &[u8]) -> bool {
    !bytes.starts_with(b"+")
        && !bytes.starts_with(b"-0")
        && !(bytes.len() > 1 && bytes.starts_with(b"0"))
}

fn head<const N: usize>(input: &[u8]) -> Result<[u8; N], String> {
    input
        .first_chunk()
        .copied()
        .ok_or_else(|| "truncated binary field".into())
}

fn csv_special(b: &u8) -> bool {
    matches!(b, b',' | b'"' | b'\r' | b'\n')
}

type Field<'a> = Result<(Cow<'a, [u8]>, usize), String>;

fn quoted<'a>(input: &'a [u8], end: &[u8]) -> Field<'a> {
    let mut start = 1;
    let mut decoded = Vec::new();
    while let Some(pos) = input[start..].iter().position(|&b| b == b'"') {
        let after = start + pos + 1;
        if input.get(after) == Some(&b'"') {
            decoded.extend_from_slice(&input[start..after]);
            start = after + 1;
            continue;
        }
        if !input[after..].starts_with(end) || (end.is_empty() && after != input.len()) {
            return Err("expected boundary after quoted CSV field".into());
        }
        utf8(&input[1..after - 1])?;
        let tail = &input[start..after - 1];
        let value = if start == 1 {
            Cow::Borrowed(tail)
        } else {
            decoded.extend_from_slice(tail);
            Cow::Owned(decoded)
        };
        return Ok((value, after));
    }
    Err("unterminated quoted CSV field".into())
}

impl Atom {
    pub fn from_name(s: &str) -> Result<Self, String> {
        Ok(match s {
            "i16le" => Self::I16le,
            "u8" => Self::U8,
            "u32le" => Self::U32le,
            "text" => Self::Text,
            "decimal" => Self::Decimal,
            "csv" => Self::Csv,
            "utf8le" => Self::Utf8le,
            "bytesle" => Self::Bytesle,
            "raw" => Self::Raw,
            _ => return Err(format!("unknown atom {s}")),
        })
    }

    pub fn delimited(self) -> bool {
        matches!(self, Self::Text | Self::Decimal | Self::Csv | Self::Raw)
    }

    pub fn numeric(self) -> bool {
        matches!(self, Self::Decimal | Self::I16le | Self::U8 | Self::U32le)
    }

    /// A nonempty terminator is required but left for the caller. A field
    /// with its own width or length never examines the terminator.
    pub fn read<'a>(self, input: &'a [u8], terminator: &[u8]) -> Field<'a> {
        let (n, size) = match self {
            Self::I16le => (i64::from(i16::from_le_bytes(head(input)?)), 2),
            Self::U8 => (i64::from(head::<1>(input)?[0]), 1),
            Self::U32le => (i64::from(u32::from_le_bytes(head(input)?)), 4),
            Self::Utf8le | Self::Bytesle => {
                let size = usize::try_from(u32::from_le_bytes(head(input)?))
                    .map_err(|_| "field too long")?;
                let bytes = input[4..].get(..size).ok_or("truncated payload")?;
                if self == Self::Utf8le {
                    utf8(bytes)?;
                }
                return Ok((Cow::Borrowed(bytes), 4 + size));
            }
            Self::Csv if input.first() == Some(&b'"') => return quoted(input, terminator),
            _ => {
                let size = if terminator.is_empty() {
                    input.len()
                } else {
                    input
                        .windows(terminator.len())
                        .position(|w| w == terminator)
                        .ok_or("missing field terminator")?
                };
                let bytes = &input[..size];
                if self == Self::Decimal {
                    let n = number(bytes)?;
                    if !canonical(bytes) {
                        return Ok((Cow::Owned(n.to_string().into_bytes()), size));
                    }
                } else if self != Self::Raw {
                    utf8(bytes)?;
                    if self == Self::Csv && bytes.iter().any(csv_special) {
                        return Err("unquoted CSV delimiter or quote".into());
                    }
                }
                return Ok((Cow::Borrowed(bytes), size));
            }
        };
        Ok((Cow::Owned(n.to_string().into_bytes()), size))
    }

    /// Reject malformed values before appending any bytes. The template
    /// owner is responsible for excluding ambiguous literal boundaries.
    pub fn write(self, value: &[u8], out: &mut Vec<u8>) -> Result<(), String> {
        let numeric = || -> Result<i64, String> {
            let n = number(value)?;
            if !canonical(value) {
                return Err("noncanonical integer".into());
            }
            Ok(n)
        };
        match self {
            Self::I16le => out.extend_from_slice(
                &i16::try_from(numeric()?)
                    .map_err(|_| "i16 overflow")?
                    .to_le_bytes(),
            ),
            Self::U8 => out.push(u8::try_from(numeric()?).map_err(|_| "u8 overflow")?),
            Self::U32le => out.extend_from_slice(
                &u32::try_from(numeric()?)
                    .map_err(|_| "u32 overflow")?
                    .to_le_bytes(),
            ),
            Self::Decimal => {
                numeric()?;
                out.extend_from_slice(value);
            }
            Self::Csv if value.iter().any(csv_special) => {
                utf8(value)?;
                out.push(b'"');
                for &b in value {
                    if b == b'"' {
                        out.push(b'"');
                    }
                    out.push(b);
                }
                out.push(b'"');
            }
            _ => {
                if matches!(self, Self::Utf8le | Self::Text | Self::Csv) {
                    utf8(value)?;
                }
                if matches!(self, Self::Utf8le | Self::Bytesle) {
                    out.extend_from_slice(
                        &u32::try_from(value.len())
                            .map_err(|_| "field too long")?
                            .to_le_bytes(),
                    );
                }
                out.extend_from_slice(value);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Atom;
    use super::Atom::*;

    fn round(a: Atom, value: &[u8]) {
        let mut buf = Vec::new();
        a.write(value, &mut buf).unwrap();
        let len = buf.len();
        buf.extend_from_slice(b"\r\n\xff");
        let (object, used) = a.read(&buf, b"\r\n").unwrap();
        assert_eq!(object, value);
        assert_eq!(used, len);
        assert_eq!(&buf[used..], b"\r\n\xff");
    }

    #[test]
    fn binary_boundaries() {
        for (a, n) in [
            (I16le, "-32768"),
            (I16le, "32767"),
            (U8, "255"),
            (U32le, "4294967295"),
        ] {
            round(a, n.as_bytes());
        }
        round(Utf8le, "雨\r\n".as_bytes());
        round(Bytesle, b"\xff\r\n\x00");
        round(Bytesle, b"");
        assert_eq!(I16le.read(&[254, 255, 9], b"").unwrap().0.as_ref(), b"-2");
        assert_eq!(U32le.read(&[1, 2, 0, 0], b"").unwrap().0.as_ref(), b"513");
        assert!(U8.read(&[], b"").is_err());
        for i in 0..6 {
            assert!(Bytesle.read(&b"\x02\0\0\0xy"[..i], b"").is_err());
        }
        assert!(Bytesle.read(&[255; 4], b"").is_err());
        assert!(Utf8le.read(b"\x01\0\0\0\xff", b"").is_err());
    }

    #[test]
    fn every_i16_representation_and_csv_escapes() {
        for n in i16::MIN..=i16::MAX {
            let wire = n.to_le_bytes();
            let (value, used) = I16le.read(&wire, &[]).unwrap();
            assert_eq!(used, 2);
            assert_eq!(value.as_ref(), n.to_string().as_bytes());
            let mut back = Vec::new();
            I16le.write(&value, &mut back).unwrap();
            assert_eq!(back, wire);
        }
        // Include every arrangement of six ordinary or structural CSV bytes.
        const CHARS: &[u8] = b"a,\"\r\n";
        for mut n in 0..CHARS.len().pow(6) {
            let sample = std::array::from_fn::<_, 6, _>(|_| {
                let b = CHARS[n % CHARS.len()];
                n /= CHARS.len();
                b
            });
            round(Csv, &sample);
        }
    }

    #[test]
    fn numeric_values() {
        round(Decimal, b"-9223372036854775808");
        for (raw, canonical) in [("+0014", "14"), ("-00", "0"), ("-03", "-3"), ("0", "0")] {
            assert_eq!(
                Decimal.read(raw.as_bytes(), b"").unwrap().0.as_ref(),
                canonical.as_bytes()
            );
        }
        for bad in ["", "+", " 3", "3.14", "9223372036854775808"] {
            assert!(Decimal.read(bad.as_bytes(), b"").is_err());
        }
        for (a, bad) in [
            (I16le, "32768"),
            (U8, "-1"),
            (U32le, "4294967296"),
            (Decimal, "+14"),
            (Decimal, "-0"),
        ] {
            let mut buf = vec![1];
            assert!(a.write(bad.as_bytes(), &mut buf).is_err());
            assert_eq!(buf, [1]);
        }
    }

    #[test]
    fn delimited_fields() {
        round(Csv, "雨,\"风\"\r\n雪".as_bytes());
        round(Csv, b"\"");
        round(Csv, b"");
        round(Text, "苏州".as_bytes());
        round(Raw, b"\x00\xff");
        assert!(Text.read(b"\xff", b"").is_err());
        assert!(Text.read(b"abc", b"::").is_err());
        let (v, size) = Csv.read(b"\"a,b\",x", b",").unwrap();
        assert_eq!(v.as_ref(), b"a,b");
        assert_eq!(size, 5);
        for bad in [
            "a,b",
            "\"a\"junk",
            "a\"",
            "\"",
            "\"a\"\"",
            "\"a\"\"b",
            "x\n",
        ] {
            assert!(Csv.read(bad.as_bytes(), b"").is_err());
        }
    }
}
