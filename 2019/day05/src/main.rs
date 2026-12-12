use std::io::BufRead;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Mode { Im, Pos }

#[derive(Debug, PartialEq, Clone, Copy)]
enum Instr {
    Add{a: Mode, b: Mode},
    Mul{a: Mode, b: Mode},
    Input,
    Output{dest: Mode},
    JumpIfTrue{test: Mode, target: Mode},
    JumpIfFalse{test: Mode, target: Mode},
    Less{l: Mode, r: Mode},
    Eq{l: Mode, r: Mode},
    Halt,
}

fn parse_modes(mut i: i64, count: usize) -> Vec<Mode> {
    let mut v = vec![];
    for _ in 0..count {
        if i % 10 == 0 {
            v.push(Mode::Pos);
        } else {
            v.push(Mode::Im);
        }
        i = i / 10;
    }
    v
}

#[test]
fn parse_modes_test() {
    use Mode::*;
    assert_eq!(vec![Pos], parse_modes(0, 1));
    assert_eq!(vec![Im], parse_modes(1, 1));
    assert_eq!(vec![Im,Pos,Pos], parse_modes(1, 3));
    assert_eq!(vec![Pos,Pos,Pos], parse_modes(0, 3));
    assert_eq!(vec![Im,Pos,Im,Pos,Pos], parse_modes(101, 5));
}

fn get_value(val: i64, prog: &[i64], mode: &Mode) -> i64 {
    match mode {
        Mode::Im => val,
        Mode::Pos => prog[val as usize],
    }
}

impl Instr {
    fn parse(i: i64) -> Instr {
        let op = i % 100;
        let modes = i / 100;
        match op {
            99 => Instr::Halt,
            1 => {
                let m = parse_modes(modes, 2);
                Instr::Add{a: m[0], b: m[1]}
            },
            2 => {
                let m = parse_modes(modes, 2);
                Instr::Mul{a: m[0], b: m[1]}
            },
            3 => {
                Instr::Input
            }
            4 => {
                let m = parse_modes(modes, 1);
                Instr::Output{dest: m[0]}
            }
            5 => {
                let m = parse_modes(modes, 2);
                Instr::JumpIfTrue{test: m[0], target: m[1]}
            }
            6 => {
                let m = parse_modes(modes, 2);
                Instr::JumpIfFalse{test: m[0], target: m[1]}
            }
            7 => {
                let m = parse_modes(modes, 2);
                Instr::Less{l: m[0], r: m[1]}
            },
            8 => {
                let m = parse_modes(modes, 2);
                Instr::Eq{l: m[0], r: m[1]}
            },
            _ => {
                unreachable!()
            }
        }
    }

    fn eval(&self, pc: usize, prog: &mut [i64], input: i64, output: &mut Vec<i64>) -> usize {
        match self {
            Instr::Add{a, b} => {
                let av = get_value(prog[pc+1], &prog, a);
                let bv = get_value(prog[pc+2], &prog, b);
                let dest = prog[pc+3] as usize;
                prog[dest] = av + bv;
                pc + 4
            },
            Instr::Mul{a, b} => {
                let av = get_value(prog[pc+1], &prog, a);
                let bv = get_value(prog[pc+2], &prog, b);
                let dest = prog[pc+3] as usize;
                prog[dest] = av * bv;
                pc + 4
            },
            Instr::Input => {
                prog[prog[pc+1] as usize] = input;
                pc + 2
            },
            Instr::Output{dest} => {
                let val = get_value(prog[pc+1], &prog, dest);
                output.push(val);
                pc + 2
            },
            Instr::JumpIfTrue{test, target} => {
                let test = get_value(prog[pc+1], &prog, test);
                if test != 0 {
                    get_value(prog[pc+2], &prog, target) as usize
                } else {
                    pc + 3
                }
            },
            Instr::JumpIfFalse{test, target} => {
                let test = get_value(prog[pc+1], &prog, test);
                if test == 0 {
                    get_value(prog[pc+2], &prog, target) as usize
                } else {
                    pc + 3
                }
            },
            Instr::Less{l, r} => {
                let lv = get_value(prog[pc+1], &prog, l);
                let rv = get_value(prog[pc+2], &prog, r);
                let resultv = get_value(prog[pc+3], &prog, &Mode::Im) as usize;
                prog[resultv] = if lv < rv { 1 } else { 0 };
                pc + 4
            },
            Instr::Eq{l, r} => {
                let lv = get_value(prog[pc+1], &prog, l);
                let rv = get_value(prog[pc+2], &prog, r);
                let resultv = get_value(prog[pc+3], &prog, &Mode::Im) as usize;
                prog[resultv] = if lv == rv { 1 } else { 0 };
                pc + 4
            },
            Instr::Halt => unimplemented!(),
        }
    }
}

fn run(mut prog: Vec<i64>, input: i64) -> (Vec<i64>, Vec<i64>) {
    let mut pc = 0;
    let mut out = vec![];
    loop {
        let op = Instr::parse(prog[pc]);
        match op {
            Instr::Halt => break,
            op => {
                pc = op.eval(pc, &mut prog, input, &mut out);
            }
        }
    }
    (prog, out)
}

#[test]
fn run_test() {
    assert_eq!(vec![2,0,0,0,99], run(vec![1,0,0,0,99], 1).0);
    assert_eq!(vec![2,3,0,6,99], run(vec![2,3,0,3,99], 1).0);
    assert_eq!(vec![2,4,4,5,99,9801], run(vec![2,4,4,5,99,0], 1).0);
    assert_eq!(vec![30,1,1,4,2,5,6,0,99], run(vec![1,1,1,4,99,5,6,0,99], 1).0);
    assert_eq!(vec![1002,4,3,4,99], run(vec![1002,4,3,4,33], 1).0);
    assert_eq!(vec![5432], run(vec![3,0,4,0,99], 5432).1);

    assert_eq!(vec![1], run(vec![3,9,8,9,10,9,4,9,99,-1,8], 8).1);
    assert_eq!(vec![0], run(vec![3,9,8,9,10,9,4,9,99,-1,8], 9).1);
    assert_eq!(vec![0], run(vec![3,9,8,9,10,9,4,9,99,-1,8], 7).1);

    assert_eq!(vec![1], run(vec![3,9,7,9,10,9,4,9,99,-1,8], 7).1);
    assert_eq!(vec![1], run(vec![3,9,7,9,10,9,4,9,99,-1,8], 6).1);
    assert_eq!(vec![0], run(vec![3,9,7,9,10,9,4,9,99,-1,8], 8).1);
    assert_eq!(vec![0], run(vec![3,9,7,9,10,9,4,9,99,-1,8], 9).1);

    assert_eq!(vec![1], run(vec![3,3,1108,-1,8,3,4,3,99], 8).1);
    assert_eq!(vec![0], run(vec![3,3,1108,-1,8,3,4,3,99], 7).1);
    assert_eq!(vec![0], run(vec![3,3,1108,-1,8,3,4,3,99], 9).1);

    assert_eq!(vec![1], run(vec![3,3,1107,-1,8,3,4,3,99], 6).1);
    assert_eq!(vec![1], run(vec![3,3,1107,-1,8,3,4,3,99], 7).1);
    assert_eq!(vec![0], run(vec![3,3,1107,-1,8,3,4,3,99], 8).1);
    assert_eq!(vec![0], run(vec![3,3,1107,-1,8,3,4,3,99], 9).1);

    assert_eq!(vec![0], run(vec![3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9], 0).1);
    assert_eq!(vec![1], run(vec![3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9], 1).1);
    assert_eq!(vec![1], run(vec![3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9], 2).1);

    assert_eq!(vec![0], run(vec![3,3,1105,-1,9,1101,0,0,12,4,12,99,1], 0).1);
    assert_eq!(vec![1], run(vec![3,3,1105,-1,9,1101,0,0,12,4,12,99,1], 1).1);
    assert_eq!(vec![1], run(vec![3,3,1105,-1,9,1101,0,0,12,4,12,99,1], 2).1);
}

#[test]
fn test_large() {
    let prog = vec![
        3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,
        1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,
        999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99];
    assert_eq!(vec![999],  run(prog.clone(), 6).1);
    assert_eq!(vec![999],  run(prog.clone(), 7).1);
    assert_eq!(vec![1000], run(prog.clone(), 8).1);
    assert_eq!(vec![1001], run(prog.clone(), 9).1);
    assert_eq!(vec![1001], run(prog.clone(), 10).1);
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Address(usize);

#[derive(Debug, PartialEq, Clone, Copy)]
enum Operand {
    Im(i64),
    Mem(Address),
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Code {
    Add{a: Operand, b: Operand, dest: Address},
    Mul{a: Operand, b: Operand, dest: Address},
    Input{dest: Address},
    Output{source: Operand},
    JumpIfTrue{test: Operand, target: Operand},
    JumpIfFalse{test: Operand, target: Operand},
    Less{l: Operand, r: Operand, dest: Address},
    Eq{l: Operand, r: Operand, dest: Address},
    Halt,
}

fn oper(id: usize, prog: &[i64], modes: &[Mode]) -> Operand {
    let val = prog[id];
    let mode = modes[id-1];
    match mode {
        Mode::Im => Operand::Im(val),
        Mode::Pos => Operand::Mem(Address(val as usize)),
    }
}

impl Code {
    fn parse_next(input: &[i64]) -> (Code, &[i64]) {
        let opcode = input[0] % 100;
        let modes = opcode / 100;
        match opcode {
            1 => {
                let m = parse_modes(modes, 2);
                (Code::Add{
                    a: oper(1, &input, &m),
                    b: oper(2, &input, &m),
                    dest: Address(input[3] as usize)
                }, &input[4..])
            },
            2 => {
                let m = parse_modes(modes, 2);
                (Code::Mul{
                    a: oper(1, &input, &m),
                    b: oper(2, &input, &m),
                    dest: Address(input[3] as usize)
                }, &input[4..])
            },
            3 =>  {
                (Code::Input{dest: Address(input[1] as usize)}, &input[2..])
            },
            4 => {
                let m = parse_modes(modes, 1);
                (Code::Output{source: oper(1, &input, &m)}, &input[2..])
            },
            5 => {
                let m = parse_modes(modes, 2);
                (Code::JumpIfTrue{
                    test: oper(1, &input, &m),
                    target: oper(2, &input, &m),
                }, &input[3..])
            },
            6 => {
                let m = parse_modes(modes, 2);
                (Code::JumpIfFalse{
                    test: oper(1, &input, &m),
                    target: oper(2, &input, &m),
                }, &input[3..])
            },
            7 => {
                let m = parse_modes(modes, 2);
                (Code::Less{
                    l: oper(1, &input, &m),
                    r: oper(2, &input, &m),
                    dest: Address(input[3] as usize),
                }, &input[4..])
            },
            8 => {
                let m = parse_modes(modes, 2);
                (Code::Eq{
                    l: oper(1, &input, &m),
                    r: oper(2, &input, &m),
                    dest: Address(input[3] as usize)
                }, &input[4..])
            },
            99 => (Code::Halt, &input[1..]),
            e => { 
                dbg!((e, input[0]));
                unimplemented!()
            }
        }
    }

    fn parse_all(mut input: &[i64]) -> Vec<Code> {
        let mut ret = vec![];
        while input.len() > 0 {
            let (code, rest) = Code::parse_next(&input);
            ret.push(code);
            input = rest;
        }
        ret
    }
}

#[test]
fn code_parse_next() {
    assert_eq!(Code::Add{
        a: Operand::Mem(Address(9)), 
        b: Operand::Mem(Address(10)),
        dest: Address(3)},
        Code::parse_next(&vec![1,9,10,3]).0);
    assert_eq!(Code::Mul{
        a: Operand::Mem(Address(3)), 
        b: Operand::Mem(Address(11)),
        dest: Address(0)},
        Code::parse_next(&vec![2,3,11,0]).0);
    assert_eq!(Code::Halt, Code::parse_next(&vec![99]).0);
    assert_eq!(vec![
                    Code::Add{
                        a: Operand::Mem(Address(9)), 
                        b: Operand::Mem(Address(10)),
                        dest: Address(3)
                    },
                    Code::Mul{
                        a: Operand::Mem(Address(3)), 
                        b: Operand::Mem(Address(11)),
                        dest: Address(0)
                    },
                    Code::Halt
                    ],
               Code::parse_all(&vec![1,9,10,3,2,3,11,0,99]));
    let prog = vec![
        3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,
        1106,0,36,1002,21,125,20,4,20,1105,1,46,104,
        999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,99];
    Code::parse_all(&prog);
}

fn main() {
    let prog : Vec<_> = std::io::BufReader::new(std::io::stdin())
        .split(',' as u8)
        .map(|l| String::from_utf8(l.unwrap()).unwrap().trim().to_owned().parse().unwrap())
        .collect();
    let after = run(prog.clone(), 1);
    println!("{:?}", after.1);
    let after = run(prog.clone(), 5);
    println!("{:?}", after.1);
}
