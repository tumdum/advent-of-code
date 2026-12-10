use std::io::BufRead;
use std::collections::HashSet;

#[derive(Clone, PartialEq, Debug)]
enum Dir { U, D, L, R }

#[derive(Clone, PartialEq, Debug)]
struct Move {
    dir: Dir,
    len: i64,
}

impl From<&str> for Move {
    fn from(s: &str) -> Move {
        let chars : Vec<char> = s.chars().collect();
        let d = chars[0];
        let len = s[1..].parse().unwrap();
        let dir = match d {
            'U' => Dir::U,
            'D' => Dir::D,
            'L' => Dir::L,
            'R' => Dir::R,
            _ => unreachable!(),
        };
        Move{dir, len}
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Hash)]
struct Pos {
    x: i64,
    y: i64,
}

impl Pos {
    fn move_by(&self, m: &Move) -> Vec<Pos> {
        let dx = match m.dir {
            Dir::L => -1,
            Dir::R =>  1,
            _ => 0,
        };
        let dy = match m.dir {
            Dir::U => -1,
            Dir::D =>  1,
            _ => 0,
        };
        let mut ret : Vec<Pos> = vec![self.clone()];
        let mut current = self.clone();
        for _ in 0..m.len {
            let mut next = current.clone();
            next.x += dx;
            next.y += dy;
            current = next.clone();
            ret.push(next);
        }
        ret
    }
}

fn run_wire(w: &[Move]) -> HashSet<Pos> {
    let mut current = Pos{x: 0, y: 0};
    let mut set = HashSet::new();
    for m in w.iter() {
        let positions = current.move_by(m);
        current = positions.last().unwrap().clone();
        for p in positions {
            set.insert(p.clone());
        }
    }
    set
}

fn find_intersections(w1: &[Move], w2: &[Move]) -> HashSet<Pos> {
    let p1 = run_wire(w1);
    let p2 = run_wire(w2);
    p1.intersection(&p2).cloned().collect()
}

#[test]
fn move_by_test() {
    assert_eq!(vec![Pos{x:1,y:2}, Pos{x:1, y:1}, Pos{x:1,y:0}], Pos{x:1,y:2}.move_by(&Move{dir:Dir::U, len:2}));
}

#[test]
fn move_parse() {
    assert_eq!(Move{dir: Dir::L, len: 543}, "L543".into());
}

fn main() {
    let mut wires : Vec<Vec<Move>> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|l| l.unwrap().split(',').map(|s| s.into()).collect::<Vec<_>>())
        .collect();

    let mut inter : Vec<_> = find_intersections(&wires[0], &wires[1]).into_iter().collect();
    inter.sort_unstable_by_key(|p| p.x.abs() + p.y.abs());
    println!("{:?}", inter[1].x.abs() + inter[1].y.abs());
}
