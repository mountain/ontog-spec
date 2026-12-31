use crate::{
    choice,
    proof::{self, P},
    tables,
    term::*,
};
use std::collections::{BTreeMap, HashMap};
type Result<T> = std::result::Result<T, String>;
type Bindings = BTreeMap<u8, T>;

fn matches_form(p: &T, t: &T, env: &mut Bindings) -> bool {
    use Node::*;
    match (p.as_ref(), t.as_ref()) {
        (Variable(x), _) => env.entry(*x).or_insert_with(|| t.clone()) == t,
        (Blank, Blank) => true,
        (Cross(x), Cross(y)) => matches_form(x, y, env),
        (Beside(a, b), Beside(c, d)) => matches_form(a, c, env) && matches_form(b, d, env),
        _ => false,
    }
}
fn instantiate(p: &T, b: &Bindings) -> Result<T> {
    use Node::*;
    Ok(match p.as_ref() {
        Variable(x) => b.get(x).ok_or("free variable in replacement")?.clone(),
        Blank => e(),
        Cross(a) => n(&instantiate(a, b)?),
        Beside(a, c) => j(&instantiate(a, b)?, &instantiate(c, b)?),
    })
}
fn witness(name: &str, b: &Bindings, left: T, right: T) -> P {
    proof::rule(name, &b.values().collect::<Vec<_>>(), &[], left, right)
}

// A rule may cite only an unconditional identity in the immutable basis
// or in its fixed, independently checked library of derived lemmas.
struct Pattern {
    left: T,
    right: T,
    label: String,
}
impl Pattern {
    fn apply(&self, t: &T) -> Option<P> {
        let mut env = BTreeMap::new();
        if !matches_form(&self.left, t, &mut env) {
            return None;
        }
        let rhs = instantiate(&self.right, &env).ok()?;
        Some(witness(&self.label, &env, t.clone(), rhs))
    }
}
fn signatures(db: &str) -> HashMap<String, Pattern> {
    fn term(it: &mut std::str::SplitWhitespace) -> T {
        match it.next().unwrap() {
            "blank" => e(),
            "cross" => n(&term(it)),
            "beside" => j(&term(it), &term(it)),
            x => {
                assert_eq!(x.len(), 1);
                v(x.as_bytes()[0])
            }
        }
    }
    let mut m = HashMap::new();
    let mut local = false;
    for line in db.lines() {
        if line == "${" {
            local = true
        }
        if line == "$}" {
            local = false
        }
        if local || line.starts_with('$') {
            continue;
        }
        let mut it = line.split_whitespace();
        let Some(label) = it.next() else { continue };
        if matches!(it.next(), Some("$a" | "$p")) && it.next() == Some("eq") {
            let (left, right) = (term(&mut it), term(&mut it));
            m.insert(
                label.into(),
                Pattern {
                    left,
                    right,
                    label: label.into(),
                },
            );
        }
    }
    m
}

pub const PROFILE: &str = include_str!("../profile/form.ontog");
pub struct Schema {
    pub(crate) base: String,
    states: [String; 2],
    points: Vec<String>,
    cuts: BTreeMap<String, HashMap<String, usize>>,
    focus: BTreeMap<u8, (String, usize)>,
    mark: Vec<(usize, P)>,
    pair: Vec<(usize, P)>,
    rules: Vec<Pattern>,
    pub(crate) order: Vec<usize>,
    readings: HashMap<String, String>,
}
pub fn state(t: &T) -> Option<usize> {
    match t.as_ref() {
        Node::Blank => Some(0),
        Node::Cross(a) if matches!(**a, Node::Blank) => Some(1),
        _ => None,
    }
}
pub fn sign(i: usize) -> T {
    if i == 0 {
        e()
    } else {
        one()
    }
}
impl Schema {
    pub fn builtin() -> Result<Self> {
        Self::load(PROFILE)
    }
    pub fn load(input: &str) -> Result<Self> {
        let base = proof::foundation();
        let known = signatures(&base);
        let tables = tables::load(input)?;
        let roots = tables.rows(
            "form.schema",
            [
                "distinction",
                "indication",
                "crossing",
                "signs",
                "juxtaposition",
                "simplification",
                "branches",
                "observation",
            ],
        )?;
        let &[[distinctions, indications, boundary, signs, beside, rules, cases, obs]] =
            roots.as_slice()
        else {
            return Err("expected one form schema".into());
        };
        let mut states = [String::new(), String::new()];
        for [name, spelling] in tables.rows(signs, ["state", "sign"])? {
            let i = state(&parse(spelling)?).ok_or("expected a primitive sign")?;
            if !states[i].is_empty() || name.is_empty() || states.iter().any(|s| s == name) {
                return Err("duplicate indication".into());
            }
            states[i] = name.into()
        }
        if states.iter().any(|s| s.is_empty()) {
            return Err("missing sign".into());
        }
        let idx = |name: &str| {
            states
                .iter()
                .position(|s| s == name)
                .ok_or_else(|| format!("unknown state {name}"))
        };
        let certify = |label: &str, l: T, r: T| -> Result<P> {
            known
                .get(label)
                .and_then(|p| p.apply(&l))
                .filter(|p| p.b == r)
                .ok_or_else(|| format!("theorem {label} does not justify this row"))
        };
        let mut cuts = BTreeMap::<String, HashMap<String, usize>>::new();
        let mut points = vec![];
        let mut unique = std::collections::BTreeSet::new();
        for [key, point, side] in tables.rows(distinctions, ["boundary", "point", "side"])? {
            if unique.insert(point) {
                points.push(point.to_owned())
            }
            if cuts
                .entry(key.into())
                .or_default()
                .insert(point.into(), idx(side)?)
                .is_some()
            {
                return Err("multiple sides for a point".into());
            }
        }
        if cuts.values().any(|m| m.len() != points.len()) {
            return Err("incomplete distinction".into());
        }
        let mut focus = BTreeMap::new();
        for [role, key, side] in tables.rows(indications, ["role", "boundary", "side"])? {
            if role.len() != 1
                || !role.as_bytes()[0].is_ascii_lowercase()
                || !cuts.contains_key(key)
                || focus
                    .insert(role.as_bytes()[0], (key.into(), idx(side)?))
                    .is_some()
            {
                return Err("invalid indication".into());
            }
        }
        let mut mark = vec![None; 2];
        for [a, b, label] in tables.rows(boundary, ["from", "to", "by"])? {
            let (i, k) = (idx(a)?, idx(b)?);
            if mark[i]
                .replace((k, certify(label, n(&sign(i)), sign(k))?))
                .is_some()
            {
                return Err("ambiguous boundary".into());
            }
        }
        let mut pair = vec![None; 4];
        for [a, b, c, label] in tables.rows(beside, ["left", "right", "value", "by"])? {
            let (i, l, k) = (idx(a)?, idx(b)?, idx(c)?);
            if pair[2 * i + l]
                .replace((k, certify(label, j(&sign(i), &sign(l)), sign(k))?))
                .is_some()
            {
                return Err("ambiguous juxtaposition".into());
            }
        }
        let mut verified = vec![];
        for [left, right, label] in tables.rows(rules, ["before", "after", "by"])? {
            let (left, right) = (parse(left)?, parse(right)?);
            let p = known.get(label).ok_or("missing reduction theorem")?;
            // Exact order also fixes the arguments of uniform substitution.
            if p.left != left || p.right != right || right.vars() & !left.vars() != 0 {
                return Err(format!("invalid reduction {label}"));
            }
            verified.push(Pattern {
                left,
                right,
                label: label.into(),
            });
        }
        let order = tables
            .rows(cases, ["first"])?
            .iter()
            .map(|[s]| idx(s))
            .collect::<Result<Vec<_>>>()?;
        if order != [0, 1] && order != [1, 0] {
            return Err("incomplete or duplicate cases".into());
        }
        let mut readings = HashMap::new();
        for [name, meaning] in tables.rows(obs, ["observer", "meaning"])? {
            if !matches!(meaning, "set" | "occurrence" | "group")
                || readings.insert(name.into(), meaning.into()).is_some()
            {
                return Err("invalid observer".into());
            }
        }
        Ok(Self {
            base,
            states,
            points,
            cuts,
            focus,
            order,
            rules: verified,
            readings,
            mark: mark
                .into_iter()
                .collect::<Option<_>>()
                .ok_or("incomplete boundary")?,
            pair: pair
                .into_iter()
                .collect::<Option<_>>()
                .ok_or("incomplete juxtaposition")?,
        })
    }
    pub fn reading(&self, name: &str) -> Result<&str> {
        self.readings
            .get(name)
            .map(String::as_str)
            .ok_or("unknown observer".into())
    }
    pub fn observe<T: Ord>(&self, name: &str, a: &[T], b: &[T]) -> Result<choice::Comparison> {
        choice::compare(self.reading(name)?, a, b)
    }
    pub fn indicate(&self, t: &T) -> Option<&str> {
        state(t).map(|i| self.states[i].as_str())
    }
    pub fn label(&self, marked: bool) -> &str {
        &self.states[usize::from(marked)]
    }
    // Inverse query is an iterator. A caller can stop after the first solution.
    pub fn precursors<'a>(
        &'a self,
        wanted: &str,
    ) -> Result<impl Iterator<Item = (&'a str, &'a str)> + 'a> {
        let k = self
            .states
            .iter()
            .position(|s| s == wanted)
            .ok_or("unknown state")?;
        Ok(self
            .pair
            .iter()
            .enumerate()
            .filter(move |(_, p)| p.0 == k)
            .map(|(i, _)| (self.states[i / 2].as_str(), self.states[i % 2].as_str())))
    }
    pub fn evaluate(&self, t: &T, find: &mut impl FnMut(u8) -> Option<bool>) -> Result<bool> {
        let mut bound = [None; 26];
        self.eval(t, &mut |x| {
            let slot = &mut bound[(x - b'a') as usize];
            if slot.is_none() {
                *slot = find(x)
            }
            *slot
        })
    }
    pub fn select<'a>(&'a self, t: &'a T) -> impl Iterator<Item = Result<&'a str>> + 'a {
        self.points.iter().filter_map(move |point| {
            let result = self.evaluate(t, &mut |role| {
                let (key, side) = self.focus.get(&role)?;
                Some(self.cuts[key][point] == *side)
            });
            match result {
                Ok(true) => Some(Ok(point.as_str())),
                Ok(false) => None,
                Err(e) => Some(Err(e)),
            }
        })
    }
    fn eval(&self, t: &T, find: &mut impl FnMut(u8) -> Option<bool>) -> Result<bool> {
        let eval = |a, find: &mut _| self.eval(a, find).map(usize::from);
        Ok(match t.as_ref() {
            Node::Variable(x) => find(*x).ok_or_else(|| format!("unbound {}", *x as char))?,
            Node::Blank => false,
            Node::Cross(a) => self.mark[eval(a, find)?].0 == 1,
            Node::Beside(a, b) => {
                let i = 2 * eval(a, find)?;
                if self.pair[i].0 == self.pair[i + 1].0 {
                    self.pair[i].0 == 1
                } else {
                    self.pair[i + eval(b, find)?].0 == 1
                }
            }
        })
    }
    pub(crate) fn simplify(&self, t: &T) -> P {
        use proof::{both, id};
        let mut p = match t.as_ref() {
            Node::Blank | Node::Variable(_) => return id(t),
            Node::Cross(a) => {
                let child = self.simplify(a);
                let value = state(&child.b);
                let under = child.cross();
                if let Some(i) = value {
                    return under.then(self.mark[i].1.clone());
                }
                under
            }
            Node::Beside(a, b) => {
                let left = self.simplify(a);
                let x = state(&left.b);
                // With an absorbing value use a proved reduction even when
                // the ignored operand still contains unbound variables.
                if let Some(i) = x {
                    if self.pair[2 * i].0 == self.pair[2 * i + 1].0
                        && state(b).is_none()
                        && b.vars() != 0
                    {
                        let top = j(&left.b, b);
                        if let Some(r) = self
                            .rules
                            .iter()
                            .filter_map(|r| r.apply(&top))
                            .find(|r| r.b == sign(self.pair[2 * i].0))
                        {
                            return left.right(b).then(r);
                        }
                    }
                }
                let right = self.simplify(b);
                let y = state(&right.b);
                let both = both(left, right);
                if let (Some(i), Some(k)) = (x, y) {
                    return both.then(self.pair[2 * i + k].1.clone());
                }
                both
            }
        };
        if let Some(r) = self.rules.iter().find_map(|r| r.apply(&p.b)) {
            p = p.then(r)
        }
        p
    }
}
