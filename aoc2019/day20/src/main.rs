use std::io::BufRead;
use std::collections::{VecDeque,HashSet,HashMap};

#[derive(PartialEq, Eq, Hash, Debug, Clone)]
enum Dir { U, D, L, R }

#[derive(PartialEq, Eq, Hash, Debug, Clone)]
enum Level { Up, Down }

impl Level {
    fn compute(&self, dest: &(i32,i32), current: &Pos, recursive: bool) -> Pos {
        let mut ret = Pos{x: dest.0, y: dest.1, level: current.level};
        if recursive {
            match self {
                Level::Up => { ret.level += 1; }
                Level::Down => { ret.level -= 1; }
            }
        }
        ret
    }
}

#[derive(PartialEq, Eq, Hash, Debug, Clone)]
struct Pos {
    x: i32,
    y: i32,
    level: i32,
}

impl Pos {

    fn to_2d(&self) -> (i32, i32) {
        (self.x, self.y)
    }

    fn is_outside(&self, maxx: i32, maxy: i32) -> bool {
        self.x == 2 || self.y == 2 || self.x == maxx || self.y == maxy
    }

    fn move_by(&self, d: &Dir) -> Self {
        match d {
            Dir::L => Pos{x: self.x-1, y: self.y, level: self.level},
            Dir::R => Pos{x: self.x+1, y: self.y, level: self.level},
            Dir::U => Pos{x: self.x, y: self.y-1, level: self.level},
            Dir::D => Pos{x: self.x, y: self.y+1, level: self.level},
        }
    }

    fn neighbours(&self, maze: &HashMap<(i32,i32), Tile>, portals: &HashMap<(i32,i32), ((i32,i32), Level)>, recursive: bool) -> HashSet<Pos> {
        let mut ret = HashSet::new();
        for d in &[Dir::U, Dir::D, Dir::L, Dir::R] {
            let n = self.move_by(d);
            if let Some(Tile::Free) = maze.get(&n.to_2d()) {
                let mut n = n.clone();
                n.level = self.level;
                ret.insert(n);
            }
        }
        if let Some((n,level)) = portals.get(&self.to_2d()) {
            let next = level.compute(n, &self, recursive);
            if next.level <= 0 {
                ret.insert(next);
            }
        }
        ret
    }
}

fn portal(p: &Pos, d: &Dir, s: &[Vec<char>]) -> Option<String> {
    let p1 = p.move_by(d);
    let p2 = p1.move_by(d);
    let c1 = s.get(p1.y as usize).and_then(|row| row.get(p1.x as usize));
    let c2 = s.get(p2.y as usize).and_then(|row| row.get(p2.x as usize));
    if c1.map_or(false, |c| c.is_ascii_alphabetic()) && c2.map_or(false, |c| c.is_ascii_alphabetic()) {
        if *d == Dir::L || *d == Dir::U {
            return Some([c1.unwrap(), c2.unwrap()].iter().rev().cloned().cloned().collect())
        } else {
            return Some([c1.unwrap(), c2.unwrap()].iter().cloned().cloned().collect())
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash, Debug, Clone)]
enum Tile {
    Free,
    Wall,
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Free => write!(f, " "),
            Tile::Wall => write!(f, "#"),
        }
    }
}

fn find_portals(s: &[Vec<char>], m: &HashMap<Pos, Tile>) -> (Pos, Pos, HashMap<(i32,i32), ((i32,i32), Level)>) {
    let mut by_name : HashMap<String, HashSet<Pos>> = HashMap::new();
    for (p, t) in m {
        if t != &Tile::Free { continue; }
        for d in &[Dir::U, Dir::D, Dir::L, Dir::R] {
            if let Some(name) = portal(&p, &d, s) {
                by_name.entry(name).or_insert(HashSet::new()).insert(p.clone());
            }
        }
    }
    let maxx = m.keys().map(|p| p.x).max().unwrap();
    let maxy = m.keys().map(|p| p.y).max().unwrap();
    let mut portals = HashMap::new();
    let mut start = None;
    let mut end = None;
    for (name, poss) in &by_name {
        if poss.len() == 2 {
            let mut i = poss.iter();
            let p1 = i.next().unwrap();
            let p2 = i.next().unwrap();
            assert!((p1.is_outside(maxx, maxy) && !p2.is_outside(maxx, maxy)) || (!p1.is_outside(maxx, maxy) && p2.is_outside(maxx, maxy)));
            let (a, b) = if p1.is_outside(maxx, maxy) { 
                (Level::Up, Level::Down) 
            } else { 
                (Level::Down, Level::Up) 
            };
            portals.insert(p1.to_2d(), (p2.to_2d(), a.clone()));
            portals.insert(p2.to_2d(), (p1.to_2d(), b.clone()));
        } else {
            if "AA" == name { start = Some(poss.iter().next().unwrap()); }
            if "ZZ" == name { end   = Some(poss.iter().next().unwrap()); }
        }
    }
    (start.unwrap().clone(), end.unwrap().clone(), portals)
}

fn parse(s: &[Vec<char>]) -> (Pos, Pos, HashMap<(i32,i32), ((i32,i32), Level)>, HashMap<Pos, Tile>) {
    println!("{:?}", s);
    let mut m = HashMap::new();
    for y in 0..s.len() {
        for x in 0..s[y].len() {
            let p = Pos{x: x as i32, y: y as i32, level: 0};
            match s[y][x] {
                '.' => { m.insert(p.clone(), Tile::Free); }
                '#' => { m.insert(p.clone(), Tile::Wall); }
                _ => { }
            }
        }
    }
    print(&m, &Tile::Free);
    let (start, end, portals) = find_portals(&s, &m);
    (start, end, portals, m)
}

fn print<T: std::fmt::Display>(m: &HashMap<Pos, T>, default: &T) {
    let min_x = m.keys().map(|p| p.x).min().unwrap();
    let max_x = m.keys().map(|p| p.x).max().unwrap();
    let min_y = m.keys().map(|p| p.y).min().unwrap();
    let max_y = m.keys().map(|p| p.y).max().unwrap();
    println!();
    println!("            11111111112222222222333333344444444445555555555666666666677777777778888");
    println!("    2345678901234567890123456789012345601234567890123456789012345678901234567890123");
    for y in min_y..=max_y {
        print!("{:3} ", y);
        for x in min_x..=max_x {
            print!("{}", m.get(&Pos{x, y, level: 0}).unwrap_or(default));
        }
        println!("{:3} ", y);
    }
    println!("            11111111112222222222333333344444444445555555555666666666677777777778888");
    println!("    2345678901234567890123456789012345601234567890123456789012345678901234567890123");
}

fn find_path(from: &Pos, to: &Pos, portals: &HashMap<(i32,i32), ((i32,i32), Level)>, maze: &HashMap<Pos, Tile>, recursive: bool) -> usize {
    let structure : HashMap<_, _> = maze.iter().map(|(p, t)| (p.to_2d(), t.clone())).collect();
    let mut todo = VecDeque::new();
    let mut prev : HashMap<Pos, Pos> = HashMap::new();
    todo.push_back(from.clone());

    while !todo.is_empty() {
        let next = todo.pop_front().unwrap();
        if next == *to {
            break;
        }
        let neighbours = next.neighbours(&structure, &portals, recursive);
        let neighbours : HashSet<Pos> = neighbours.into_iter().filter(|p| !prev.contains_key(p)).collect();
        for n in neighbours {
            prev.insert(n.clone(), next.clone());
            todo.push_back(n.clone());
        }
    }

    let mut path = vec![to.clone()];
    let mut current = to.clone();
    while &current != from {
        current = prev[&current].clone();
        path.push(current.clone());
    }
    path.len()-1
}

fn main() {
    let maze : Vec<Vec<char>> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| s.unwrap().chars().collect::<Vec<_>>())
        .collect();
    let (start, end, portals, maze) = parse(&maze);
    println!("part a: {}", find_path(&start, &end, &portals, &maze, false));
    println!("part b: {}", find_path(&start, &end, &portals, &maze, true));
}
