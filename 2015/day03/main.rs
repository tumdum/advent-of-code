use std::collections::HashSet;
use std::io::Read;

#[derive(Clone,Hash,PartialEq,Eq,Debug)]
struct Pos {
    x: i32,
    y: i32
}

#[derive(Clone, Copy)]
enum Direction {
    Up, Down, Left, Right
}

impl Pos {
    fn move_by(&self, d: Direction) -> Pos {
        match d {
            Direction::Up       => Pos{x: self.x,   y: self.y+1 },
            Direction::Down     => Pos{x: self.x,   y: self.y-1 },
            Direction::Left     => Pos{x: self.x-1, y: self.y   },
            Direction::Right    => Pos{x: self.x+1, y: self.y   },
        }
    }
}

fn parse(c: char) -> Direction {
    match c {
        '^' => Direction::Up,
        'v' => Direction::Down,
        '>' => Direction::Right,
        '<' => Direction::Left,
        _   => unreachable!(),
    }
}

fn solve_a(directions: &[Direction]) -> usize {
    let mut pos = Pos{x: 0, y: 0};
    solve(directions, |_, d, s| { pos = pos.move_by(d); s.insert(pos.clone()); })
}

fn solve_b(directions: &[Direction]) -> usize {
    let mut pos = Pos{x: 0, y: 0};
    let mut robo = Pos{x: 0, y: 0};
    let f = |i, d, s: &mut HashSet<Pos>| {
        if i % 2 == 0 {
            pos = pos.move_by(d);
            s.insert(pos.clone());
        } else {
            robo = robo.move_by(d);
            s.insert(robo.clone());
        }
    };
    solve(directions, f)
}

fn solve<F>(directions: &[Direction], mut f: F) -> usize
    where F: FnMut(usize, Direction, &mut HashSet<Pos>) -> () {
    let mut seen = HashSet::new();
    seen.insert(Pos{x: 0, y: 0});
    directions.iter().enumerate().for_each(|(i, d)| f(i, *d, &mut seen));
    seen.len()
}

fn main() {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf).unwrap();
    let directions : Vec<Direction> = buf.trim().chars().map(parse).collect();
    let a = solve_a(&directions);
    println!("{}", a);
    let b = solve_b(&directions);
    println!("{}", b);
}

#[test]
fn solve_a_test() {
    assert_eq!(2, solve_a(&[Direction::Right]));
    assert_eq!(4, solve_a(&[Direction::Up,Direction::Right,Direction::Down,Direction::Left]));
    assert_eq!(2, solve_a(&[
                          Direction::Up,Direction::Down,
                          Direction::Up,Direction::Down,
                          Direction::Up,Direction::Down,
                          Direction::Up,Direction::Down,
                          Direction::Up,Direction::Down,
                          Direction::Up,Direction::Down,
                          Direction::Up,Direction::Down]));
}

#[test]
fn solve_b_test() {
    assert_eq!(3, solve_b(&[Direction::Up, Direction::Down]));
}
