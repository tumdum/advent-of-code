use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap, HashSet},
    io::stdin,
};

type P = (i8, i8);

const D: [P; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
struct Node {
    size: i32,
    used: i32,
}

type Nodes = BTreeMap<P, Node>;

impl Node {
    fn can_fit(&self, other: &Self) -> bool {
        other.used > 0 && self.avail() >= other.used
    }

    fn avail(&self) -> i32 {
        self.size - self.used
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct State {
    g: P,
    empty: P,
}

impl State {
    fn new(nodes: Nodes) -> (BTreeSet<P>, P, Self) {
        let g = nodes
            .iter()
            .filter(|((_, y), _)| *y == 0)
            .max_by_key(|((x, _), _)| x)
            .unwrap()
            .0
            .clone();

        let maxx = nodes.keys().map(|p| p.0).max().unwrap();
        let maxy = nodes.keys().map(|p| p.1).max().unwrap();

        let mut walls = BTreeSet::new();
        let mut empty = P::default();
        for (p, n) in nodes {
            if n.used == 0 {
                empty = p;
            } else if n.size > 100 {
                // Arbitrarly chosen based on my input - all cells are
                // similar except for a "wall" created out of huge ('#') nodes
                walls.insert(p);
            }
        }

        (walls, (maxx, maxy), Self { g, empty })
    }

    fn move_empty_to(&self, walls: &BTreeSet<P>, (maxx, maxy): P) -> Vec<P> {
        let (px, py) = self.empty;
        let mut ret = vec![];
        for (dx, dy) in D {
            let (nx, ny) = (px + dx, py + dy);
            if nx < 0 || ny < 0 || nx > maxx || ny > maxy {
                continue;
            }
            if !walls.contains(&(nx, ny)) {
                ret.push((nx, ny))
            }
        }
        ret
    }

    fn make_empty_move(&self, to: P) -> Self {
        let mut ret = self.clone();

        if self.g == to {
            ret.g = self.empty;
            ret.empty = self.g;
            return ret;
        }

        ret.empty = to;
        ret
    }

    fn possible_moves(&self, walls: &BTreeSet<P>, max: P) -> Vec<Self> {
        self.move_empty_to(walls, max)
            .into_iter()
            .map(|to| self.make_empty_move(to))
            .collect()
    }

    fn to_go(&self) -> usize {
        self.g.0 as usize + self.g.1 as usize
    }
}

fn parse(s: &str) -> (P, Node) {
    let s: Vec<_> = s.split_whitespace().collect();
    let name = s[0].strip_prefix("/dev/grid/node-").unwrap();
    let pos: Vec<i8> = name
        .split('-')
        .map(|v| v.replace('x', "").replace('y', ""))
        .map(|v| v.parse().unwrap())
        .collect();
    let pos = (pos[0], pos[1]);
    let size = s[1].replace('T', "").parse().unwrap();
    let used = s[2].replace('T', "").parse().unwrap();
    let avail: i32 = s[3].replace('T', "").parse().unwrap();
    let node = Node { size, used };
    assert_eq!(avail, node.avail());
    (pos, node)
}

fn find_p1_moves(nodes: &Nodes) -> HashSet<(P, P)> {
    let mut ret: HashSet<(P, P)> = Default::default();
    for (p1, n1) in nodes {
        for (p2, n2) in nodes {
            if p1 != p2 && n2.can_fit(&n1) {
                ret.insert((*p1, *p2));
            }
        }
    }
    ret
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let nodes: Nodes = lines
        .unwrap()
        .into_iter()
        .filter(|l| l.starts_with("/dev/grid/"))
        .map(|s| parse(&s))
        .collect();

    let part1 = find_p1_moves(&nodes).len();
    println!("{part1}");

    let (walls, max, state) = State::new(nodes);

    println!("{}", find_moves(state, &walls, max));
}

fn find_moves(start: State, walls: &BTreeSet<P>, max: P) -> usize {
    let mut seen: HashSet<State> = HashSet::default();
    let mut todo = BinaryHeap::default();
    todo.push((Reverse(start.to_go()), Reverse(0), start));

    while let Some((_total_est, Reverse(d), state)) = todo.pop() {
        if state.g == (0, 0) {
            return d;
        }

        for next_state in state.possible_moves(walls, max) {
            if !seen.contains(&next_state) {
                todo.push((
                    Reverse(d + 1 + next_state.to_go()),
                    Reverse(d + 1),
                    next_state.clone(),
                ));
                seen.insert(next_state);
            }
        }
    }
    unreachable!()
}
