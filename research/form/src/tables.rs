//! S0 reads the ordinary local tables. The solver selects columns by role.
//! Physical damage, imports and ambiguous columns fail before solving.
use std::collections::BTreeMap;

#[derive(Debug)]
struct Table {
    roles: Vec<String>,
    rows: Vec<Vec<String>>,
}

#[derive(Debug)]
pub struct Tables(BTreeMap<String, Table>);

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn header(text: &str) -> Result<Vec<String>, String> {
    let mut roles = Vec::new();
    for field in text.split('｜') {
        let (kind, role) = field
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .and_then(|s| s.split_once(':'))
            .filter(|(k, r)| identifier(k) && identifier(r))
            .ok_or_else(|| format!("invalid column {field}"))?;
        if roles.iter().any(|r| r == role) {
            return Err(format!("duplicate role {role} in {kind} column"));
        }
        roles.push(role.to_owned());
    }
    Ok(roles)
}

/// Load a self-contained profile without following any referenced resource.
pub fn load(text: &str) -> Result<Tables, String> {
    let d = ontog_s0::Profile::builtin()?.parse(text.as_bytes());
    if let Some(issue) = d.findings.first() {
        return Err(format!("{} at byte {}", issue.kind, issue.range.0));
    }
    if d.references.iter().any(|r| r.kind == "import") {
        return Err("imports are outside the local profile".into());
    }
    if d.definitions.is_empty() {
        return Err("expected a local definition".into());
    }
    let slice = |(a, b): ontog_s0::Span| text[a..b].trim();
    let mut tables = BTreeMap::new();
    let mut records = d.records.iter().peekable();
    for (id, def) in d.definitions.iter().enumerate() {
        let (instance, kind) = (slice(def.name), slice(def.kind));
        let name = format!("{instance}.{kind}");
        if !def.closed || !identifier(instance) || !matches!(kind, "relation" | "schema") {
            return Err(format!("invalid form table {name}"));
        }
        let roles = header(slice(
            def.header
                .ok_or_else(|| format!("missing header in {name}"))?,
        ))?;
        let mut rows = Vec::new();
        while let Some(record) = records.next_if(|r| r.definition == id) {
            if record.fields != roles.len() {
                return Err(format!("wrong width in {name}"));
            }
            let fields = &d.fields[record.first_field..record.first_field + record.fields];
            rows.push(
                fields
                    .iter()
                    .map(|&field| slice(field).to_owned())
                    .collect(),
            );
        }
        if tables.insert(name.clone(), Table { roles, rows }).is_some() {
            return Err(format!("duplicate table {name}"));
        }
    }
    Ok(Tables(tables))
}

impl Tables {
    /// Require all roles exactly once. Row order and multiplicity survive.
    pub fn rows<const N: usize>(
        &self,
        name: &str,
        roles: [&str; N],
    ) -> Result<Vec<[&str; N]>, String> {
        let table = self
            .0
            .get(name)
            .ok_or_else(|| format!("missing table {name}"))?;
        if table.roles.len() != N {
            return Err(format!("expected {roles:?} in {name}"));
        }
        let mut columns = [0; N];
        for (i, &role) in roles.iter().enumerate() {
            if roles[..i].contains(&role) {
                return Err(format!("duplicate request for {role} in {name}"));
            }
            columns[i] = table
                .roles
                .iter()
                .position(|r| r == role)
                .ok_or_else(|| format!("missing role {role} in {name}"))?;
        }
        Ok(table
            .rows
            .iter()
            .map(|row| columns.map(|i| row[i].as_str()))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = "forms.relation {\n    {name:label}｜{name:key}\n\n    杭州\n    # comments do not break records\n    h\n\n    杭州\n    h\n}\n";

    #[test]
    fn named_columns_keep_duplicate_occurrences() {
        let t = load(DATA).unwrap();
        let name = "forms.relation";
        assert_eq!(t.rows(name, ["key", "label"]).unwrap(), [["h", "杭州"]; 2]);
        assert!(t.rows(name, ["label", "label"]).is_err());
        assert!(t.rows(name, ["label", "unknown"]).is_err());
        assert!(t.rows(name, ["key"]).is_err());
        assert!(t.rows("missing.relation", ["key", "label"]).is_err());
    }

    #[test]
    fn damaged_and_external_profiles_are_rejected() {
        for bad in [
            String::new(),
            DATA.replace(":key}", ":label}"),
            DATA.replace(":key}", ":key:x}"),
            DATA.replace("    h\n", ""),
            DATA.trim_end_matches("}\n").to_owned(),
            format!("{{neighbor.ontog}}\n{DATA}"),
            format!("{DATA}{DATA}"),
        ] {
            assert!(load(&bad).is_err(), "accepted {bad:?}");
        }
    }
}
