use std::collections::{HashSet,HashMap};

enum Field {
    Free,
    Taken(char),
}

impl Field {
    fn is_free(&self) -> bool {
        match self {
            Field::Free => true,
            Field::Taken(_) => false,
        }
    }
}

impl std::fmt::Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Field::Free => write!(f, "."),
            Field::Taken(c) => write!(f, "{}", c),
        }
    }
}

impl From<char> for Field {
    fn from(s: char) -> Field {
        match s {
            '.' => Field::Free,
            s => Field::Taken(s),
        }
    }
}

fn print_map(m: &[Vec<Field>]) {
    for line in m {
        for c in line {
            print!("{}", c);
        }
        println!();
    }
}

fn parse_map(s: &str) -> Vec<Vec<Field>> {
    s.split('\n')
        .map(|l| l.chars().map(|c| c.into()).collect())
        .collect()
}

#[derive(Hash, PartialEq, Eq, Debug, Clone)]
struct Pos {
    x: i64,
    y: i64,
}

impl Pos {
    fn to_deg_f(&self, rel: &Pos) -> f64 {
        let dx = (self.x - rel.x) as f64;
        let dy = (self.y - rel.y) as f64;
        let len = (dx*dx+dy*dy).sqrt();
        let dx = dx / len;
        let dy = dy / len;
        let rad = dy.atan2(dx);
        (rad * (180.0 / std::f64::consts::PI) + (270.0 + 180.0)) % 360.0
    }
    fn to_deg(&self, rel: &Pos) -> i64 {
        (self.to_deg_f(rel) * 10000.0) as i64
    }
}

fn all_objects(m: &[Vec<Field>]) -> HashSet<Pos> {
    m.iter()
        .enumerate()
        .flat_map(|(y, row)| row
             .iter()
             .enumerate()
             .flat_map(|(x, val)| if !val.is_free() { Some(Pos{x: x as i64, y: y as i64}) } else { None })
             .collect::<HashSet<Pos>>())
        .collect()
}

#[derive(PartialEq, Eq, Hash, Debug, Clone)]
struct Line {
    dx: i64,
    dy: i64,
    start: Pos,
}

impl Line {
    fn is_same_as(&self, other: &Self) -> bool {
        let next_point = Pos{
            x: self.start.x + self.dx,
            y: self.start.y + self.dy,
        };
        other.contains(&self.start) && other.contains(&next_point)
    }

    fn contains(&self, p: &Pos) -> bool {
        if &self.start == p {
            return true;
        }
        let nx = if self.dx ==0 { 0 } else {(p.x - self.start.x)/self.dx};
        if nx * self.dx + self.start.x != p.x {
            return false;
        }

        let ny = if self.dy == 0 { 0 } else {(p.y - self.start.y)/self.dy };
        if ny * self.dy + self.start.y != p.y {
            return false;
        }
        let n = if nx == 0 { ny } else { nx };
        n * self.dx + self.start.x == p.x &&
            n * self.dy + self.start.y == p.y
    }

    fn dist_from_start(&self, other: &Pos) -> i64 {
        assert!(self.contains(other));
        let diff = Pos{
            x: other.x - self.start.x,
            y: other.y - self.start.y,
        };
        if diff.x != 0 {
            diff.x / self.dx
        } else {
            diff.y / self.dy
        }
    }
}

fn to_line(a: &Pos, b: &Pos) -> Line {
    use gcd::Gcd;
    let start = a.clone();
    let mut dx = b.x-a.x;
    let mut dy = b.y-a.y;
    if dx == 0 {
        dy = 1;
    }
    if dy == 0 {
        dx = 1;
    }
    let div = (dx.abs() as u64).gcd(dy.abs() as u64) as i64;
    let ndx = dx / div;
    let ndy = dy / div;
    assert_eq!(dx, ndx * div);
    assert_eq!(dy, ndy * div);
    Line{dx: ndx, dy: ndy, start: start}
}

fn visible_from(from: &Pos, objects: &HashSet<Pos>) -> HashSet<Pos> {
    let lines = find_all_lines(&from, &objects);
    lines_to_objects(&from, &lines, &objects)
        .into_iter()
        .flat_map(|(l, v)| find_closest_on_line(&from, &l, &v))
        .collect()
}

fn find_best_position(map: &[Vec<Field>]) -> (Pos, usize) {
    let objects = all_objects(&map);
    use rayon::prelude::*;
    objects.par_iter().map(|o| (o.clone(), visible_from(o, &objects).len())).max_by_key(|p|p.1).unwrap()
}

fn find_all_lines(start: &Pos, points: &HashSet<Pos>) -> HashSet<Line> {
    let ret : HashSet<Line> = points
        .iter()
        .filter(|p| p != &start)
        .map(|end| to_line(start, end))
        .collect();
    let mut tmp : HashSet<Line> = HashSet::new();
    for line in &ret {
        if let None = tmp.iter().find(|other| other.is_same_as(&line)) {
            tmp.insert(line.clone());
        }
    }
    tmp
}

fn find_closest_on_line(from: &Pos, line: &Line, on_line: &HashSet<Pos>) -> HashSet<Pos> {
    assert_eq!(from, &line.start);
    let best_positive = on_line
        .iter()
        .filter(|p| line.dist_from_start(&p) > 0)
        .min_by_key(|p| line.dist_from_start(&p).abs());
    let best_negative = on_line
        .iter()
        .filter(|p| line.dist_from_start(&p) < 0)
        .min_by_key(|p| line.dist_from_start(&p).abs());
    best_positive
        .into_iter()
        .chain(best_negative.into_iter())
        .cloned()
        .collect()
}

fn lines_to_objects(from: &Pos, lines: &HashSet<Line>, objects: &HashSet<Pos>) -> HashMap<Line, HashSet<Pos>> {
    lines
        .into_iter()
        .map(|l| (l.clone(), objects
                .iter()
                .filter(|o| o != &from)
                .flat_map(|o| if l.contains(&o) { Some(o.clone()) } else { None })
                .collect::<HashSet<Pos>>()
                )).collect()
}

fn main() {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let m = parse_map(&input);
    // print_map(&m);
    let best = dbg!(find_best_position(&m));
    let objects = all_objects(&m);
    let mut first : Vec<_> = visible_from(&best.0, &objects).into_iter().collect();
    first.sort_by_key(|p| p.to_deg(&best.0));
    dbg!(first[199].x * 100 + first[199].y);
}

#[test]
fn dist_from_start_test() {
    let l = Line{start: Pos{x: 4, y: 10}, dx: -1, dy: 7};
    let a = Pos{x: 3, y: 17};
    assert_eq!( 1, l.dist_from_start(&a));
    let a = Pos{x: 5, y: 3};
    assert_eq!(-1, l.dist_from_start(&a));
}

#[test]
fn contains_test() {
    let line = Line{ dx: 5, dy: 3, start: Pos{x: 0, y: 0} };
    let other = Pos{x: 5, y: 0}; 
    assert!(!line.contains(&other));
    let line = Line { dx: -7, dy: 3, start: Pos { x: 10, y: 1, }, };
    let other = Pos{x: 10, y: 1}; 
    assert!(line.contains(&other));
    let line = Line { dx: 1, dy: 0, start: Pos { x: 0, y: 0 } };
    let other = Pos { x: -4, y: 0 };
    assert!(line.contains(&other));

    let line = Line { dx: 100, dy: 2, start: Pos { x: 0, y: 0 } };
    let other = Pos { x: 1, y: 1 };
    assert!(!line.contains(&other));
}

#[test]
fn test_all_objects() {
    let map = parse_map(include_str!("../input_test"));
    assert_eq!(25, all_objects(&map).len());
}

#[test]
fn test_find_best_position() {
    let map = parse_map(include_str!("../input_test2"));
    let best = find_best_position(&map);
    assert_eq!(8, best.1);
    assert_eq!(Pos{x: 3, y: 4}, best.0);

    let map = parse_map(include_str!("../input_test3"));
    let best = find_best_position(&map);
    assert_eq!(33, best.1);
    assert_eq!(Pos{x: 5, y: 8}, best.0);

    let map = parse_map(include_str!("../input_test4"));
    let best = find_best_position(&map);
    assert_eq!(35, best.1);
    assert_eq!(Pos{x: 1, y: 2}, best.0);

    let map = parse_map(include_str!("../input_test5"));
    let best = find_best_position(&map);
    assert_eq!(41, best.1);
    assert_eq!(Pos{x: 6, y: 3}, best.0);

    let map = parse_map(include_str!("../input_test6"));
    let best = find_best_position(&map);
    assert_eq!(210, best.1);
    assert_eq!(Pos{x: 11, y: 13}, best.0);
}

#[test]
fn test_part_2_large() {
    let map = parse_map(include_str!("../input_test6"));
    let best = find_best_position(&map);
    let objects = all_objects(&map);
    assert_eq!(210, best.1);
    assert_eq!(Pos{x: 11, y: 13}, best.0);
    let mut first : Vec<_> = visible_from(&best.0, &objects).into_iter().collect();
    first.sort_by_key(|p| p.to_deg(&best.0));
    assert_eq!(802, first[199].x*100+first[199].y);
}

#[test]
fn test_to_line() {
    let a = Pos{x: 0, y: 0};
    let b = Pos{x: 3, y: 4};
    let l = to_line(&a, &b);
    assert!(l.contains(&a));
    assert!(l.contains(&b));
    assert!(l.contains(&Pos{x: 6, y: 8}));
    assert!(l.contains(&Pos{x: -15, y: -20}));
    assert!(!l.contains(&Pos{x: -15, y: -21}));

    let a = Pos{x: 10, y: 1};
    let b = Pos{x: 3, y: 4};
    let l = dbg!(to_line(&a, &b));
    assert!(l.contains(&dbg!(a)));
    assert!(l.contains(&b));

    let a = Pos{x: 0, y: 0};
    let b = Pos{x: -4, y: 0};
    let l = to_line(&a, &b);
    assert!(l.contains(&a));
    assert!(l.contains(&b));

    let a = Pos{x: 2, y: 3};
    let b = Pos{x: 3, y: 4};
    let l = to_line(&a, &b);
    assert_eq!(a, l.start);
    assert_eq!(1, l.dx);
    assert_eq!(1, l.dy);

    let a = Pos{x: 1, y: 0};
    let b = Pos{x: 3, y: 2};
    let l = dbg!(to_line(&a, &b));
    assert_eq!(1, l.dx);
    assert_eq!(1, l.dy);
}

