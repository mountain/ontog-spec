//! A certificate writer, never a verifier. Only the literal basis may declare
//! axioms. Even the rules for splitting a variable are derived here.
use crate::term::*;
use std::fmt::Write;
pub const BASIS: &str = include_str!("../proofs/basis.mm");

#[derive(Clone, Debug)]
pub struct P {
    pub a: T,
    pub b: T,
    pub steps: String,
}
pub fn rule(label: &str, args: &[&T], premises: &[&P], a: T, b: T) -> P {
    let mut steps = String::new();
    for x in args {
        x.syntax(&mut steps)
    }
    for p in premises {
        steps.push_str(&p.steps)
    }
    steps.push_str(label);
    steps.push(' ');
    P { a, b, steps }
}
pub fn id(a: &T) -> P {
    rule("id", &[a], &[], a.clone(), a.clone())
}
fn unit(a: &T) -> P {
    rule("unit", &[a], &[], j(a, &e()), a.clone())
}
fn swap(a: &T, b: &T) -> P {
    rule("swap", &[a, b], &[], j(a, b), j(b, a))
}
fn assoc(a: &T, b: &T, c: &T) -> P {
    rule("assoc", &[a, b, c], &[], j(&j(a, b), c), j(a, &j(b, c)))
}
fn j1(a: &T) -> P {
    rule("J1", &[a], &[], n(&j(&n(a), a)), e())
}
fn j2(a: &T, b: &T, c: &T) -> P {
    rule(
        "J2",
        &[a, b, c],
        &[],
        n(&j(&n(&j(a, c)), &n(&j(b, c)))),
        j(&n(&j(&n(a), &n(b))), c),
    )
}
pub fn both(p: P, q: P) -> P {
    rule(
        "both",
        &[&p.a, &p.b, &q.a, &q.b],
        &[&p, &q],
        j(&p.a, &q.a),
        j(&p.b, &q.b),
    )
}
impl P {
    pub fn rev(self) -> Self {
        rule(
            "sym",
            &[&self.a, &self.b],
            &[&self],
            self.b.clone(),
            self.a.clone(),
        )
    }
    pub fn then(self, p: P) -> Self {
        assert_eq!(self.b, p.a, "broken equational chain");
        if self.a == self.b {
            return p;
        }
        if p.a == p.b {
            return self;
        }
        rule(
            "trans",
            &[&self.a, &self.b, &p.b],
            &[&self, &p],
            self.a.clone(),
            p.b.clone(),
        )
    }
    pub fn cross(self) -> Self {
        rule(
            "under",
            &[&self.a, &self.b],
            &[&self],
            n(&self.a),
            n(&self.b),
        )
    }
    pub fn right(self, x: &T) -> Self {
        both(self, id(x))
    }
    pub fn left(self, x: &T) -> Self {
        both(id(x), self)
    }
    fn statement(&self) -> String {
        let mut out = "eq ".to_string();
        self.a.mm(&mut out);
        self.b.mm(&mut out);
        out
    }
    fn hyp(label: &str, a: T, b: T) -> Self {
        rule(label, &[], &[], a, b)
    }
    fn emit(&self, db: &mut String, label: &str, hyps: &[&P]) {
        if !hyps.is_empty() {
            db.push_str("${\n")
        }
        for p in hyps {
            writeln!(db, "  {}$e {}$.", p.steps, p.statement()).unwrap()
        }
        writeln!(db, "{label} $p {}$= {}$.", self.statement(), self.steps).unwrap();
        if !hyps.is_empty() {
            db.push_str("$}\n")
        }
    }
    pub fn save(self, db: &mut String, label: &str) -> Self {
        self.emit(db, label, &[]);
        let mut steps = String::new();
        for x in variables(self.a.vars() | self.b.vars()) {
            v(x).syntax(&mut steps)
        }
        steps.push_str(label);
        steps.push(' ');
        Self {
            a: self.a,
            b: self.b,
            steps,
        }
    }
}
fn lu(x: &T) -> P {
    rule("left-unit", &[x], &[], j(&e(), x), x.clone())
}
fn c1(x: &T) -> P {
    rule("reflect", &[x], &[], n(&n(x)), x.clone())
}
fn c2(x: &T, y: &T) -> P {
    rule("generate", &[x, y], &[], j(&n(&j(x, y)), y), j(&n(x), y))
}
fn pos(x: &T) -> P {
    rule("position-open", &[x], &[], j(&n(x), x), one())
}
fn c3(x: &T) -> P {
    rule("integrate", &[x], &[], j(&one(), x), one())
}
fn c5(x: &T) -> P {
    rule("iterate", &[x], &[], j(x, x), x.clone())
}
fn exchange(x: &T, y: &T, z: &T) -> P {
    assoc(x, y, z)
        .then(swap(y, z).left(x))
        .then(assoc(x, z, y).rev())
}
// (a + c) + g = (b + d) + g if a+g=b+g and c+g=d+g.
fn guarded_pair(p: P, q: P, g: &T) -> P {
    let (a, b) = ends(&p, g);
    let (c, d) = ends(&q, g);
    exchange(&a, &c, g)
        .then(p.right(&c))
        .then(exchange(&b, g, &c))
        .then(assoc(&b, &c, g))
        .then(q.left(&b))
        .then(assoc(&b, &d, g).rev())
}
fn ends(p: &P, g: &T) -> (T, T) {
    let side = |t: &T| match t.as_ref() {
        Node::Beside(x, y) if y == g => x.clone(),
        _ => panic!("bad guard"),
    };
    (side(&p.a), side(&p.b))
}
// Reconstruct x from its two guarded versions via J2 and J1.
fn combine(x: &T, g: &T) -> P {
    let ng = n(g);
    both(swap(x, g).cross(), swap(x, &ng).cross())
        .cross()
        .then(j2(g, &ng, x))
        .then(swap(&ng, &n(&ng)).cross().right(x))
        .then(j1(&ng).right(x))
        .then(lu(x))
}
pub fn foundation() -> String {
    let mut db = BASIS.to_owned();
    let (a, b, c, d, g) = (v(b'a'), v(b'b'), v(b'c'), v(b'd'), v(b'e'));
    let na = n(&a);
    let nb = n(&b);
    let da = n(&na);
    swap(&e(), &a).then(unit(&a)).save(&mut db, "left-unit");
    // Reflexion. Six steps in the plane, made explicit on an ordered tree.
    lu(&da)
        .rev()
        .then(j1(&na).rev().right(&da))
        .then(j2(&na, &a, &da).rev())
        .then(
            swap(&na, &da)
                .cross()
                .then(j1(&na))
                .right(&n(&j(&a, &da)))
                .cross(),
        )
        .then(lu(&n(&j(&a, &da))).cross())
        .then(swap(&a, &da).cross().cross())
        .then(unit(&n(&j(&da, &a))).rev().cross())
        .then(j1(&a).rev().left(&n(&j(&da, &a))).cross())
        .then(j2(&da, &na, &a))
        .then(j1(&da).right(&a))
        .then(lu(&a))
        .save(&mut db, "reflect");
    both(c1(&a).rev(), c1(&b).rev())
        .cross()
        .right(&b)
        .then(j2(&na, &nb, &b).rev())
        .then(j1(&b).left(&n(&j(&na, &b))).cross())
        .then(unit(&n(&j(&na, &b))).cross())
        .then(c1(&j(&na, &b)))
        .save(&mut db, "generate");
    c1(&j(&na, &a))
        .rev()
        .then(j1(&a).cross())
        .save(&mut db, "position-open");
    lu(&a)
        .rev()
        .cross()
        .right(&a)
        .then(c2(&e(), &a))
        .rev()
        .then(pos(&a))
        .save(&mut db, "integrate");
    swap(&a, &one()).then(c3(&a)).save(&mut db, "right-top");
    c1(&a)
        .rev()
        .right(&a)
        .then(c2(&na, &a).rev())
        .then(j1(&a).right(&a))
        .then(lu(&a))
        .save(&mut db, "iterate");
    // The arithmetic laws are theorems even in this algebra-only basis.
    c3(&one()).save(&mut db, "calling");
    c1(&e()).save(&mut db, "crossing");
    c5(&a).then(lu(&a).rev()).save(&mut db, "take-blank");
    swap(&a, &na)
        .then(pos(&a))
        .then(c3(&na).rev())
        .save(&mut db, "take-mark");
    let p = P::hyp("hc", j(&a, &c), j(&b, &c));
    c2(&a, &c)
        .rev()
        .then(p.clone().cross().right(&c))
        .then(c2(&b, &c))
        .emit(&mut db, "guard-mark", &[&p]);
    let p = P::hyp("hp", j(&a, &g), j(&b, &g));
    let q = P::hyp("hq", j(&c, &g), j(&d, &g));
    guarded_pair(p.clone(), q.clone(), &g).emit(&mut db, "guard-join", &[&p, &q]);
    let p = P::hyp("hl", j(&a, &c), j(&b, &c));
    let q = P::hyp("hr", j(&a, &n(&c)), j(&b, &n(&c)));
    combine(&a, &c)
        .rev()
        .then(both(p.clone().cross(), q.clone().cross()).cross())
        .then(combine(&b, &c))
        .emit(&mut db, "cases", &[&p, &q]);
    db
}

// Prove t + guard = t[x:=constant] + guard by structural induction.
pub fn guard(t: &T, x: u8, marked: bool) -> P {
    let atom = v(x);
    let g = if marked { n(&atom) } else { atom.clone() };
    if t.vars() & atom.vars() == 0 {
        return id(&j(t, &g));
    }
    match t.as_ref() {
        Node::Variable(_) => rule(
            if marked { "take-mark" } else { "take-blank" },
            &[&atom],
            &[],
            j(t, &g),
            j(&if marked { one() } else { e() }, &g),
        ),
        Node::Cross(a) => {
            let p = guard(a, x, marked);
            let (_, b) = ends(&p, &g);
            rule("guard-mark", &[a, &b, &g], &[&p], j(t, &g), j(&n(&b), &g))
        }
        Node::Beside(a, c) => {
            let p = guard(a, x, marked);
            let q = guard(c, x, marked);
            let (_, b) = ends(&p, &g);
            let (_, d) = ends(&q, &g);
            rule(
                "guard-join",
                &[a, &b, c, &d, &g],
                &[&p, &q],
                j(t, &g),
                j(&j(&b, &d), &g),
            )
        }
        Node::Blank => unreachable!(),
    }
}
