//! Independent compatibility check. tools/audit.sh links two existing
//! releases and supplies the reference reader's private lexer as a module.
mod lex;
use ontog_kind::source;
use ontog_s0::{Document, Profile, Span};
use ontog_wd1::Table;
use std::{env, fs, io, path::Path};

#[derive(Default)]
struct Counts {
    files: usize,
    imports: usize,
    definitions: usize,
    records: usize,
    fields: usize,
    tables: usize,
    rows: usize,
    bytes: usize,
}

// De-indent the editor's raw span and account for the two independent
// escapes. Compare the resulting value with the reference lexer's value.
fn field(line: &str, indent: &str) -> String {
    let text = line.strip_prefix(indent).unwrap();
    let rest = text.trim_start_matches([' ', '\t']);
    let tail = rest.trim_start_matches('\\');
    let mut value = text.to_owned();
    if rest.starts_with('\\')
        && (tail.starts_with('#') || tail.trim_end_matches([' ', '\t']) == "}")
    {
        value.remove(text.len() - rest.len());
    }
    value
}

fn compare(text: &str, doc: &Document, counts: &mut Counts) {
    let part = |(a, b): Span| &text[a..b];
    let mut strict = source::parse(text).expect("strict source reader");
    let imports: Vec<_> = doc
        .references
        .iter()
        .filter(|r| r.kind == "import")
        .map(|r| part(r.range))
        .collect();
    assert_eq!(imports, strict.imports);
    assert_eq!(doc.definitions.len(), strict.definitions.len());
    let (mut prev, mut rec, mut col) = (0, 0, 0);
    for (id, d) in doc.definitions.iter().enumerate() {
        assert!(d.closed && prev <= d.start);
        prev = d.end;
        let name = format!("{}.{}", part(d.name), part(d.kind));
        let body = strict.definitions.remove(&name).expect("unique definition");
        // The old API returns a sorted map. Parse each claimed physical
        // extent separately, in source order, to check the actual order too.
        let start = text[..d.start].rfind('\n').map_or(0, |i| i + 1);
        let one = source::parse(&text[start..d.end]).expect("definition extent");
        assert!(one.imports.is_empty() && one.definitions.len() == 1);
        assert_eq!(one.definitions[&name], body);

        // The strict lexer supplies one-based physical line numbers relative
        // to the body. Include the opening line at index zero.
        let mut offset = start;
        let lines: Vec<Span> = text[start..d.end]
            .split_inclusive('\n')
            .map(|s| {
                let lo = offset;
                offset += s.len();
                let raw = s
                    .strip_suffix("\r\n")
                    .or_else(|| s.strip_suffix('\n'))
                    .unwrap_or(s);
                (lo, lo + raw.len())
            })
            .collect();
        let mut blocks = lex::blocks(&body).into_iter();
        let head = blocks.next().expect("header");
        assert_eq!(head.len(), 1);
        let (line, header) = &head[0];
        let raw = part(lines[*line]);
        let indent = raw.strip_suffix(header).expect("header indentation");
        assert!(indent.trim().is_empty());
        let span = d.header.expect("S0 header");
        assert!(span.0 >= lines[*line].0 && span.1 <= lines[*line].1);
        assert_eq!(part(span), header.trim_matches([' ', '\t']));
        for block in blocks {
            let record = &doc.records[rec];
            assert_eq!(
                (record.definition, record.first_field, record.fields),
                (id, col, block.len()),
                "{name} record {rec}"
            );
            for (n, value) in block {
                assert_eq!(doc.fields[col], lines[n], "{name} field {col}");
                assert_eq!(
                    field(part(doc.fields[col]), indent),
                    value,
                    "{name} field {col}"
                );
                col += 1;
            }
            rec += 1;
        }
    }
    assert!(strict.definitions.is_empty());
    assert_eq!((rec, col), (doc.records.len(), doc.fields.len()));
    counts.files += 1;
    counts.imports += imports.len();
    counts.definitions += doc.definitions.len();
    counts.records += rec;
    counts.fields += col;
}

fn spelling(s: &str) -> Vec<u8> {
    if let Some(literal) = s.strip_prefix('=') {
        return literal.as_bytes().to_vec();
    }
    let hex = s.strip_prefix('x').expect("spelling tag");
    assert!(hex.is_ascii() && hex.len() % 2 == 0);
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

// Read all twelve relations with the old readers. Drop the previous table
// before loading the next, particularly for world.ontog. Replay the bytes
// from the old reader's rows without using S0 render, restore or slice.
fn archive(p: &Profile, input: &[u8], doc: &Document, counts: &mut Counts) {
    let mut module = source::parse(&p.export(doc).unwrap()).expect("strict archive reader");
    assert!(module.imports.is_empty());
    let mut take = |name: &str, expected: usize| {
        let body = module.definitions.remove(name).expect("archive relation");
        let table = Table::parse(name, &body).expect("strict WD1 table reader");
        assert_eq!(table.rows.len(), expected, "{name}");
        counts.tables += 1;
        counts.rows += table.rows.len();
        table.rows
    };
    let n = doc.pieces().iter().map(|p| p.key() + 1).max().unwrap_or(0);
    let sizes = [input.len(), doc.pieces().len(), n].map(|i| i.to_string());
    assert_eq!(take("document.relation", 1)[0], sizes);
    let words: Vec<_> = take("spellings.relation", n)
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            assert_eq!(row[0], i.to_string());
            spelling(&row[1])
        })
        .collect();
    let mut offset = 0;
    for (row, piece) in take("pieces.relation", doc.pieces().len())
        .into_iter()
        .zip(doc.pieces())
    {
        assert_eq!(row[0].parse::<usize>().unwrap(), offset);
        assert_eq!(piece.start, offset);
        assert_eq!(row[1], doc.kind(piece));
        let key = row[2].parse::<usize>().unwrap();
        assert_eq!(key, piece.key());
        let next = offset + words[key].len();
        assert_eq!(words[key], &input[offset..next]);
        offset = next;
    }
    assert_eq!(offset, input.len());
    for (name, expected) in [
        ("definitions.relation", doc.definitions.len()),
        (
            "headers.relation",
            doc.definitions
                .iter()
                .filter(|d| d.header.is_some())
                .count(),
        ),
        ("records.relation", doc.records.len()),
        ("fields.relation", doc.fields.len()),
        ("references.relation", doc.references.len()),
        ("expressions.relation", doc.expressions.len()),
        ("variables.relation", doc.variables().count()),
        ("comments.relation", doc.comments.len()),
        ("incomplete.relation", doc.findings.len()),
    ] {
        take(name, expected);
    }
    assert!(module.definitions.is_empty());
    counts.bytes += offset;
}

fn main() -> io::Result<()> {
    let root = env::args().nth(1).expect("use tools/audit.sh");
    let profile = Profile::builtin().unwrap();
    let mut total = Counts::default();
    let repository = io::read_to_string(io::stdin())?;
    let mut sources: Vec<_> = repository
        .split_terminator('\0')
        .map(|s| Path::new(&root).join(s))
        .collect();
    assert!(!sources.is_empty());
    sources.sort();
    let files = sources.len();
    sources.push("profile/source.ontog".into());
    for f in fs::read_dir("fixtures")? {
        let path = f?.path();
        if path.extension().is_some_and(|ext| ext == "ontog") {
            sources.push(path);
        }
    }
    sources[files + 1..].sort();
    let fixtures = sources.len() - files - 1;
    for (i, path) in sources.iter().enumerate() {
        let path_for_error = path.clone();
        std::panic::set_hook(Box::new(move |info| {
            eprintln!("{}: {info}", path_for_error.display())
        }));
        assert!(path.symlink_metadata()?.is_file());
        let input = fs::read(path)?;
        let doc = profile.parse(&input);
        if i < files {
            compare(std::str::from_utf8(&input).unwrap(), &doc, &mut total);
        } else if i == files {
            let mut schema = Counts::default();
            compare(std::str::from_utf8(&input).unwrap(), &doc, &mut schema);
            println!(
                "profile: {} definitions, {} records, {} fields",
                schema.definitions, schema.records, schema.fields
            );
        }
        archive(&profile, &input, &doc, &mut total);
    }
    println!(
        "repository: {} files, {} imports, {} definitions, {} records, {} fields matched",
        total.files, total.imports, total.definitions, total.records, total.fields
    );
    println!("archives: {} sources ({} repository + 1 profile + {} fixtures), {} tables, {} rows, {} bytes independently recovered",
             sources.len(), files, fixtures, total.tables, total.rows, total.bytes);
    Ok(())
}
