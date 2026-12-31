//! Parentheses belong to the notation of the object language. OntoG just
//! supplies the containing record and the ordinary named {form:a} slots.
use std::{fmt::Write, rc::Rc};

pub type T = Rc<Node>;
#[derive(Debug, Eq, PartialEq, Hash, Clone)]
pub enum Node {
    Blank,
    Variable(u8),
    Cross(T),
    Beside(T, T),
}
use Node::*;

pub fn e() -> T {
    Rc::new(Blank)
}
pub fn v(x: u8) -> T {
    Rc::new(Variable(x))
}
pub fn n(x: &T) -> T {
    Rc::new(Cross(x.clone()))
}
pub fn j(x: &T, y: &T) -> T {
    Rc::new(Beside(x.clone(), y.clone()))
}
pub fn one() -> T {
    n(&e())
}

impl Node {
    pub fn vars(&self) -> u32 {
        match self {
            Blank => 0,
            Variable(x) => 1 << (x - b'a'),
            Cross(a) => a.vars(),
            Beside(a, b) => a.vars() | b.vars(),
        }
    }
    pub fn mm(&self, out: &mut String) {
        match self {
            Blank => out.push_str("blank "),
            Variable(x) => {
                out.push(*x as char);
                out.push(' ')
            }
            Cross(a) => {
                out.push_str("cross ");
                a.mm(out)
            }
            Beside(a, b) => {
                out.push_str("beside ");
                a.mm(out);
                b.mm(out)
            }
        }
    }
    pub fn syntax(&self, out: &mut String) {
        match self {
            Blank => out.push_str("nil "),
            Variable(x) => write!(out, "v{} ", *x as char).unwrap(),
            Cross(a) => {
                a.syntax(out);
                out.push_str("mark ")
            }
            Beside(a, b) => {
                a.syntax(out);
                b.syntax(out);
                out.push_str("join ")
            }
        }
    }
}
pub fn variables(mask: u32) -> impl Iterator<Item = u8> {
    (b'a'..=b'z').filter(move |x| mask & (1 << (x - b'a')) != 0)
}
pub fn parse(text: &str) -> Result<T, String> {
    // The parser never expands a variable. Bound depth and width before
    // recursive operations on the syntax tree (including its destruction).
    let mut stack: Vec<Option<(T, usize)>> = vec![None];
    let mut rest = text.trim();
    while !rest.is_empty() {
        let mut ch = rest.chars().next().unwrap();
        rest = &rest[ch.len_utf8()..];
        if ch.is_whitespace() {
            continue;
        }
        if ch == '(' {
            if stack.len() >= 192 {
                return Err("nesting budget".into());
            }
            stack.push(None);
            continue;
        }
        if ch == '{' {
            let (role, tail) = rest
                .strip_prefix("form:")
                .and_then(|s| s.split_once('}'))
                .ok_or("expected {form:a}")?;
            if role.len() != 1 || !role.as_bytes()[0].is_ascii_lowercase() {
                return Err("single lower-case role expected".into());
            }
            ch = role.as_bytes()[0] as char;
            rest = tail;
        }
        let (t, d) = match ch {
            ')' if stack.len() > 1 => {
                let (t, d) = stack.pop().unwrap().unwrap_or_else(|| (e(), 0));
                (n(&t), d + 1)
            }
            'ε' => (e(), 0),
            'a'..='z' => (v(ch as u8), 0),
            _ => return Err(format!("unexpected form token {ch}")),
        };
        let slot = stack.last_mut().unwrap();
        let (term, depth) = if let Some((a, k)) = slot.take() {
            (j(&a, &t), k.max(d) + 1)
        } else {
            (t, d)
        };
        if depth >= 192 {
            return Err("term depth budget".into());
        }
        *slot = Some((term, depth));
    }
    if stack.len() != 1 {
        return Err("missing close".into());
    }
    Ok(stack.pop().unwrap().map(|p| p.0).unwrap_or_else(e))
}
pub fn replace(t: &T, x: u8, b: &T) -> T {
    match t.as_ref() {
        Variable(y) if x == *y => b.clone(),
        Cross(a) => n(&replace(a, x, b)),
        Beside(a, c) => j(&replace(a, x, b), &replace(c, x, b)),
        _ => t.clone(),
    }
}
