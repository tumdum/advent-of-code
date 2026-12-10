use std::io::BufRead;

const SIZE: usize = 1000;

fn new_board<T: Copy>(default: T) -> [[T; SIZE]; SIZE] {
    [[default; SIZE]; SIZE]
}

fn count<T, F: Fn(&T) -> bool>(b: &[[T; SIZE]; SIZE], f: F) -> usize {
    b.iter().map(|r| r.iter().filter(|x| f(*x)).count()).sum()
}

fn set<T: Copy, F: Fn(&T) -> T>(b: &mut [[T; SIZE]; SIZE], first: (usize, usize), last: (usize, usize), f: F) {
    for x in first.0..(last.0+1) {
        for y in first.1..(last.1+1) {
            b[x][y] = f(&b[x][y]);// value;
        }
    }
}

fn toggle<T, F: Fn(&T) -> T>(b: &mut [[T; SIZE]; SIZE], first: (usize, usize), last: (usize, usize), f: F) {
    for x in first.0..(last.0+1) {
        for y in first.1..(last.1+1) {
            b[x][y] = f(&b[x][y]);// !b[x][y];
        }
    }
}

fn parse_pair(s: &str) -> (usize, usize) {
    let s : Vec<&str> = s.split(',').collect();
    (s[0].parse::<usize>().unwrap(), s[1].parse::<usize>().unwrap())
}

fn exec<T: Copy, F1: Fn(&T) -> T, F2: Fn(&T) -> T, F3: Fn(&T) -> T>(mut b: &mut [[T; SIZE]; SIZE], s: &str, on: F1, off: F2, tog: F3) {
    if s.starts_with("turn on ") {
        let tmp : Vec<&str> = s.split(" ").collect();
        let start = parse_pair(tmp[2]);
        let last = parse_pair(tmp[4]);
        set(&mut b, start, last, on);
    } else if s.starts_with("turn off ") {
        let tmp : Vec<&str> = s.split(" ").collect();
        let start = parse_pair(tmp[2]);
        let last = parse_pair(tmp[4]);
        set(&mut b, start, last, off);
    } else if s.starts_with("toggle ") {
        let tmp : Vec<&str> = s.split(" ").collect();
        let start = parse_pair(tmp[1]);
        let last = parse_pair(tmp[3]);
        toggle(&mut b, start, last, tog);
    }
}

fn main() {
    let lines : Result<Vec<String>,_> = std::io::BufReader::new(std::io::stdin()).lines().collect();
    let lines = lines.unwrap();
    let mut b = new_board::<bool>(false);
    for l in &lines {
        exec(&mut b, &l, |_| true, |_| false, |x| !x);
    }
    println!("{}", count(&b, |b| *b));
    let mut b = new_board::<u32>(0);
    for l in lines {
        exec(&mut b, &l, |v| v+1, |v| v.saturating_sub(1), |v| v+2);
    }
    let sum : u32 = b.iter().map(|r| r.iter().sum::<u32>()).sum();
    println!("{}", sum);
}

#[test]
fn test_empty_board() {
    assert_eq!(0, count(&new_board::<bool>(false)));
}

#[test]
fn test_1() {
    let mut b = new_board::<bool>(false);
    set(&mut b, (0, 0), (999, 999), true);
    assert_eq!(1000*1000, count(&b));
}

#[test]
fn test_2() {
    let mut b = new_board::<bool>(false);
    toggle(&mut b, (0, 0), (999, 0), |b| !b);
    assert_eq!(1000, count(&b));
}

#[test]
fn test_3() {
    let mut b = new_board::<bool>(false);
    set(&mut b, (0, 0), (999, 999), true);
    set(&mut b, (499,499), (500, 500), false);
    assert_eq!(1000*1000-4, count(&b));
}
