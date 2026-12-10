#[macro_use]
extern crate lazy_static;
use std::collections::HashMap;
use regex::Regex;
use std::io::BufRead;
use std::ops::Deref;

#[derive(Clone, Debug, PartialEq, Hash, Eq)]
enum Wire {
    Name(String),
    Value(u16),
}
/// struct Wire(String);

impl From<&str> for Wire {
    fn from(s: &str) -> Wire {
        match s.parse::<u16>() {
            Ok(v) => Wire::Value(v),
            Err(_) => Wire::Name(s.into()),
        }
    }
}

lazy_static! {
    static ref LIT : Regex =
        Regex::new(r"(\d+)").unwrap();
    static ref LIT_WIRE : Regex =
        Regex::new(r"([a-z]+)").unwrap();
    static ref BIN_OP : Regex =
        Regex::new(r"(.+) ([A-Z]+) (.+)").unwrap();
    static ref NOT : Regex =
        Regex::new(r"NOT ([a-z]+)").unwrap();
    static ref INST : Regex =
        Regex::new(r"(.+) -> (.+)").unwrap();
}

#[derive(Clone, Debug, PartialEq, Hash, Eq)]
enum Expr {
    Lit(u16),
    Wire(Wire),
    And(Wire, Wire),
    Or(Wire, Wire),
    LShift(Wire, u16),
    RShift(Wire, u16),
    Not(Wire),
}

impl From<&str> for Expr {
    fn from(s: &str) -> Expr {
        if let Some(c) = BIN_OP.captures(s) {
            match &c[2] {
                "AND" => {
                    return Expr::And(c[1].into(), c[3].into());
                },
                "OR" => {
                    return Expr::Or(c[1].into(), c[3].into());
                },
                "LSHIFT" => {
                    return Expr::LShift(c[1].into(), c[3].parse().unwrap());
                },
                "RSHIFT" => {
                    return Expr::RShift(c[1].into(), c[3].parse().unwrap());
                },
                s => {
                    dbg!(s);
                    unimplemented!()
                }
            }
        }
        if let Some(c) = NOT.captures(s) {
            return Expr::Not(c[1].into());
        }
        if let Some(c) = LIT.captures(s) {
            return Expr::Lit(c[1].parse().unwrap())
        }
        if let Some(c) = LIT_WIRE.captures(s) {
            return Expr::Wire(c[1].into());
        }
        dbg!(s);
        unimplemented!()
    }
}

#[test]
fn expr_from() {
    assert_eq!(Expr::Lit(123), "123".into());
    assert_eq!(Expr::And(Wire("ab".into()), Wire("b".into())), "ab AND b".into());
    assert_eq!(Expr::Or(Wire("c".into()), Wire("d".into())), "c OR d".into());
    assert_eq!(Expr::LShift(Wire("e".into()), 4), "e LSHIFT 4".into());
    assert_eq!(Expr::RShift(Wire("f".into()), 8), "f RSHIFT 8".into());
    assert_eq!(Expr::Not(Wire("g".into())), "NOT g".into());
}

#[derive(Clone, Debug, PartialEq, Hash, Eq)]
struct Instruction {
    expr: Expr,
    dest: Wire,
}

impl From<&str> for Instruction {
    fn from(s: &str) -> Instruction {
        let cap = INST.captures(s).unwrap();
        Instruction{expr: cap[1].into(), dest: cap[2].into()}
    }
}

#[test]
fn inst_from() {
    assert_eq!(Instruction{expr: Expr::And(Wire("a".into()), Wire("b".into())), dest: Wire("c".into())},
        "a AND b -> c".into());
}

#[derive(Clone, Debug, PartialEq, Hash, Eq)]
enum Either {
    Expr(Expr),
    Value(u16),
}

fn eval(mut state: &mut HashMap<Wire, Either>, start: &Wire) -> u16 {
    if let Wire::Value(n) = start {
        return *n;
    }
    let value : Either = state.get(start).unwrap().clone();
    match value {
        Either::Value(n) => { 
            state.insert(start.clone(), Either::Value(n));
            return n;
        }
        Either::Expr(e) => {
            use Expr::*;
            match e {
                Lit(n) => { 
                    state.insert(start.clone(), Either::Value(n));
                    return n;
                }
                Wire(w) => {
                    let val = eval(&mut state, &w);
                    state.insert(start.clone(), Either::Value(val));
                    return val;
                }
                And(l, r) => {
                    let lv = eval(&mut state, &l);
                    let rv = eval(&mut state, &r);
                    let val = lv & rv;
                    state.insert(start.clone(), Either::Value(val));
                    return val
                }
                Or(l, r) => {
                    let lv = eval(&mut state, &l);
                    let rv = eval(&mut state, &r);
                    let val = lv | rv;
                    state.insert(start.clone(), Either::Value(val));
                    return val
                }
                LShift(l, r) => {
                    let lv = eval(&mut state, &l);
                    let val = lv << r;
                    state.insert(start.clone(), Either::Value(val));
                    return val
                }
                RShift(l, r) => {
                    let lv = eval(&mut state, &l);
                    let val = lv >> r;
                    state.insert(start.clone(), Either::Value(val));
                    return val
                }
                Not(w) => {
                    let wv = eval(&mut state, &w);
                    let val = !wv;
                    state.insert(start.clone(), Either::Value(val));
                    return val
                }
                _ => unimplemented!()
            }
        },
    };
    println!("{:?}", state);
    unimplemented!()
}

fn main() {
    let all : Vec<Instruction> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| s.unwrap())
        .map(|s| s.deref().into())
        .collect();
    let mut map = HashMap::new();
    for inst in all {
        map.insert(inst.dest, Either::Expr(inst.expr));
    }
    let mut state = map.clone();
    let aval = dbg!(eval(&mut state, &Wire::Name("a".into())));
    map.insert(Wire::Name("b".into()), Either::Value(aval));
    let mut state = map.clone();
    let aval = dbg!(eval(&mut state, &Wire::Name("a".into())));
}
