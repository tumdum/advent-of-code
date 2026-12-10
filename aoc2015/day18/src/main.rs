use std::{collections::HashSet, io::stdin};

const N: [(i32, i32); 8] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (1, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
];

type P = (i32, i32);

fn neighbours_of(s: P, on: &HashSet<P>) -> HashSet<P> {
    N.into_iter()
        .filter(|p| on.contains(&(s.0 + p.0, s.1 + p.1)))
        .collect()
}

#[derive(Clone)]
struct Map {
    on: HashSet<P>,
    w: usize,
    h: usize,
}

impl Map {
    fn new(lines: Vec<String>) -> Self {
        let h = lines.len();
        let w = lines[0].len();
        let mut on: HashSet<P> = HashSet::default();
        for y in 0..h {
            let line: Vec<char> = lines[y].chars().collect();
            for x in 0..w {
                if line[x] == '#' {
                    on.insert((x.try_into().unwrap(), y.try_into().unwrap()));
                }
            }
        }
        Self { on, w, h }
    }

    fn print(&self) {
        for y in 0..self.h {
            for x in 0..self.w {
                if self
                    .on
                    .contains(&(x.try_into().unwrap(), y.try_into().unwrap()))
                {
                    print!("#");
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }

    fn next(&self, part2: bool) -> Self {
        let mut on: HashSet<P> = HashSet::default();
        for y in 0..self.h {
            for x in 0..self.w {
                let s: P = (x.try_into().unwrap(), y.try_into().unwrap());
                let n = neighbours_of(s, &self.on);
                if self.on.contains(&s) {
                    if n.len() == 2 || n.len() == 3 {
                        on.insert(s);
                    }
                } else {
                    if n.len() == 3 {
                        on.insert(s);
                    }
                }
            }
        }

        Self {
            on,
            w: self.w,
            h: self.h,
        }
    }

    fn force_stuck(&mut self) {
        self.on.insert((0, 0));
        self.on.insert((self.w as i32 - 1, 0));
        self.on.insert((0, self.h as i32 - 1));
        self.on.insert((self.w as i32 - 1, self.h as i32 - 1));
    }
}

fn steps(m: &Map, n: usize) -> Map {
    let mut m = m.clone();
    for _ in 0..n {
        m = m.next(false);
    }
    m
}

fn steps_p2(m: &Map, n: usize) -> Map {
    let mut m = m.clone();
    for _ in 0..n {
        m.force_stuck();
        m = m.next(true);
        m.force_stuck();
        // m.print();
        // println!();
    }
    m
}

fn main() {
    let lines: Result<Vec<_>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    let m = Map::new(lines);
    // m.print();
    // println!();

    let m_next = steps(&m, 100);
    println!("{}", m_next.on.len());

    let m_next = steps_p2(&m, 100);
    println!("{}", m_next.on.len());
}
