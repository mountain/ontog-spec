//! Decode named OntoG relations. Only adapters know which domains exist.
use super::{Map, Result, Set};
use ontog_form::tables;

pub type Ports<'a> = Vec<(&'a str, &'a str, &'a str)>;
pub type Machine<'a> = Map<&'a str, Map<&'a str, &'a str>>;
pub type Probe<'a> = (&'a str, Map<usize, &'a str>);
pub struct Schema<'a> {
    pub routes: Map<&'a str, Vec<&'a str>>,
    pub actions: Map<&'a str, Map<&'a str, &'a str>>,
    pub ports: Map<&'a str, Ports<'a>>,
    pub changes: Map<&'a str, Map<&'a str, &'a str>>,
    pub machines: Map<&'a str, Machine<'a>>,
    pub policies: Map<&'a str, Vec<bool>>,
    pub probes: Map<&'a str, Probe<'a>>,
    pub cases: Vec<[&'a str; 4]>,
}

fn select<'a>(value: &'a str, options: &[&'a str]) -> Result<Vec<&'a str>> {
    if value == "all" {
        Ok(options.to_vec())
    } else if options.contains(&value) {
        Ok(vec![value])
    } else {
        Err(format!("unknown selector {value}"))
    }
}
fn remember<'a>(keys: &mut Vec<&'a str>, key: &'a str) -> Result<()> {
    if key == "all" || key == "none" || key.is_empty() {
        return Err(format!("reserved or empty name {key}"));
    }
    if !keys.contains(&key) {
        keys.push(key)
    }
    Ok(())
}
impl<'a> Schema<'a> {
    pub fn read(t: &'a tables::Tables) -> Result<Self> {
        let root = t.rows(
            "continuity.schema",
            [
                "snapshots",
                "actions",
                "ports",
                "rewrites",
                "composition",
                "continuity",
                "probes",
                "experiments",
            ],
        )?;
        let &[[rt, ac, pr, ch, st, br, pl, tr]] = root.as_slice() else {
            return Err("one schema expected".into());
        };
        let mut s = Self {
            routes: Map::new(),
            actions: Map::new(),
            ports: Map::new(),
            changes: Map::new(),
            machines: Map::new(),
            policies: Map::new(),
            probes: Map::new(),
            cases: vec![],
        };
        let (mut routes, mut machines, mut bridges) = (vec![], vec![], vec![]);
        for [path, point] in t.rows(rt, ["route", "visit"])? {
            remember(&mut routes, path)?;
            s.routes.entry(path).or_default().push(point);
        }
        for [rule, x, y] in t.rows(ch, ["name", "before", "after"])? {
            if rule == "same" || s.changes.entry(rule).or_default().insert(x, y).is_some() {
                return Err("ambiguous or reserved rewrite".into());
            }
        }
        for [name, x, rule, y] in t.rows(pr, ["name", "read", "via", "write"])? {
            if rule != "same" && !s.changes.contains_key(rule) {
                return Err(format!("unknown rewrite {rule}"));
            }
            let fields = s.ports.entry(name).or_default();
            if fields.iter().any(|&(i, _, o)| i == x || o == y) {
                return Err(format!("repeated port of {name}"));
            }
            fields.push((x, rule, y));
        }
        for [path, letter, action] in t.rows(ac, ["route", "letter", "apply"])? {
            if !s.routes.contains_key(path)
                || !s.ports.contains_key(action)
                || s.actions
                    .entry(path)
                    .or_default()
                    .insert(letter, action)
                    .is_some()
            {
                return Err(format!(
                    "invalid or duplicate action {path} {letter} {action}"
                ));
            }
        }
        for [name, before, letter, after] in t.rows(st, ["name", "before", "allow", "after"])? {
            remember(&mut machines, name)?;
            if s.machines
                .entry(name)
                .or_default()
                .entry(before)
                .or_default()
                .insert(letter, after)
                .is_some()
            {
                return Err(format!(
                    "nondeterministic control state {name} {before} {letter}"
                ));
            }
        }
        for [policy, choice] in t.rows(br, ["name", "allow"])? {
            remember(&mut bridges, policy)?;
            let keep = match choice {
                "carry" => true,
                "replace" => false,
                _ => return Err(format!("bad inheritance {choice}")),
            };
            let opts = s.policies.entry(policy).or_default();
            if opts.contains(&keep) {
                return Err("duplicate inheritance".into());
            }
            opts.push(keep);
        }
        for [log, k, i, x] in t.rows(pl, ["log", "channel", "at", "observed"])? {
            let n = i.parse::<usize>().map_err(|_| "invalid probe step")?;
            let (channel, p) = s.probes.entry(log).or_insert((k, Map::new()));
            if log == "none" || *channel != k || p.insert(n, x).is_some() {
                return Err("repeated or inconsistent probe".into());
            }
        }
        let mut seen = Set::new();
        for [path, machine, policy, log] in t.rows(tr, ["route", "under", "inherit", "log"])? {
            if log != "none" && !s.probes.contains_key(log) {
                return Err("unknown probe".into());
            }
            for route in select(path, &routes)? {
                for m in select(machine, &machines)? {
                    for b in select(policy, &bridges)? {
                        let q = [route, m, b, log];
                        if !seen.insert(q) {
                            return Err("repeated experiment".into());
                        }
                        s.cases.push(q);
                    }
                }
            }
        }
        if s.cases.is_empty() {
            return Err("no experiments".into());
        }
        Ok(s)
    }
    pub fn rewrite<'b>(&'b self, rule: &str, x: &'b str) -> Result<&'b str> {
        if rule == "same" {
            Ok(x)
        } else {
            self.changes
                .get(rule)
                .and_then(|m| m.get(x))
                .copied()
                .ok_or_else(|| format!("undefined rewrite {rule} on {x}"))
        }
    }
}
