use std::collections::VecDeque;
use std::cell::RefCell;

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

fn get_value(val: i64, prog: &[i64], mode: &Mode) -> i64 {
    match mode {
        Mode::Im => val,
        Mode::Pos => prog[val as usize],
    }
}

enum EvalResult {
    NewPc(usize),
    NeedMoreInput,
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

    fn eval<Input: FnMut()->Option<i64>, Output: FnMut(&i64)->()>(
        &self, 
        pc: usize, 
        prog: &mut [i64], 
        input: &mut Input,
        output: &mut Output
    ) -> EvalResult {
        match self {
            Instr::Add{a, b} => {
                let av = get_value(prog[pc+1], &prog, a);
                let bv = get_value(prog[pc+2], &prog, b);
                prog[prog[pc+3] as usize] = av + bv;
                EvalResult::NewPc(pc + 4)
            },
            Instr::Mul{a, b} => {
                let av = get_value(prog[pc+1], &prog, a);
                let bv = get_value(prog[pc+2], &prog, b);
                prog[prog[pc+3] as usize] = av * bv;
                EvalResult::NewPc(pc + 4)
            },
            Instr::Input => {
                match input() {
                    None => EvalResult::NeedMoreInput,
                    Some(input) => {
                        prog[prog[pc+1] as usize] = input;
                        EvalResult::NewPc(pc + 2)
                    }
                }
            },
            Instr::Output{dest} => {
                output(&get_value(prog[pc+1], &prog, dest));
                EvalResult::NewPc(pc + 2)
            },
            Instr::JumpIfTrue{test, target} => {
                let test = get_value(prog[pc+1], &prog, test);
                EvalResult::NewPc(if test != 0 {
                    get_value(prog[pc+2], &prog, target) as usize
                } else {
                    pc + 3
                })
            },
            Instr::JumpIfFalse{test, target} => {
                let test = get_value(prog[pc+1], &prog, test);
                EvalResult::NewPc(if test == 0 {
                    get_value(prog[pc+2], &prog, target) as usize
                } else {
                    pc + 3
                })
            },
            Instr::Less{l, r} => {
                let lv = get_value(prog[pc+1], &prog, l);
                let rv = get_value(prog[pc+2], &prog, r);
                let resultv = get_value(prog[pc+3], &prog, &Mode::Im) as usize;
                prog[resultv] = if lv < rv { 1 } else { 0 };
                EvalResult::NewPc(pc + 4)
            },
            Instr::Eq{l, r} => {
                let lv = get_value(prog[pc+1], &prog, l);
                let rv = get_value(prog[pc+2], &prog, r);
                let resultv = get_value(prog[pc+3], &prog, &Mode::Im) as usize;
                prog[resultv] = if lv == rv { 1 } else { 0 };
                EvalResult::NewPc(pc + 4)
            },
            Instr::Halt => unimplemented!(),
        }
    }
}

enum RunResult {
    End{prog: Vec<i64>},
    NeedMoreInput{pc: usize, prog: Vec<i64>},
}

fn run(prog: Vec<i64>, mut input: VecDeque<i64>) -> (Vec<i64>, Vec<i64>) {
    let mut out = vec![];
    let input = || input.pop_front();
    let output = |i: &i64| out.push(*i);
    match run_internal(0, prog, input, output) {
        RunResult::End{prog} => (prog, out),
        _ => unimplemented!(),
    }
}

fn run_internal<Input: FnMut()->Option<i64>, Output: FnMut(&i64)->()>(
    mut pc: usize,
    mut prog: Vec<i64>, 
    mut input: Input,
    mut output: Output,
) -> RunResult {
    loop {
        match Instr::parse(prog[pc]) {
            Instr::Halt => break,
            op => {
                pc = match op.eval(pc, &mut prog, &mut input, &mut output) {
                    EvalResult::NewPc(npc) => npc,
                    EvalResult::NeedMoreInput => {
                        return RunResult::NeedMoreInput{pc: pc, prog: prog};
                    }
                };
            }
        }
    }
    RunResult::End{prog: prog}
}

fn thruster(prog: &[i64], phases: &[i64]) -> i64 {
    let mut input : i64 = 0;
    for phase in phases {
        input = run(prog.to_vec(), [*phase, input].into_iter().cloned().collect()).1[0];
    }
    input
}

fn thruster_with_feedback(prog: &[i64], phases: &[i64]) -> i64 {
    let mut progs : Vec<Vec<i64>> = [prog.to_vec()].into_iter().cycle().take(phases.len()).cloned().collect();
    let mut pcs : Vec<usize> = [0].into_iter().cycle().take(phases.len()).cloned().collect();
    let mut alive : Vec<bool> = [true].into_iter().cycle().take(phases.len()).cloned().collect();
    let chans : Vec<RefCell<VecDeque<i64>>> = phases.iter().map(|p| RefCell::new([*p].iter().cloned().collect())).collect();
    chans[0].borrow_mut().push_back(0);

    for current in (0..progs.len()).cycle() {
        if !alive[current] {
            break;
        }
        let next = (current+1)%progs.len();
        let input = || chans[current].borrow_mut().pop_front();
        let output = |i: &i64| chans[next].borrow_mut().push_back(*i);
        match run_internal(pcs[current], progs[current].clone(), input, output) {
            RunResult::End{prog: _} => { alive[current] = false; }
            RunResult::NeedMoreInput{pc, prog} => {
                progs[current] = prog;
                pcs[current] = pc;
            }
        }
    }
    let ret = chans[0].borrow_mut().pop_front().unwrap();
    ret
}

fn find_max_aux<F: Fn(&[i64],&[i64])->i64>(phases: &[i64], prog: &[i64], f: F) -> i64 {
    use itertools::Itertools;

    let phases_len = phases.len();
    phases
        .into_iter()
        .cloned()
        .permutations(phases_len)
        .map(|p| f(prog, &p))
        .max()
        .unwrap()
}

fn find_max(prog: &[i64]) -> i64 {
    find_max_aux(&[4,3,2,1,0], prog, thruster)
}

fn find_max_with_feedback(prog: &[i64]) -> i64 {
    find_max_aux(&[5,6,7,8,9], prog, thruster_with_feedback)
}

fn parse_from_str(s: &str) -> Vec<i64> {
    s.split(",").map(|l| l.trim().to_owned().parse().unwrap()).collect()
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let prog = parse_from_str(&input);

    dbg!(find_max(&prog));
    dbg!(find_max_with_feedback(&prog));
}

#[cfg(test)]
fn deque(i: i64) -> VecDeque<i64> {
    vec![i].into_iter().collect()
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

#[test]
fn run_test() {
    assert_eq!(vec![2,0,0,0,99], run(vec![1,0,0,0,99], deque(1)).0);
    assert_eq!(vec![2,3,0,6,99], run(vec![2,3,0,3,99], deque(1)).0);
    assert_eq!(vec![2,4,4,5,99,9801], run(vec![2,4,4,5,99,0], deque(1)).0);
    assert_eq!(vec![30,1,1,4,2,5,6,0,99], run(vec![1,1,1,4,99,5,6,0,99], deque(1)).0);
    assert_eq!(vec![1002,4,3,4,99], run(vec![1002,4,3,4,33], deque(1)).0);
    assert_eq!(vec![5432], run(vec![3,0,4,0,99], deque(5432)).1);

    assert_eq!(vec![1], run(vec![3,9,8,9,10,9,4,9,99,-1,8], deque(8)).1);
    assert_eq!(vec![0], run(vec![3,9,8,9,10,9,4,9,99,-1,8], deque(9)).1);
    assert_eq!(vec![0], run(vec![3,9,8,9,10,9,4,9,99,-1,8], deque(7)).1);

    assert_eq!(vec![1], run(vec![3,9,7,9,10,9,4,9,99,-1,8], deque(7)).1);
    assert_eq!(vec![1], run(vec![3,9,7,9,10,9,4,9,99,-1,8], deque(6)).1);
    assert_eq!(vec![0], run(vec![3,9,7,9,10,9,4,9,99,-1,8], deque(8)).1);
    assert_eq!(vec![0], run(vec![3,9,7,9,10,9,4,9,99,-1,8], deque(9)).1);

    assert_eq!(vec![1], run(vec![3,3,1108,-1,8,3,4,3,99], deque(8)).1);
    assert_eq!(vec![0], run(vec![3,3,1108,-1,8,3,4,3,99], deque(7)).1);
    assert_eq!(vec![0], run(vec![3,3,1108,-1,8,3,4,3,99], deque(9)).1);

    assert_eq!(vec![1], run(vec![3,3,1107,-1,8,3,4,3,99], deque(6)).1);
    assert_eq!(vec![1], run(vec![3,3,1107,-1,8,3,4,3,99], deque(7)).1);
    assert_eq!(vec![0], run(vec![3,3,1107,-1,8,3,4,3,99], deque(8)).1);
    assert_eq!(vec![0], run(vec![3,3,1107,-1,8,3,4,3,99], deque(9)).1);

    assert_eq!(vec![0], run(vec![3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9], deque(0)).1);
    assert_eq!(vec![1], run(vec![3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9], deque(1)).1);
    assert_eq!(vec![1], run(vec![3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9], deque(2)).1);

    assert_eq!(vec![0], run(vec![3,3,1105,-1,9,1101,0,0,12,4,12,99,1], deque(0)).1);
    assert_eq!(vec![1], run(vec![3,3,1105,-1,9,1101,0,0,12,4,12,99,1], deque(1)).1);
    assert_eq!(vec![1], run(vec![3,3,1105,-1,9,1101,0,0,12,4,12,99,1], deque(2)).1);
}

#[test]
fn test_large() {
    let prog = vec![
        3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,
        1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,
        999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99];
    assert_eq!(vec![999],  run(prog.clone(), deque(6)).1);
    assert_eq!(vec![999],  run(prog.clone(), deque(7)).1);
    assert_eq!(vec![1000], run(prog.clone(), deque(8)).1);
    assert_eq!(vec![1001], run(prog.clone(), deque(9)).1);
    assert_eq!(vec![1001], run(prog.clone(), deque(10)).1);
}

#[test]
fn find_max_test() {
    let prog = parse_from_str(include_str!("../input_test1"));
    assert_eq!(43210, find_max(&prog));

    let prog = parse_from_str(include_str!("../input_test2"));
    assert_eq!(54321, find_max(&prog));

    let prog = parse_from_str(include_str!("../input_test3"));
    assert_eq!(65210, find_max(&prog));
}

#[test]
fn thruster_with_feedback_test() {
    let prog = parse_from_str(include_str!("../input_test4"));
    assert_eq!(139629729, find_max_with_feedback(&prog));

    let prog = parse_from_str(include_str!("../input_test5"));
    assert_eq!(18216, find_max_with_feedback(&prog));
}

