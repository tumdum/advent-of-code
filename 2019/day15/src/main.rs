mod intcode;

use std::collections::{HashSet,HashMap,VecDeque};
use std::cell::RefCell;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Pos {
    x: intcode::Word,
    y: intcode::Word,
}

impl Pos {
    fn move_by(&self, d: Dir) -> Self {
        match d {
            Dir::N => Pos{x: self.x, y: self.y-1},
            Dir::S => Pos{x: self.x, y: self.y+1},
            Dir::E => Pos{x: self.x+1, y: self.y},
            Dir::W => Pos{x: self.x-1, y: self.y},
        }
    }

    fn neighbours<F: Fn(&Pos)->bool>(&self, f: F) -> HashSet<Pos> {
        use Dir::*;
        [N, E, W, S].iter().map(|d| self.move_by(*d)).filter(|p| f(p)).collect()
    }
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

#[derive(Clone, Copy, Debug)]
enum Dir { N, S, W, E }

impl Into<i128> for Dir {
    fn into(self) -> i128 {
        match self {
            Dir::N => 1,
            Dir::S => 2,
            Dir::W => 3,
            Dir::E => 4,
        }
    }
}

impl Dir {
    fn rnd() -> Self {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        [Dir::N, Dir::E, Dir::W, Dir::S].choose(&mut rng).unwrap().clone()
    }
}

#[derive(Debug, PartialEq)]
enum Field {
    Wall,
    Empty,
    Oxygen,
}

impl std::fmt::Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Field::Wall   => write!(f, "#"),
            Field::Empty  => write!(f, " "),
            Field::Oxygen => write!(f, "O"),
        }
    }
}

impl From<&intcode::Word> for Field {
    fn from(w: &intcode::Word) -> Field {
        match w {
            0 => Field::Wall,
            1 => Field::Empty,
            2 => Field::Oxygen,
            _ => panic!(),
        }
    }
}

fn move_robot(prog: &[intcode::Word]) -> HashMap<Pos, Field> {
    let max = 2000000;
    let mut moves = 0;
    let oxygen = RefCell::new(None);
    let last_dir = RefCell::new(Dir::N);
    let mut current = Pos{x: 0, y: 0};
    let mut map : HashMap<Pos, Field> = HashMap::new();
    let input = || {
        moves += 1;
        if max < moves {
            return None;
        }
        last_dir.replace(Dir::rnd());
        Some(last_dir.borrow().clone().into())
    };
    let output = |i: &intcode::Word| {
        let t : Field = i.into();
        match t {
            Field::Wall => {
                let p = current.move_by(last_dir.borrow().clone());
                map.insert(p, t);
            },
            Field::Empty => {
                let p = current.move_by(last_dir.borrow().clone());
                current = p;
                map.insert(current.clone(), t);
            },
            Field::Oxygen => {
                let p = current.move_by(last_dir.borrow().clone());
                current = p;
                map.insert(current.clone(), t);
                oxygen.replace(Some(current.clone()));
            },
        }
    };
    let prog = intcode::Program::new(&prog);
    match intcode::run_internal(prog, input, output) {
        intcode::RunResult::NeedMoreInput{..} => {
            println!("NeedMoreInput");
        },
        intcode::RunResult::End{..} => {
            println!("End");
        },
    };
    map
}

fn path(from: &Pos, to: &Pos, map: &HashMap<Pos, Field>) -> usize {
    let mut prev : HashMap<Pos, Pos> = HashMap::new();
    let mut todo = VecDeque::new();
    todo.push_back(from.clone());
    let mut seen : HashSet<Pos> = HashSet::new();
    while !todo.is_empty() {
        let next = todo.pop_front().unwrap();
        if seen.contains(&next) {
            continue;
        }
        seen.insert(next.clone());
        for n in next.neighbours(|p| !seen.contains(p) && Field::Wall != *map.get(p).unwrap_or(&Field::Wall)) {
            prev.insert(n.clone(), next.clone());
            todo.push_back(n.clone());
            if &n == to {
                todo.clear();
            }
        }
    }

    let mut len = 0;
    let mut current = to.clone();
    while &current != from {
        len += 1;
        current = prev.get(&current).unwrap().clone();
    }
    len
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let prog = intcode::parse_from_str(&input);
    let map = move_robot(&prog);
    let oxygen = map.iter().find(|(_, f)| *f == &Field::Oxygen).unwrap();
    print(&map, &Field::Wall);
    println!("Oxygen at {:?}", oxygen);
    println!("Path len to oxygen {}", path(&Pos{x: 0, y: 0}, oxygen.0, &map));
    let time = map
        .iter()
        .flat_map(|(p, f)| if f == &Field::Empty { Some(p.clone()) } else { None })
        .map(|p| path(oxygen.0, &p, &map))
        .max();
    println!("time to fill: {:?}", time);
}
