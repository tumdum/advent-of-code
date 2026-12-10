#[macro_use] extern crate itertools;

use std::io::BufRead;
use std::collections::{HashSet,BTreeSet,BTreeMap};
use std::iter::successors;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct Pos {
    x: i32,
    y: i32,
}

impl Pos {
    fn adjecent(&self) -> Vec<Pos> {
        vec![
            Pos{x: self.x, y: self.y+1},
            Pos{x: self.x, y: self.y-1},
            Pos{x: self.x+1, y: self.y},
            Pos{x: self.x-1, y: self.y},
        ]
    }
}

fn new_state(m: &BTreeMap<Pos, Tile>, pos: &Pos) -> Tile {
    let adj = pos.adjecent();
    let adj_bugs : usize = adj.iter().map(|p| if let Some(Bug) = m.get(&p) { 1 } else { 0 }).sum();
    let is_bug = m.get(&pos) == Some(&Bug);
    if is_bug {
        if adj_bugs == 1 {
            Bug
        } else {
            Empty
        }
    } else {
        if adj_bugs == 1 || adj_bugs == 2 {
            Bug
        } else {
            Empty
        }
    }
}

fn next(m: &BTreeMap<Pos, Tile>) -> BTreeMap<Pos, Tile> {
    m.iter().map(|(p, _)| (p.clone(), new_state(&m, &p))).collect()
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
enum Tile { Empty, Bug, }

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Empty => write!(f, "."),
            Bug => write!(f, "#"),
        }
    }
}

use Tile::*;

fn print<T: std::fmt::Display>(m: &BTreeMap<Pos, T>, default: &T) {
    let min_x = m.keys().map(|p| p.x).min().unwrap();
    let max_x = m.keys().map(|p| p.x).max().unwrap();
    let min_y = m.keys().map(|p| p.y).min().unwrap();
    let max_y = m.keys().map(|p| p.y).max().unwrap();
    for y in min_y..=max_y {
        print!("{:3} ", y);
        for x in min_x..=max_x {
            print!("{}", m.get(&Pos{x, y}).unwrap_or(default));
        }
        println!("{:3} ", y);
    }
}

type M = BTreeMap<Pos, Tile>;

fn find_duplicate(start: &M) -> M {
    let mut seen = std::collections::HashSet::new();
    let mut current = start.clone();
    seen.insert(current.clone());
    loop {
        current = next(&current);
        if !seen.insert(current.clone()) {
            return current
        }
    }
    unreachable!()
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct PosNG {
    i: i32,
    level: i32,
}

#[derive(Debug, Clone)]
struct State {
    bugs: HashSet<PosNG>,
}

impl State {
    fn bug_at(&self,p: &PosNG) -> bool { 
        assert!(p.i != 13);
        self.bugs.contains(&p)
    }

    fn adj_bugs(&self, p: &PosNG) -> usize {
        p.adj().iter().filter(|p| self.bug_at(p)).count()
    }

    fn to_map(&self, level: i32) -> BTreeMap<Pos, Tile> {
        (1..=25)
            .map(|i| PosNG{i, level})
            .map(|p| if self.bugs.contains(&p) { (p.pos(), Bug) } else { (p.pos(), Empty) })
            .collect()
    }

    fn from_map(m: &BTreeMap<Pos, Tile>) -> Option<Self> {
        Some(State{bugs: m.iter()
            .flat_map(|(p,t)| if t == &Bug { Some(p.clone()) } else { None })
            .map(|p| PosNG{i: p.x+p.y*5+1, level: 0})
            .collect()})
    }

    fn print(&self, l: i32) {
        println!("Recursive map level {}:", l);
        print(&self.to_map(l), &Empty);
    }
}

fn next_state(s: &State, l: i32) -> Option<State> {
    let is_bug = |p: &PosNG| {
        let adj_bugs = s.adj_bugs(&p);
        adj_bugs == 1 || (!s.bug_at(&p) && adj_bugs == 2)
    };
    Some(State{bugs: iproduct!((-l)..l, (1..=25).filter(|i| i != &13))
        .map(|(level, i)| PosNG{i, level})
        .filter(is_bug)
        .collect()})
}

impl PosNG {
    fn pos(&self) -> Pos {
        let n = self.i-1;
        let x = n % 5;
        let y = n / 5;
        Pos{x, y}
    }

    fn set(&self, ld: i32, other: &[i32]) -> BTreeSet<PosNG> {
        other.iter().map(|i| PosNG{i: *i, level: self.level+ld}).collect()
    }

    fn adj(&self) -> BTreeSet<PosNG> {
        match self.i {
            1  => &self.set(0, &[2,6])      | &self.set( 1, &[8,12]),
            2  => &self.set(0, &[1,3,7])    | &self.set( 1, &[8]),
            3  => &self.set(0, &[2,4,8])    | &self.set( 1, &[8]),
            4  => &self.set(0, &[3,5,9])    | &self.set( 1, &[8]),
            5  => &self.set(0, &[4,10])     | &self.set( 1, &[8,14]),
            6  => &self.set(0, &[1,7,11])   | &self.set( 1, &[12]),
            8  => &self.set(0, &[3,9,7])    | &self.set(-1, &[1,2,3,4,5]),
            10 => &self.set(0, &[5,9,15])   | &self.set( 1, &[14]),
            11 => &self.set(0, &[6,12,16])  | &self.set( 1, &[12]),
            12 => &self.set(0, &[11,7,17])  | &self.set(-1, &[1,6,11,16,21]),
            14 => &self.set(0, &[9,15,19])  | &self.set(-1, &[5,10,15,20,25]),
            15 => &self.set(0, &[10,14,20]) | &self.set( 1, &[14]),
            16 => &self.set(0, &[11,17,21]) | &self.set( 1, &[12]),
            18 => &self.set(0, &[17,23,19]) | &self.set(-1, &[21,22,23,24,25]),
            20 => &self.set(0, &[15,19,25]) | &self.set( 1, &[14]),
            21 => &self.set(0, &[16,22])    | &self.set( 1, &[18,12]),
            22 => &self.set(0, &[21,17,23]) | &self.set( 1, &[18]),
            23 => &self.set(0, &[22,18,24]) | &self.set( 1, &[18]),
            24 => &self.set(0, &[23,19,25]) | &self.set( 1, &[18]),
            25 => &self.set(0, &[24,20])    | &self.set( 1, &[18,14]),
            n => self.set(0, &[n-5,n-1,n+1,n+5]),
        }
    }
}

fn main() {
    let bugs : Vec<Vec<char>> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| s.unwrap().chars().collect())
        .collect();
    let m = iproduct!(0..5, 0..5)
        .map(|(y, x)| (Pos{x, y}, if bugs[y as usize][x as usize] == '.' { Empty } else { Bug }))
        .collect();

    let dup = find_duplicate(&m);
    let pows : Vec<_> = (0..25).map(|n| 2_usize.pow(n)).collect();
    let pows : Vec<Vec<_>> = pows.chunks(5).map(|v| v.to_vec()).collect();
    let score = dup.iter()
        .flat_map(|(p,t)| if &Bug == t { Some(p.clone()) } else { None })
        .map(|p| pows[p.y as usize][p.x as usize])
        .sum::<usize>();
    println!("{}", score);

    let next = |s: &State| next_state(&s, 200);
    println!("{}",
        successors(State::from_map(&m), next).nth(200).unwrap().bugs.len());
}

#[test]
fn test_adj() {
    for n in 1..=25 {
        assert!(PosNG{i: n, level: 1}.adj().len() >= 4);
    }
    assert_eq!(8, PosNG{i: 12, level: 1}.adj().len());
    assert_eq!(8, PosNG{i:  8, level: 1}.adj().len());
    assert_eq!(8, PosNG{i: 14, level: 1}.adj().len());
    assert_eq!(8, PosNG{i: 18, level: 1}.adj().len());

    assert_eq!(4, PosNG{i: 19, level: 1}.adj().len());
    assert_eq!(4, PosNG{i:  7, level: 1}.adj().len());
    assert_eq!(4, PosNG{i:  4, level: 1}.adj().len());
    assert_eq!(4, PosNG{i:  5, level: 1}.adj().len());
}

#[test]
fn pos_test() {
    let mut n = 1;
    for y in 0..5 {
        for x in 0..5 {
            let pn = PosNG{i: n, level: 1};
            let p = Pos{x: x as i32, y: y as i32};
            assert_eq!(p, pn.pos());
            n += 1;
        }
    }
}

