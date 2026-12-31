use ontog_s0::{Document, Profile, DEFAULT};

fn exact(p: &Profile, src: &[u8]) -> Document {
    let d = p.parse(src);
    let mut i = 0;
    for part in d.pieces() {
        assert_eq!(part.start, i);
        let word = d.spelling(part);
        assert!(!word.is_empty());
        assert_eq!(word, &src[i..i + word.len()]);
        i += word.len()
    }
    assert_eq!(i, src.len());
    assert_eq!(p.render(&d).unwrap(), src);
    assert_eq!(p.restore(&p.export(&d).unwrap()).unwrap(), src);
    d
}
#[test]
fn a_reader_can_read_its_own_profile() {
    let p = Profile::builtin().unwrap();
    let d = exact(&p, DEFAULT.as_bytes());
    assert!(d.findings.is_empty());
    assert_eq!(d.definitions.len(), 7);
    let raw = p.restore(&p.export(&d).unwrap()).unwrap();
    let recovered = Profile::load(std::str::from_utf8(&raw).unwrap()).unwrap();
    assert_eq!(recovered.parse(&raw), d);
    let crlf = format!("\u{feff}{}", DEFAULT.replace('\n', "\r\n"));
    assert_eq!(Profile::load(&crlf).unwrap().parse(&raw), d);
    assert!(Profile::load(&DEFAULT.replace("    enter\n", "    execute\n")).is_err());
    assert!(Profile::load(&DEFAULT.replace("    source.schema\n", "    absent.schema\n")).is_err());
}

#[test]
fn records_comments_trivia_and_duplicates_are_distinct() {
    let p = Profile::builtin().unwrap();
    let d = exact(&p, include_bytes!("../fixtures/bom-crlf.ontog"));
    assert_eq!(d.records.len(), 1);
    assert_eq!(d.records[0].fields, 2);
    assert_eq!(d.comments.len(), 2);
    assert_eq!(d.kind(&d.pieces()[0]), "bom");
    assert!(d
        .pieces()
        .iter()
        .any(|q| d.kind(q) == "line" && d.spelling(q) == b"\r\n"));
    assert!(d
        .pieces()
        .iter()
        .any(|q| d.kind(q) == "space" && d.spelling(q).contains(&9)));
    assert_eq!(d.slice(d.definitions[0].name).unwrap(), b"salutation");
    let d = exact(
        &p,
        "a.vocabulary {\n    {word:w}\n\n    天\n\u{3000}\n    天\n}".as_bytes(),
    );
    assert_eq!(d.records.len(), 2);
    assert_ne!(d.fields[0], d.fields[1]);
    let mut ts = d
        .pieces()
        .iter()
        .filter(|q| d.spelling(q) == "天".as_bytes());
    assert_eq!(ts.next().unwrap().key(), ts.next().unwrap().key());
    assert!(d
        .pieces()
        .iter()
        .any(|q| d.kind(q) == "space" && d.spelling(q) == "　".as_bytes()));
    let d = exact(&p, include_bytes!("../fixtures/literal-lines.ontog"));
    assert_eq!((d.records.len(), d.comments.len()), (9, 3));
    assert!(d.findings.is_empty());
}
#[test]
fn occurrences_are_distinct_from_resolved_bindings() {
    let p = Profile::builtin().unwrap();
    let d = exact(
        &p,
        b"{missing.ontog}\nplace.article {\n    {template:zh}\n\n    {province:p}{{p}-city:c}\n}",
    );
    assert_eq!(d.references[0].kind, "import");
    assert_eq!(d.slice(d.references[0].range).unwrap(), b"missing.ontog");
    let roles = d
        .variables()
        .map(|(_, s, k)| (String::from_utf8(d.slice(s).unwrap()).unwrap(), k))
        .collect::<Vec<_>>();
    assert_eq!(
        roles,
        [
            ("zh".into(), "role"),
            ("p".into(), "role"),
            ("c".into(), "role"),
            ("p".into(), "selector")
        ]
    );
    let d = exact(&p, include_bytes!("../fixtures/forms.ontog"));
    assert_eq!(d.expressions.iter().filter(|x| x.kind == "call").count(), 2);
    assert!(d.expressions.iter().any(|x| x.kind == "substitution"));
    let kinds = d
        .definitions
        .iter()
        .map(|f| d.slice(f.kind).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(kinds[0], b"schemeta");
    assert_eq!(kinds[1], b"schemata");
}
#[test]
fn recovery_keeps_both_copies_and_does_not_insert_missing_bytes() {
    let p = Profile::builtin().unwrap();
    let d = exact(&p, include_bytes!("../fixtures/recovery.ontog"));
    assert_eq!(
        d.definitions
            .iter()
            .filter(|f| d.slice(f.name).unwrap() == b"record")
            .count(),
        2
    );
    for k in ["fragment", "missing-header", "short-record"] {
        assert!(d.findings.iter().any(|f| f.kind == k))
    }
    let d = exact(&p, include_bytes!("../fixtures/unfinished-table.ontog"));
    for k in ["missing-role", "open-expression", "open-definition"] {
        assert!(d.findings.iter().any(|f| f.kind == k))
    }
    let d = exact(&p, include_bytes!("../fixtures/unfinished-call.ontog"));
    assert!(d.expressions.iter().any(|x| !x.closed && x.form == "bytes"));
    let d = exact(
        &p,
        b"one.article {\n {template:t}\n\n {{p}-city:c\n}\ntwo.relation {\n {word:w}\n\n {\n}\n",
    );
    assert_eq!(d.definitions.len(), 2);
    assert!(d.definitions.iter().all(|t| t.closed));
    assert_eq!(
        d.findings
            .iter()
            .filter(|f| f.kind == "open-expression")
            .count(),
        1
    );
}
#[test]
fn profiles_really_change_both_directions() {
    let normal = Profile::builtin().unwrap();
    let raw = b"p.relation {\n {text:s}\n\n {word:w}\n # a comment\n}";
    assert_eq!(normal.parse(raw).expressions.len(), 2);
    let literal =
        Profile::load(&DEFAULT.replace("    text\n    expression", "    text\n    literal"))
            .unwrap();
    assert_eq!(exact(&literal, raw).expressions.len(), 1);
    let skip = Profile::load(&DEFAULT.replace("    note\n", "    skip\n")).unwrap();
    assert!(exact(&skip, raw).comments.is_empty());
    let marker = Profile::load(&DEFAULT.replace("    #\n", "    !\n")).unwrap();
    assert_eq!(exact(&marker, b"! note\n# now literal").comments, [(0, 6)]);
    let pair = Profile::load(&DEFAULT.replace("    123\n    125", "    60\n    62")).unwrap();
    assert_eq!(
        exact(&pair, b"p.article {\n <template:t>\n\n <p:r>\n}")
            .expressions
            .len(),
        2
    );
    let altered = Profile::load(&DEFAULT.replace(
        "    any\n    {text:value}",
        "    text\n    <{text:value}>\n\n    any\n    {text:value}",
    ))
    .unwrap();
    let sample = normal.parse(b"first  last\r\n");
    let archive = normal.export(&sample).unwrap();
    assert_eq!(altered.render(&sample).unwrap(), b"<first>  <last>\r\n");
    assert_eq!(altered.restore(&archive).unwrap(), b"<first>  <last>\r\n");
    assert!(altered.restore_limited(&archive, 13).is_err());
    assert!(normal.restore_limited(&archive, 4).is_err());
    let alternate = Profile::load(&DEFAULT.replace("pieces.relation", "leaves.relation")).unwrap();
    assert!(alternate.restore(&archive).is_err());
    exact(&alternate, raw);
}
#[test]
fn a_physical_occurrence_changes_independently_of_identical_spelling() {
    let p = Profile::builtin().unwrap();
    let src = b"abc abc xyz";
    let d = exact(&p, src);
    let text = p.export(&d).unwrap();
    let physical = text.split("definitions.relation {").next().unwrap();
    // Word 0 is abc, 1 the space and 2 xyz. Only redirect the second use.
    let edit = physical.replace("    4\n    text\n    0", "    4\n    text\n    2");
    assert_eq!(p.restore(&edit).unwrap(), b"abc xyz xyz");
    assert_eq!(
        p.restore(&physical.replace("=abc", "=xyz")).unwrap(),
        b"xyz xyz xyz"
    );
    for bad in [
        physical.replace("=abc", "=ab"),
        physical.replace("    4\n    text", "    3\n    text"),
        physical.replace("    4\n    text\n    0", "    4\n    text\n    99"),
        physical.replace("=abc", "x0"),
        physical.replace("=abc", "xzq"),
        physical.replace("    4\n    text", "    4\n    bad"),
    ] {
        assert!(p.restore(&bad).is_err());
    }
}
#[test]
fn data_cannot_replace_the_reader_or_demand_a_run() {
    let p = Profile::builtin().unwrap();
    for raw in [
        include_bytes!("../fixtures/profile-shadow.ontog").as_slice(),
        include_bytes!("../fixtures/double-loop.ontog"),
        include_bytes!("../fixtures/hostile-imports.ontog"),
    ] {
        let d = exact(&p, raw);
        assert_eq!(d, p.parse(raw));
    }
}
#[test]
fn edits_are_total_even_in_the_middle_of_a_character() {
    let p = Profile::builtin().unwrap();
    let source="\u{feff}# 🌧️\r\n天气.article {\n {template:天气}\n\n 今日{{p}-city:c}的温差是{n:span}℃\r\n}".as_bytes();
    for n in 0..=source.len() {
        let d = exact(&p, &source[..n]);
        assert_eq!(d.slice((0, n)).unwrap(), &source[..n]);
    }
    let mut x = 7542731u64;
    for n in 0..256 {
        let data = (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            })
            .collect::<Vec<_>>();
        exact(&p, &data);
    }
}

#[test]
fn number_is_a_naming_choice_and_never_an_inference() {
    let p = Profile::builtin().unwrap();
    let doc = exact(&p, DEFAULT.as_bytes());
    let catalog = &doc.definitions[0];
    assert_eq!(doc.slice(catalog.name).unwrap(), b"schemata");
    assert_eq!(doc.slice(catalog.kind).unwrap(), b"relation");
    assert_eq!(doc.records.iter().filter(|r| r.definition == 0).count(), 2);
    // Renaming an ordinary instance does not change the number of rows.
    let mut rows = vec![];
    for name in ["city", "cities"] {
        let source = format!("{name}.vocabulary {{\n    {{text:label}}\n\n    A\n\n    A\n}}\n");
        let d = exact(&p, source.as_bytes());
        rows.push((d.records.len(), d.fields.len(), d.variables().count()));
    }
    assert_eq!(rows, [(2, 2, 1), (2, 2, 1)]);
    let d = exact(
        &p,
        b"a.schema {\n {text:s}\n}\na.schemata {\n {text:s}\n}\na.schemeta {\n {text:s}\n}\n",
    );
    let kinds = d
        .definitions
        .iter()
        .map(|t| d.slice(t.kind).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(kinds, [b"schema".as_slice(), b"schemata", b"schemeta"]);
}
