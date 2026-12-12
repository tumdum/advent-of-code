use std::cell::RefCell;

mod intcode;

use std::collections::{BTreeMap,HashSet,HashMap};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Pos {
    x: intcode::Word,
    y: intcode::Word,
}

fn print<T: std::fmt::Display>(m: &HashMap<Pos, T>, default: &T) {
    let min_x = m.keys().map(|p| p.x).min().unwrap();
    let max_x = m.keys().map(|p| p.x).max().unwrap();
    let min_y = m.keys().map(|p| p.y).min().unwrap();
    let max_y = m.keys().map(|p| p.y).max().unwrap();
    println!();
    println!("    0123456789012345678901234567890123456");
    println!("              111111111122222222223333333");
    for y in min_y..=max_y {
        print!("{:3} ", y);
        for x in min_x..=max_x {
            print!("{}", m.get(&Pos{x, y}).unwrap_or(default));
        }
        println!(" {:3} ", y);
    }
    println!("    0123456789012345678901234567890123456");
    println!("              111111111122222222223333333");
}

fn can_fit(p: &Pos, m: &HashMap<Pos, i128>) -> bool {
    for dx in 0..100 {
        if m.get(&Pos{x: p.x+dx, y: p.y}) != Some(&1) {
            return false
        }
    }
    for dy in 0..100 {
        if m.get(&Pos{x: p.x, y: p.y+dy}) != Some(&1) {
            return false
        }
    }
    return true;
}

fn find(m: &HashMap<Pos, i128>) {
    assert!(m.len() > 0);
    let min_x = m.keys().map(|p| p.x).min().unwrap();
    let max_x = m.keys().map(|p| p.x).max().unwrap();
    let min_y = m.keys().map(|p| p.y).min().unwrap();
    let max_y = m.keys().map(|p| p.y).max().unwrap();
    let mut ps = vec![];
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = Pos{x, y};
            if can_fit(&p, &m) {
                ps.push(p);
            }
        }
    }
    let p = ps.iter().min_by_key(|p| p.x + p.y).unwrap();
    println!("{}", p.x*10000+p.y);
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let prog = intcode::parse_from_str(&input);
    {
        let mut in_data = vec![];
        for x in 0..50 {
            for y in 0..50 {
                in_data.push(x);
                in_data.push(y);
            }
        }
        let mut in_iter = in_data.iter().rev();

        let mut how_many = 0;
        for n in 0..in_data.len()/2 {
            let input = || {
                let i = in_iter.next().cloned();
                i
            };
            let output = |i: &intcode::Word| {
                how_many += i;
            };
            let prog = intcode::Program::new(&prog);
            intcode::run_internal(prog, input, output);
        }
        println!("how many: {}", how_many);
    }
    {
        let mut m = HashMap::new();
        let mut in_data = vec![];
        let s = 1050;
        for x in 0..s {
            for y in 0..s {
                in_data.push(x);
                in_data.push(y);
            }
        }
        let mut in_iter = in_data.iter().rev();

        let mut prev = RefCell::new(vec![]);
        for n in 0..in_data.len()/2 {
            let input = || {
                let i = in_iter.next().cloned();
                prev.borrow_mut().push(i);
                i
            };
            let output = |i: &intcode::Word| {
                let x = prev.borrow()[0].unwrap().clone();
                let y = prev.borrow()[1].unwrap().clone();
                m.insert(Pos{x: x, y: y}, *i);
                prev.borrow_mut().clear();
            };
            let prog = intcode::Program::new(&prog);
            intcode::run_internal(prog, input, output);
        }
        println!("searching...");
        find(&m);
    }
}
