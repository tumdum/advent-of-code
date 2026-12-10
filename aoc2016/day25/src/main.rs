#[macro_use]
extern crate lazy_static;
use regex::Regex;
use std::io::BufRead;
use std::ops::Deref;

lazy_static! {
    static ref CPY_RE: Regex = Regex::new(r"cpy (.+) (.+)").unwrap();
    static ref INC_RE: Regex = Regex::new(r"inc (.+)").unwrap();
    static ref DEC_RE: Regex = Regex::new(r"dec (.+)").unwrap();
    static ref TGL_RE: Regex = Regex::new(r"tgl (.+)").unwrap();
    static ref OUT_RE: Regex = Regex::new(r"out (.+)").unwrap();
    static ref JNZ_RE: Regex = Regex::new(r"jnz (.+) (.+)").unwrap();
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Reg {
    A,
    B,
    C,
    D,
}
impl From<&str> for Reg {
    fn from(s: &str) -> Reg {
        match s {
            "a" => Reg::A,
            "b" => Reg::B,
            "c" => Reg::C,
            "d" => Reg::D,
            _ => panic!(),
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Loc {
    Direct(i64),
    Register(Reg),
}

impl From<&str> for Loc {
    fn from(s: &str) -> Loc {
        match s.parse::<i64>() {
            Ok(v) => Loc::Direct(v),
            _ => Loc::Register(s.into()),
        }
    }
}

#[derive(PartialEq, Debug, Clone)]
pub enum Op {
    Cpy { x: Loc, y: Reg },
    Inc { x: Reg },
    Dec { x: Reg },
    Jnz { x: Loc, y: Loc },
    Tgl { x: Reg },
    Out { x: Loc },
}

impl From<&str> for Op {
    fn from(s: &str) -> Op {
        if let Some(cap) = CPY_RE.captures(s) {
            return Op::Cpy {
                x: cap[1].into(),
                y: cap[2].into(),
            };
        }
        if let Some(cap) = INC_RE.captures(s) {
            return Op::Inc { x: cap[1].into() };
        }
        if let Some(cap) = DEC_RE.captures(s) {
            return Op::Dec { x: cap[1].into() };
        }
        if let Some(cap) = JNZ_RE.captures(s) {
            return Op::Jnz {
                x: cap[1].into(),
                y: cap[2].into(),
            };
        }
        if let Some(cap) = TGL_RE.captures(s) {
            return Op::Tgl { x: cap[1].into() };
        }
        if let Some(cap) = OUT_RE.captures(s) {
            return Op::Out { x: cap[1].into() };
        }
        unimplemented!()
    }
}

#[test]
fn parse() {
    assert_eq!(
        Op::Cpy {
            x: Loc::Direct(123),
            y: Reg::B
        },
        "cpy 123 b".into()
    );
    assert_eq!(Op::Inc { x: Reg::A }, "inc a".into());
    assert_eq!(Op::Dec { x: Reg::C }, "dec c".into());
    assert_eq!(
        Op::Jnz {
            x: Loc::Register(Reg::D),
            y: Loc::Direct(-54)
        },
        "jnz d -54".into()
    );
}

fn value(regs: &[i64; 4], l: &Loc) -> i64 {
    match l {
        Loc::Direct(v) => *v,
        Loc::Register(r) => regs[*r as usize],
    }
}

fn run(ops: &mut Vec<Op>, a: i64) -> Vec<i64> {
    let mut output = vec![];
    let mut regs = [a, 0, 0, 0];

    let mut ip: i64 = 0;
    while (0..ops.len() as i64).contains(&ip) {
        match ops[ip as usize].clone() {
            Op::Cpy { x, y } => {
                regs[y as usize] = value(&regs, &x);
                ip += 1;
            }
            Op::Inc { x } => {
                regs[x as usize] += 1;
                ip += 1;
            }
            Op::Dec { x } => {
                regs[x as usize] -= 1;
                ip += 1;
            }
            Op::Jnz { x, y } => {
                let v = value(&regs, &x);
                if v != 0 {
                    ip += value(&regs, &y);
                } else {
                    ip += 1;
                }
            }
            Op::Tgl { x } => {
                todo!()
                // let v = regs[x as usize];
                // let i = ip + v;

                // if (0..ops.len()).contains(&(i as usize)) {
                //     let new_instr = match &ops[i as usize] {
                //         Op::Cpy { x, y } => Op::Jnz {
                //             x: *x,
                //             y: Loc::Register(*y),
                //         },
                //         Op::Inc { x } => Op::Dec { x: *x },
                //         Op::Dec { x } => Op::Inc { x: *x },
                //         Op::Jnz { x, y } => Op::Cpy {
                //             x: *x,
                //             y: match y {
                //                 Loc::Direct(_) => todo!(),
                //                 Loc::Register(reg) => *reg,
                //             },
                //         },
                //         Op::Tgl { x } => Op::Inc { x: *x },
                //         Op::Out { x } => todo!(),
                //     };
                //     ops[i as usize] = new_instr;
                // }
                // ip += 1;
            }
            Op::Out { x } => {
                let v = value(&regs, &x);
                output.push(v);
                if output.len() == 1000 {
                    return output;
                }
                ip += 1;
            }
        }
    }

    unreachable!()
}

fn main() {
    let mut parts: Vec<Op> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| s.unwrap())
        .map(|s| s.deref().into())
        .collect();
    for i in 0.. {
        let output = run(&mut parts.clone(), i);
        if output.starts_with(&[0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]) {
            println!("{i}");
            break;
        }
    }
}
