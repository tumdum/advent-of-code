mod intcode;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Reg { J, T, A, B, C, D, E, F, G, H, I }

const RO : [Reg;9] = [A, B, C, D, E, F, G, H, I];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum AnyReg { Rw(Reg), Ro(Reg), }

impl AnyReg {
    fn reg(&self) -> Reg {
        match self {
            Rw(r) => r.clone(),
            Ro(r) => r.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Op { Add(AnyReg, AnyReg), Or(AnyReg, AnyReg), Not(AnyReg, AnyReg), }

impl Op {
    fn reg(&self) -> Vec<Reg> {
        match self {
            Add(a, b) => vec![a.reg(), b.reg()],
            Or(a, b)  => vec![a.reg(), b.reg()],
            Not(a, b) => vec![a.reg(), b.reg()],
        }
    }
}

fn regs(s: &[Op]) -> Vec<Reg> {
    s.iter().flat_map(|o| o.reg()).collect()
}

fn valid(s: &[Op]) -> bool {
    let regs = regs(s);
    let mut m = std::collections::HashMap::new();
    for r in &regs {
        *m.entry(r).or_insert(0) += 1;
    }
    for r in &RO {
        if *m.get(r).unwrap_or(&0) > 1 {
            return false;
        }
    }
    true
}

fn add(base: &[Op], new: &[Op]) -> Vec<Vec<Op>> {
    new.iter().map(|n| { let mut b = base.to_vec(); b.push(n.clone()); b }).collect()
}

fn generate(mut n: usize) -> std::collections::HashSet<Vec<Op>> {
    let all = all_ops();
    let mut current : std::collections::HashSet<Vec<Op>> = all_ops().iter().map(|o| vec![o.clone()]).collect();
    while n > 1 {
        n -= 1;
        current = current.iter().flat_map(|ops| add(&ops, &all)).filter(|o| valid(&o)).collect();
    }
    current
}

use Reg::*;
use AnyReg::*;
use Op::*;

const ALL_REGS : [AnyReg;11] = [Rw(J),Rw(T),Ro(A),Ro(B),Ro(C),Ro(D),Ro(E),Ro(F),Ro(G),Ro(H),Ro(I)];

fn all_ops() -> Vec<Op> {
    let mut ops = vec![];
    for rw in &[J, T] {
        for any in &ALL_REGS {
            ops.push(Add(any.clone(),Rw(rw.clone())));
            ops.push(Or(any.clone(),Rw(rw.clone())));
            ops.push(Not(any.clone(),Rw(rw.clone())));
        }
    }
    ops
}

fn main() {
    dbg!(all_ops().len());
    dbg!(generate(1).len());
    dbg!(generate(2).len());
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let prog = intcode::parse_from_str(&input);

    let script = "NOT A T\nOR T J\nNOT C T\nOR T J\nAND D J\nWALK\n";
    let mut score = 0;
    let mut in_data = script.chars();
    let input = || { in_data.next().map(|c| c as i128) };
    let output = |i: &intcode::Word| { if *i > 128 { score = *i; } };
    let p = intcode::Program::new(&prog);
    intcode::run_internal(p, input, output);
    dbg!(score);

    // (!a || !b || !c) && (d && (h || e))
    let script = r"NOT A T
NOT B J
OR T J
NOT C T
OR T J
NOT H T
NOT T T
OR E T
AND D J
AND T J
RUN
";
    let mut score = 0;
    let mut in_data = script.chars();
    let input = || { in_data.next().map(|c| c as i128) };
    let output = |i: &intcode::Word| { if *i > 128 { score = *i; } };
    let p = intcode::Program::new(&prog);
    intcode::run_internal(p, input, output);
    dbg!(score);
}
