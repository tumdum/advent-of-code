use std::collections::{HashMap,VecDeque};
use std::cell::RefCell;

type Word = i128;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Mode { Im, Pos, Rel }

#[derive(Debug, PartialEq, Clone, Copy)]
enum Instr {
    Add{a: Mode, b: Mode, out: Mode},
    Mul{a: Mode, b: Mode, out: Mode},
    Input{a: Mode},
    Output{dest: Mode},
    JumpIfTrue{test: Mode, target: Mode},
    JumpIfFalse{test: Mode, target: Mode},
    Less{l: Mode, r: Mode, out: Mode},
    Eq{l: Mode, r: Mode, out: Mode},
    AdjustRelBase{a: Mode},
    Halt,
}

fn parse_modes(mut i: Word, count: usize) -> Vec<Mode> {
    let mut v = vec![];
    for _ in 0..count {
        match i % 10 {
            0 => v.push(Mode::Pos),
            1 => v.push(Mode::Im),
            2 => v.push(Mode::Rel),
            _ => unimplemented!(),
        }
        i = i / 10;
    }
    v
}

fn get_value(val: Word, prog: &Program, mode: &Mode) -> Word {
    match mode {
        Mode::Im => val,
        Mode::Pos => prog.read(val),
        Mode::Rel => prog.read(prog.rel_base + val),
    }
}

fn set_value(address: Word, what: Word, prog: &mut Program, mode: &Mode) {
    match mode {
        Mode::Im => unimplemented!(),
        Mode::Pos => prog.write(address, what),
        Mode::Rel => prog.write(prog.rel_base + address, what),
    }
}

enum EvalResult {
    NewPc(Word),
    NeedMoreInput,
}

impl Instr {
    fn parse(i: Word) -> Instr {
        let (op, modes) = (i % 100, i / 100);
        let m = parse_modes(modes, 3);
        match op {
            99 => Instr::Halt,
            1 =>  Instr::Add{a: m[0], b: m[1], out: m[2]},
            2 =>  Instr::Mul{a: m[0], b: m[1], out: m[2]},
            3 =>  Instr::Input{a: m[0]},
            4 =>  Instr::Output{dest: m[0]},
            5 =>  Instr::JumpIfTrue{test: m[0], target: m[1]},
            6 =>  Instr::JumpIfFalse{test: m[0], target: m[1]},
            7 =>  Instr::Less{l: m[0], r: m[1], out: m[2]},
            8 =>  Instr::Eq{l: m[0], r: m[1], out: m[2]},
            9 =>  Instr::AdjustRelBase{a: m[0]},
            s => {
                eprintln!("parsing failed at opcode: {}", s);
                unreachable!()
            }
        }
    }

    fn eval<Input: FnMut()->Option<Word>, Output: FnMut(&Word)->()>(
        &self, 
        pc: Word, 
        mut prog: &mut Program,
        input: &mut Input,
        output: &mut Output
        ) -> EvalResult {
        match self {
            Instr::Add{a, b, out} => {
                let av = get_value(prog.read(pc+1), &prog, a);
                let bv = get_value(prog.read(pc+2), &prog, b);
                set_value(prog.read(pc+3), av + bv, &mut prog, out);
                EvalResult::NewPc(pc + 4)
            },
            Instr::Mul{a, b, out} => {
                let av = get_value(prog.read(pc+1), &prog, a);
                let bv = get_value(prog.read(pc+2), &prog, b);
                set_value(prog.read(pc+3), av * bv, &mut prog, out);
                EvalResult::NewPc(pc + 4)
            },
            Instr::Input{a} => {
                match input() {
                    None => EvalResult::NeedMoreInput,
                    Some(input) => {
                        set_value(prog.read(pc+1), input, &mut prog, a);
                        EvalResult::NewPc(pc + 2)
                    }
                }
            },
            Instr::Output{dest} => {
                let v = get_value(prog.read(pc+1), &prog, dest);
                output(&v);
                EvalResult::NewPc(pc + 2)
            },
            Instr::JumpIfTrue{test, target} => {
                let test = get_value(prog.read(pc+1), &prog, test);
                EvalResult::NewPc(if test != 0 {
                    get_value(prog.read(pc+2), &prog, target)
                } else {
                    pc + 3
                })
            },
            Instr::JumpIfFalse{test, target} => {
                let test = get_value(prog.read(pc+1), &prog, test);
                EvalResult::NewPc(if test == 0 {
                    get_value(prog.read(pc+2), &prog, target)
                } else {
                    pc + 3
                })
            },
            Instr::Less{l, r, out} => {
                let lv = get_value(prog.read(pc+1), &prog, l);
                let rv = get_value(prog.read(pc+2), &prog, r);
                let resultv = get_value(prog.read(pc+3), &prog, &Mode::Im);
                set_value(resultv, if lv < rv { 1 } else { 0 }, &mut prog, out);
                EvalResult::NewPc(pc + 4)
            },
            Instr::Eq{l, r, out} => {
                let lv = get_value(prog.read(pc+1), &prog, l);
                let rv = get_value(prog.read(pc+2), &prog, r);
                let resultv = get_value(prog.read(pc+3), &prog, &Mode::Im);
                set_value(resultv, if lv == rv { 1 } else { 0 }, &mut prog, out);
                EvalResult::NewPc(pc + 4)
            },
            Instr::AdjustRelBase{a}=> {
                prog.rel_base += get_value(prog.read(pc+1), &prog, a);
                EvalResult::NewPc(pc + 2)
            }
            Instr::Halt => unimplemented!(),
        }
    }
}

#[derive(Clone, Debug)]
struct Program {
    pc: Word,
    mem_: Vec<Word>,
    rel_base: Word,
    mem_other: HashMap<Word, Word>,
}

impl Program {
    fn read(&self, address: Word) -> Word {
        assert!(address >= 0);
        if address < self.mem_.len() as Word{
            return self.mem_[address as usize];
        }
        *self.mem_other.get(&address).unwrap_or(&0)
    }

    fn write(&mut self, address: Word, value: Word) {
        assert!(address >= 0);
        if address < self.mem_.len() as Word {
            self.mem_[address as usize] = value;
        } else {
            self.mem_other.insert(address, value);
        }
        assert_eq!(value, self.read(address));
    }

    fn new(p: &[Word]) -> Program {
        Program{
            pc: 0,
            mem_: p.to_vec(),
            rel_base: 0,
            mem_other: HashMap::new(),
        }
    }
}

#[derive(Debug)]
enum RunResult {
    End{prog: Program},
    NeedMoreInput{prog: Program},
}

#[cfg(test)]
fn run(prog: Vec<Word>, mut input: VecDeque<Word>) -> (Program, Vec<Word>) {
    let prog = Program::new(&prog);
    let mut out = vec![];
    let input = || input.pop_front();
    let output = |i: &Word| out.push(*i);
    match run_internal(prog, input, output) {
        RunResult::End{prog} => (prog, out),
        _ => unimplemented!(),
    }
}

fn run_internal<Input: FnMut()->Option<Word>, Output: FnMut(&Word)->()>(
    mut prog: Program,
    mut input: Input,
    mut output: Output,
    ) -> RunResult {
    loop {
        let i = Instr::parse(prog.read(prog.pc));
        // println!("pc {:4} {:?} ({})", prog.pc, i, prog.read(prog.pc));
        match i {
            Instr::Halt => break,
            op => {
                prog.pc = match op.eval(prog.pc, &mut prog, &mut input, &mut output) {
                    EvalResult::NewPc(npc) => npc,
                    EvalResult::NeedMoreInput => {
                        return RunResult::NeedMoreInput{prog: prog};
                    }
                };
            }
        }
    }
    RunResult::End{prog: prog}
}

fn parse_from_str(s: &str) -> Vec<Word> {
    s.split(",").map(|l| l.trim().to_owned().parse().unwrap()).collect()
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Pos {
    x: Word,
    y: Word,
}

fn print<T: std::fmt::Display>(m: &HashMap<Pos, T>, default: &T) {
    let min_x = m.keys().map(|p| p.x).min().unwrap();
    let max_x = m.keys().map(|p| p.x).max().unwrap();
    let min_y = m.keys().map(|p| p.y).min().unwrap();
    let max_y = m.keys().map(|p| p.y).max().unwrap();
    println!();
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            print!("{}", m.get(&Pos{x, y}).unwrap_or(default));
        }
        println!();
    }
}

#[derive(Debug, PartialEq, Clone)]
enum Tile {
    Empty,
    Wall,
    Block,
    Paddle,
    Ball,
    Score(Word),
}

impl Tile {
    fn new(i: Word) -> Self {
        use Tile::*;
        match i {
            0 => Empty,
            1 => Wall,
            2 => Block,
            3 => Paddle,
            4 => Ball,
            s => Score(s),
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        use Tile::*;
        match self {
            Empty  => write!(f, " "),
            Wall   => write!(f, "|"),
            Block  => write!(f, "#"),
            Paddle => write!(f, "^"),
            Ball   => write!(f, "o"),
            Score(_) => write!(f, "S"),
        }
    }
}

fn play_game(prog: &[Word]) {
    let mut score = 0;
    let last_ball_x = RefCell::new(0);
    let last_paddle_x = RefCell::new(0);
    let out = RefCell::new(vec![]);
    let map = RefCell::new(HashMap::new());
    let input = || {
        match last_paddle_x.cmp(&last_ball_x) {
            std::cmp::Ordering::Less => Some(1),
            std::cmp::Ordering::Equal => Some(0),
            std::cmp::Ordering::Greater => Some(-1),
        }
    };
    let output = |i: &Word| {
        out.borrow_mut().push(*i);
        if out.borrow().len() == 3 {
            // println!("{:?}", out.borrow());
            let x = out.borrow()[0];
            let y = out.borrow()[1];
            if x == -1 && y == 0 {
                score = out.borrow()[2];
                // println!("Score {:?}", out.borrow()[2]);
            } else {
                let t = Tile::new(out.borrow()[2]);
                if let Tile::Paddle = t {
                    last_paddle_x.replace(x);
                }
                if let Tile::Ball = t {
                    last_ball_x.replace(x);
                }
                map.borrow_mut().insert(Pos{x, y}, t);
            }
            out.borrow_mut().clear();
            // print(&map.borrow(), &Tile::Empty);
        }
    };
    let mut prog = Program::new(&prog);
    prog.mem_[0] = 2;
    match run_internal(prog, input, output) {
        RunResult::NeedMoreInput{..} => {
            println!("NeedMoreInput");
        },
        RunResult::End{..} => {
            println!("End");
        },
    }
    println!("Score: {}", score);
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let prog = parse_from_str(&input);
    let mut out = vec![];
    let input = || panic!();
    let output = |i: &Word| out.push(*i);
    if let RunResult::End{..} = run_internal(Program::new(&prog), input, output) {
        let h : HashMap<Pos, Tile> = out.chunks(3).map(|v| (Pos{x: v[0], y: v[1]}, Tile::new(v[2]))).collect();
        dbg!(h.values().filter(|&v| v == &Tile::Block).count());
        print(&h, &Tile::Empty);
    }
    play_game(&prog);
}

#[cfg(test)]
fn deque(i: Word) -> VecDeque<Word> {
    vec![i].into_iter().collect()
}

#[cfg(test)]
fn thruster(prog: &[Word], phases: &[Word]) -> Word {
    let mut input : Word = 0;
    for phase in phases {
        input = run(prog.to_vec(), [*phase, input].into_iter().cloned().collect()).1[0];
    }
    input
}

#[cfg(test)]
fn thruster_with_feedback(prog: &[Word], phases: &[Word]) -> Word {
    let mut progs : Vec<Program> = [Program::new(prog)].into_iter().cycle().take(phases.len()).cloned().collect();
    let mut alive : Vec<bool> = [true].into_iter().cycle().take(phases.len()).cloned().collect();
    let chans : Vec<RefCell<VecDeque<Word>>> = phases.iter().map(|p| RefCell::new([*p].iter().cloned().collect())).collect();
    chans[0].borrow_mut().push_back(0);

    for current in (0..progs.len()).cycle() {
        if !alive[current] {
            break;
        }
        let next = (current+1)%progs.len();
        let input = || chans[current].borrow_mut().pop_front();
        let output = |i: &Word| chans[next].borrow_mut().push_back(*i);
        match run_internal(progs[current].clone(), input, output) {
            RunResult::End{prog: _} => { alive[current] = false; }
            RunResult::NeedMoreInput{prog} => {
                progs[current] = prog;
            }
        }
    }
    let ret = chans[0].borrow_mut().pop_front().unwrap();
    ret
}

#[cfg(test)]
fn find_max_aux<F: Fn(&[Word],&[Word])->Word>(phases: &[Word], prog: &[Word], f: F) -> Word {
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

#[cfg(test)]
fn find_max(prog: &[Word]) -> Word {
    find_max_aux(&[4,3,2,1,0], prog, thruster)
}

#[cfg(test)]
fn find_max_with_feedback(prog: &[Word]) -> Word {
    find_max_aux(&[5,6,7,8,9], prog, thruster_with_feedback)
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
    assert_eq!(vec![2,0,0,0,99], run(vec![1,0,0,0,99], deque(1)).0.mem_);
    assert_eq!(vec![2,3,0,6,99], run(vec![2,3,0,3,99], deque(1)).0.mem_);
    assert_eq!(vec![2,4,4,5,99,9801], run(vec![2,4,4,5,99,0], deque(1)).0.mem_);
    assert_eq!(vec![30,1,1,4,2,5,6,0,99], run(vec![1,1,1,4,99,5,6,0,99], deque(1)).0.mem_);
    assert_eq!(vec![1002,4,3,4,99], run(vec![1002,4,3,4,33], deque(1)).0.mem_);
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

#[test]
fn day_9() {
    let prog = vec![109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99];
    let result = run(prog.clone(), VecDeque::new());
    assert_eq!(prog, result.0.mem_);
    assert_eq!(prog, result.1);

    let prog = vec![109,177,203,123,99];
    let result = run(prog.clone(), deque(54321));
    assert_eq!(54321, result.0.read(177+123));

    let prog = vec![1102,34915192,34915192,7,4,7,99,0];
    let result = run(prog.clone(), VecDeque::new());
    assert_eq!(34915192*34915192, result.1[0]);

    let prog = vec![104,1125899906842624,99];
    let result = run(prog.clone(), VecDeque::new());
    assert_eq!(1125899906842624, result.1[0]);

    let prog = vec![109,19,204,-34,99];
    let mut prog = Program::new(&prog);
    prog.rel_base = 2000;
    prog.mem_other.insert(1985, 13);
    let mut out = vec![];
    let mut input = VecDeque::new();
    let input = || input.pop_front();
    let output = |i: &Word| out.push(*i);
    match run_internal(prog, input, output) {
        RunResult::End{prog} => { assert_eq!(13, prog.read(1985)); },
        _ => panic!(),
    }
}
