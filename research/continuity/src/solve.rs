//! The user program supplies observations, changes, transition rules and
//! inheritance choices separately. A history has one batch event per stage.
use super::{
    fixtures::{Row, Snapshot},
    profile::{Ports, Schema},
    Map, Result, Set,
};
use std::collections::btree_map::Entry;

pub type Transport = Vec<usize>;

fn get<'a>(r: &'a Row, k: &str) -> Result<&'a str> {
    r.fields
        .get(k)
        .map(String::as_str)
        .ok_or_else(|| format!("unavailable feature {k}"))
}

// Local positions only address the result. Field transformations act on
// readings, never on row IDs. The restricted fragment requires unique lifts.
pub fn lift(
    s: &Schema,
    ports: &Ports,
    old: &Snapshot,
    new: &Snapshot,
) -> Result<Option<Transport>> {
    if old.len() != new.len() || old.is_empty() {
        return Err("requires equal nonempty batches".into());
    }
    let mut lookup = Map::new();
    for (j, r) in new.iter().enumerate() {
        let key = ports
            .iter()
            .map(|&(_, _, out)| get(r, out))
            .collect::<Result<Vec<_>>>()?;
        if lookup.insert(key, j).is_some() {
            return Err("unsupported ambiguous output key".into());
        }
    }
    let images = old
        .iter()
        .map(|r| {
            let key = ports
                .iter()
                .map(|&(input, rule, _)| s.rewrite(rule, get(r, input)?))
                .collect::<Result<Vec<_>>>()?;
            Ok(lookup.get(&key).copied())
        })
        .collect::<Result<Vec<_>>>()?;
    let Some(map) = images.into_iter().collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    if map.iter().collect::<Set<_>>().len() != new.len() {
        return Ok(None);
    }
    Ok(Some(map))
}

fn then(first: &[usize], next: &[usize]) -> Transport {
    first.iter().map(|&i| next[i]).collect()
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct State<'a> {
    pub control: &'a str,
    pub signal: Option<&'a str>,
    pub origin: Transport,         // computational provenance even after a copy
    pub middle: Option<Transport>, // surviving t0 -> t1 links
    pub alive: bool,
}

#[derive(Debug, Clone)]
pub struct Evidence {
    pub count: u128,
    pub example: String,
}
pub struct Answer<'a> {
    pub states: Map<State<'a>, Evidence>,
    pub peak: usize,
    pub n: usize,
}
impl Answer<'_> {
    pub fn total(&self) -> Result<u128> {
        self.states.values().try_fold(0u128, |a, x| {
            a.checked_add(x.count)
                .ok_or_else(|| "count overflow".to_owned())
        })
    }
    pub fn maps(&self, at: At) -> Set<Option<&[usize]>> {
        self.states.keys().map(|st| st.read(at)).collect()
    }
    // Support for each pair among *complete* histories, including suffix constraints.
    pub fn edges(&self, at: At) -> Vec<Vec<u128>> {
        let mut counts = vec![vec![0u128; self.n]; self.n];
        for (st, ev) in &self.states {
            if let Some(p) = st.read(at) {
                for (i, &j) in p.iter().enumerate() {
                    counts[i][j] += ev.count
                }
            }
        }
        counts
    }
    pub fn stats(&self, at: At) -> (usize, usize) {
        let total = self.total().expect("total checked before reporting");
        let mut forced = 0;
        let mut possible = 0;
        for m in self.edges(at).into_iter().flatten() {
            forced += usize::from(m > 0 && m == total);
            possible += usize::from(m > 0);
        }
        (forced, possible)
    }
}
#[derive(Clone, Copy)]
pub enum At {
    Middle,
    End,
    Origin,
}
impl State<'_> {
    pub fn read(&self, at: At) -> Option<&[usize]> {
        match at {
            At::Middle => self.middle.as_deref(),
            At::End => self.alive.then_some(&self.origin),
            At::Origin => Some(&self.origin),
        }
    }
}

pub fn solve<'a>(
    s: &'a Schema<'a>,
    data: &Map<&str, Snapshot>,
    [route, policy, bridge, log]: [&str; 4],
) -> Result<Answer<'a>> {
    let visits = s
        .routes
        .get(route)
        .ok_or("missing route")?
        .iter()
        .map(|name| {
            data.get(name)
                .ok_or_else(|| format!("missing snapshot {name}"))
        })
        .collect::<Result<Vec<_>>>()?;
    if !(2..=129).contains(&visits.len()) {
        return Err("expected 1..128 steps".into());
    }
    let n = visits[0].len();
    if !(1..=256).contains(&n) {
        return Err("unsupported batch size".into());
    }
    let machine = s
        .machines
        .get(policy)
        .ok_or("unknown transition relation")?;
    let actions = s.actions.get(route).ok_or("missing actions")?;
    let fates = s.policies.get(bridge).ok_or("missing inheritance")?;
    if !machine.contains_key("start") {
        return Err("missing start state".into());
    }
    for outgoing in machine.values() {
        for letter in outgoing.keys() {
            if !actions.contains_key(letter) {
                return Err(format!("unavailable event {letter} for {route}"));
            }
        }
    }
    let probe = if log == "none" {
        None
    } else {
        Some(s.probes.get(log).ok_or("unknown probe")?)
    };
    let signal = if let Some((_, samples)) = probe {
        if samples.keys().any(|&k| k >= visits.len()) {
            return Err("probe outside route".into());
        }
        Some(*samples.get(&0).ok_or("probe needs an input")?)
    } else {
        None
    };
    let init = State {
        control: "start",
        signal,
        origin: (0..n).collect(),
        middle: None,
        alive: true,
    };
    let mut states = Map::from([(
        init,
        Evidence {
            count: 1,
            example: String::new(),
        },
    )]);
    let mut peak = 1;
    for (step, pair) in visits.windows(2).enumerate() {
        let mut next = Map::new();
        let mut cache = Map::new();
        for (st, ev) in states {
            let Some(available) = machine.get(st.control) else {
                continue;
            };
            for (&event, &control) in available {
                let name = actions[event];
                let fields = &s.ports[name];
                // The calibration signal passes through the very same port
                // as ordinary data. It contains no subject or record name.
                let signal = if let Some((k, obs)) = probe {
                    let (_, rule, _) = fields
                        .iter()
                        .find(|(a, _, b)| a == k && b == k)
                        .ok_or("no such probe channel")?;
                    let y = s.rewrite(rule, st.signal.unwrap())?;
                    if obs.get(&(step + 1)).is_some_and(|x| *x != y) {
                        continue;
                    }
                    Some(y)
                } else {
                    None
                };
                let map = match cache.entry(name) {
                    Entry::Vacant(v) => v.insert(lift(s, fields, pair[0], pair[1])?),
                    Entry::Occupied(o) => o.into_mut(),
                };
                let Some(map) = map.as_ref() else { continue };
                let origin = then(&st.origin, map);
                for &carry in fates {
                    let alive = st.alive && carry;
                    let middle = if step == 0 {
                        alive.then(|| origin.clone())
                    } else {
                        st.middle.clone()
                    };
                    let key = State {
                        control,
                        signal,
                        origin: origin.clone(),
                        middle,
                        alive,
                    };
                    let cell = next.entry(key).or_insert_with(|| Evidence {
                        count: 0,
                        example: format!(
                            "{}{}{}{}",
                            ev.example,
                            if step == 0 { "" } else { " " },
                            event,
                            if carry { "+" } else { "-" }
                        ),
                    });
                    cell.count = cell.count.checked_add(ev.count).ok_or("count overflow")?;
                    if next.len() > 50000 {
                        return Err("state budget exhausted".into());
                    }
                }
            }
        }
        peak = peak.max(next.len());
        states = next;
        if states.is_empty() {
            break;
        }
    }
    let answer = Answer { states, peak, n };
    answer.total()?;
    Ok(answer)
}
