use std::collections::{HashSet, VecDeque};

type P = (i32, i32);

const OPEN: &str = "bcdef";
// up, down, left, right
const DPOS: [P; 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
const D: [char; 4] = ['U', 'D', 'L', 'R'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Door {
    Opened,
    Closed,
}

fn hash(passcode: &str, path: &str) -> [(P, char, Door); 4] {
    let mut c = md5::Context::new();
    c.consume(passcode);
    c.consume(path);
    let c = format!("{:x}", c.finalize());
    let c: Vec<(P, char, Door)> = c
        .chars()
        .take(4)
        .map(|c| {
            if OPEN.contains(c) {
                Door::Opened
            } else {
                Door::Closed
            }
        })
        .zip(DPOS.into_iter())
        .map(|(d, p)| (p, d))
        .zip(D.into_iter())
        .map(|((p, d), c)| (p, c, d))
        .collect();

    c.try_into().unwrap()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    pass: String,
    path: String,
    pos: P,
}

impl State {
    fn new(pass: &str) -> Self {
        Self {
            pass: pass.to_owned(),
            path: String::new(),
            pos: (0, 0),
        }
    }

    fn next(&self) -> Vec<Self> {
        let mut ret = vec![];
        let curr = hash(&self.pass, &self.path);
        for ((dx, dy), c, door) in curr {
            if door == Door::Closed {
                continue;
            }
            let (nx, ny) = (self.pos.0 + dx, self.pos.1 + dy);
            if nx < 0 || ny < 0 || nx > 3 || ny > 3 {
                continue;
            }
            let mut next = self.clone();
            next.pos = (nx, ny);
            next.path.push(c);
            ret.push(next);
        }
        ret
    }
}

fn bfs_shortest(start: State) -> String {
    let mut todo = VecDeque::new();
    todo.push_back(start);

    while let Some(c) = todo.pop_front() {
        if c.pos == (3, 3) {
            return c.path;
        }

        for next in c.next() {
            todo.push_back(next);
        }
    }

    unreachable!()
}
fn bfs_longest(start: State) -> String {
    let mut seen: HashSet<State> = Default::default();
    let mut todo = VecDeque::new();
    todo.push_back(start);
    let mut last = String::new();

    while let Some(c) = todo.pop_front() {
        if !seen.insert(c.clone()) {
            continue;
        }
        if c.pos == (3, 3) {
            last = c.path;
            continue;
        }

        for next in c.next() {
            todo.push_back(next);
        }
    }

    last
}

fn main() {
    println!("{}", bfs_shortest(State::new("vwbaicqe")));
    println!("{}", bfs_longest(State::new("vwbaicqe")).len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_next() {
        let s = State::new("hijkl");
        assert_eq!(s.next().first().unwrap().path, "D");
        assert_eq!(dbg!(s.next()).len(), 1);
        assert_eq!(dbg!(s.next().first().unwrap().next()).len(), 2);
    }
    #[test]
    fn test_hash() {
        use Door::*;
        assert_eq!(
            [
                ((0, -1), 'U', Opened),
                ((0, 1), 'D', Opened),
                ((-1, 0), 'L', Opened),
                ((1, 0), 'R', Closed)
            ],
            hash("hijkl", "")
        );
        assert_eq!(
            [
                ((0, -1), 'U', Opened),
                ((0, 1), 'D', Closed),
                ((-1, 0), 'L', Opened),
                ((1, 0), 'R', Opened)
            ],
            hash("hijkl", "D")
        );
        assert_eq!(
            [
                ((0, -1), 'U', Closed),
                ((0, 1), 'D', Closed),
                ((-1, 0), 'L', Closed),
                ((1, 0), 'R', Closed)
            ],
            hash("hijkl", "DR")
        );
        assert_eq!(
            [
                ((0, -1), 'U', Closed),
                ((0, 1), 'D', Closed),
                ((-1, 0), 'L', Closed),
                ((1, 0), 'R', Opened)
            ],
            hash("hijkl", "DU")
        );
        assert_eq!(
            [
                ((0, -1), 'U', Closed),
                ((0, 1), 'D', Closed),
                ((-1, 0), 'L', Closed),
                ((1, 0), 'R', Closed)
            ],
            hash("hijkl", "DUR")
        );
    }

    #[test]
    fn test_bfs() {
        assert_eq!("DDRRRD", bfs_shortest(State::new("ihgpwlah")));
        assert_eq!("DDUDRLRRUDRD", bfs_shortest(State::new("kglvqrro")));
        assert_eq!(
            "DRURDRUDDLLDLUURRDULRLDUUDDDRR",
            bfs_shortest(State::new("ulqzkmiv"))
        );
    }

    #[test]
    fn test_bfs2() {
        assert_eq!(370, bfs_longest(State::new("ihgpwlah")).len());
        assert_eq!(492, bfs_longest(State::new("kglvqrro")).len());
        assert_eq!(830, bfs_longest(State::new("ulqzkmiv")).len());
    }
}
