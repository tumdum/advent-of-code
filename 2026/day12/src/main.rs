use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    io::{Read, stdin},
};

// Cost of going from `from` side to `to` side in a room of type `key`
// expanded `depth` times is `path_len`:
//                   from  to  key  depth  path_len
//                   |     |   |     |     |
type Cost = HashMap<(Dir, Dir, char, u32), u64>;
type P = (i64, i64);

const D: [P; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, PartialOrd, Ord)]
enum Dir {
    L,
    R,
    U,
    D,
}

const DIRS: [Dir; 4] = [Dir::U, Dir::D, Dir::L, Dir::R];

impl Dir {
    fn midpoint(&self, size: usize) -> P {
        let size = size as i64;
        let mid = size / 2;
        match self {
            Dir::L => (0, mid),
            Dir::R => (size - 1, mid),
            Dir::U => (mid, 0),
            Dir::D => (mid, size - 1),
        }
    }

    fn neighbours(&self) -> [Dir; 3] {
        use Dir::*;
        match self {
            L => [R, U, D],
            R => [L, U, D],
            U => [L, R, D],
            D => [L, R, U],
        }
    }

    fn move_from(&self, (x, y): P) -> P {
        match self {
            Dir::L => (x - 1, y),
            Dir::R => (x + 1, y),
            Dir::U => (x, y - 1),
            Dir::D => (x, y + 1),
        }
    }

    fn flip(&self) -> Dir {
        use Dir::*;
        match self {
            L => R,
            R => L,
            U => D,
            D => U,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

fn parse_room(s: &str) -> (char, Room) {
    let parts: Vec<&str> = s.trim().split("\n\n").collect();

    let name = parts[0].chars().nth(6).unwrap();
    let recursive: Vec<Vec<char>> = parts[1].split('\n').map(|l| l.chars().collect()).collect();
    let mundane: Vec<Vec<char>> = parts[2].split('\n').map(|l| l.chars().collect()).collect();

    (name, Room { recursive, mundane })
}

fn char_at(
    rooms: &HashMap<char, Room>,
    start: char,
    (x, y): P,
    depth: u32,
    (w, h): (usize, usize),
) -> Option<char> {
    assert_eq!(w, h);
    let s = w;
    // println!("char_at(rooms, {start}, ({x},{y}), {depth}, ({w}x{h}))");
    let xs = indexes(x, depth, s.try_into().unwrap());
    let ys = indexes(y, depth, s.try_into().unwrap());
    // println!("\tx indexes: {xs:?}");
    // println!("\ty indexes: {ys:?}");
    let Some(xs) = xs else {
        return None;
    };
    let Some(ys) = ys else {
        return None;
    };

    Some(char_at_aux(rooms, start, xs, ys))
}

fn parse_all_rooms(input: &str) -> (HashMap<char, Room>, (usize, usize)) {
    let rooms: Vec<&str> = input.split("\n\n\n").collect();
    // dbg!(&rooms);

    let rooms: HashMap<_, _> = rooms.into_iter().map(|r| parse_room(r)).collect();
    assert!(rooms.len() > 0);
    // dbg!(&rooms);

    let widths: HashSet<usize> = rooms.iter().map(|(_, r)| r.mundane[0].len()).collect();
    let heights: HashSet<usize> = rooms.iter().map(|(_, r)| r.mundane.len()).collect();
    assert_eq!(widths.len(), 1);
    assert_eq!(heights.len(), 1);
    assert_eq!(
        widths.iter().next().unwrap(),
        heights.iter().next().unwrap()
    );

    let w: usize = *widths.iter().next().unwrap();
    let h: usize = *heights.iter().next().unwrap();

    (rooms, (w, h))
}

fn best_mundane_path(
    m: &HashMap<char, Room>,
    start: P,
    depth: u32,
    scale: usize,
    key: char,
    target: Dir,
) -> Option<(u64, HashSet<P>)> {
    let size = scale.pow(depth);
    let target = target.midpoint(size);
    let mut seen: HashSet<P> = Default::default();
    let mut todo: VecDeque<(u64, P)> = Default::default();
    todo.push_back((0, start));
    seen.insert(start);

    while let Some((d, (x, y))) = todo.pop_front() {
        debug_assert_eq!(Some('.'), char_at(m, key, (x, y), depth, (scale, scale)));

        if target == (x, y) {
            return Some((d, seen));
        }

        for (dx, dy) in D {
            let (nx, ny) = (x + dx, y + dy);
            if seen.contains(&(nx, ny)) {
                continue;
            }
            let Some(c) = char_at(m, key, (nx, ny), depth, (scale, scale)) else {
                continue;
            };
            if c != '.' {
                continue;
            }

            seen.insert((nx, ny));
            todo.push_back((d + 1, (nx, ny)));
        }
    }

    None
}

fn best_rec_path(
    m: &HashMap<char, Room>,
    room_key: char,
    from_dir: Dir,
    to_dir: Dir,
    depth: u32,
    cost: &Cost,
) -> Option<u64> {
    let room = &m[&room_key].recursive;
    let bounds = 0..room.len() as i64;
    let from = (from_dir.midpoint(room.len()), from_dir);
    let to = (to_dir.midpoint(room.len()), to_dir);
    type State = (P, Dir);

    let mut todo: BinaryHeap<(Reverse<u64>, State)> = Default::default();
    let mut done = HashSet::new();
    todo.push((Reverse(0), from));
    while let Some((Reverse(total_d), state)) = todo.pop() {
        if state == to {
            return Some(total_d);
        }
        if !done.insert(state) {
            continue;
        }

        let ((x, y), side) = state;
        let (nx, ny) = side.move_from((x, y));
        if bounds.contains(&nx) && bounds.contains(&ny) {
            todo.push((Reverse(total_d + 1), ((nx, ny), side.flip())));
        }

        let child_key = room[y as usize][x as usize];
        for exit_side in side.neighbours() {
            if let Some(d) = cost.get(&(side, exit_side, child_key, depth - 1)) {
                todo.push((Reverse(total_d + d), ((x, y), exit_side)));
            }
        }
    }
    None
}

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let (rooms, (w, h)) = parse_all_rooms(&input);
    assert_eq!(w, h);

    let scale = w;

    let mut cost: Cost = Default::default();
    for depth in 1..=10 {
        for key in rooms.keys() {
            for from in DIRS {
                for to in DIRS {
                    if from == to {
                        continue;
                    }

                    let size = scale.pow(depth);
                    let pfrom = from.midpoint(size);
                    // let pto = to.midpoint(size);
                    // println!(
                    //     "d: {depth:3} size: {size} k: {key}: {from:?}->{to:?} => {pfrom:?}->{pto:?}"
                    // );

                    if depth == 1 {
                        if let Some((path_len, _)) =
                            best_mundane_path(&rooms, pfrom, depth, scale, *key, to)
                        {
                            cost.insert((from, to, *key, depth), path_len);
                        }
                    } else {
                        if let Some(d) = best_rec_path(&rooms, *key, from, to, depth, &cost) {
                            cost.insert((from, to, *key, depth), d);
                        }
                    }
                }
            }
        }
        // println!("after filling depth {depth}: {cost:?}");
    }

    println!("{}", cost[&(Dir::L, Dir::R, 'T', 10)]);
}

// fn print(rooms: &HashMap<char, Room>, depth: u32, scale: usize, seen: &HashSet<P>, key: char) {
//     println!("                 11111 11111 22222 22222 33333 33333");
//     println!("     01234 56789 01234 56789 01234 56789 01234 56789");
//     for y in 0..scale.pow(depth) {
//         print!("{y:3}  ");
//         for x in 0..scale.pow(depth) {
//             if seen.contains(&(x.try_into().unwrap(), y.try_into().unwrap())) {
//                 print!("O");
//             } else {
//                 let c = char_at(
//                     &rooms,
//                     key,
//                     (x.try_into().unwrap(), y.try_into().unwrap()),
//                     depth,
//                     (scale, scale),
//                 )
//                 .unwrap();
//                 print!("{c}");
//             }
//             if (x + 1) % scale == 0 {
//                 print!(" ");
//             }
//         }
//         println!();
//         if (y + 1) % scale == 0 {
//             println!();
//         }
//     }
// }

fn char_at_aux(
    rooms: &HashMap<char, Room>,
    current: char,
    mut xs: Vec<usize>,
    mut ys: Vec<usize>,
) -> char {
    // println!(
    //     "current: {current} => {:?}",
    //     xs.iter().zip(ys.iter()).collect::<Vec<_>>()
    // );
    debug_assert_eq!(xs.len(), ys.len());
    debug_assert!(xs.len() > 0);
    let (x, y) = (*xs.last().unwrap(), *ys.last().unwrap());
    let room = rooms.get(&current).unwrap();
    if xs.len() == 1 {
        return room.mundane[y][x];
    }

    let next = room.recursive[y][x];
    xs.pop();
    ys.pop();
    char_at_aux(rooms, next, xs, ys)
}

#[test]
fn test_example() {
    let input = include_str!("../test.txt");
    let (rooms, (w, h)) = parse_all_rooms(&input);

    assert_eq!(None, char_at(&rooms, 'T', (-1, -1), 1, (w, h)));
    assert_eq!(None, char_at(&rooms, 'T', (5, 5), 1, (w, h)));

    for (name, room) in &rooms {
        for x in 0..w {
            for y in 0..h {
                let expected = room.mundane[y as usize][x as usize];
                assert_eq!(
                    expected,
                    char_at(
                        &rooms,
                        *name,
                        (x.try_into().unwrap(), y.try_into().unwrap()),
                        1,
                        (w, h)
                    )
                    .unwrap()
                );
            }
        }
    }

    println!("== MARK ==");

    //
    //             111111111122222
    //   0123456789012345678901234
    //   0000011111222223333344444
    //   0123401234012340123401234
    let rows = [
        "##.####.####.####.####.##",
        "###.##..####..###..####.#",
        "..#....#....#....#....#..",
        "#.#####..##..###..###.###",
        "##.####.####.####.####.##",
    ];
    for y in 0..rows.len() {
        for (x, c) in rows[y].chars().enumerate() {
            assert_eq!(
                c,
                char_at(
                    &rooms,
                    'T',
                    (x.try_into().unwrap(), y.try_into().unwrap()),
                    2,
                    (w, h)
                )
                .unwrap()
            );
        }
    }
}

fn indexes(v: i64, lvl: u32, base: i64) -> Option<Vec<usize>> {
    let max = base.pow(lvl);
    if v >= max || v < 0 {
        return None;
    }
    let mut ret = vec![];
    let mut curr = v;
    for _ in 0..lvl {
        let idx = curr % base;
        ret.push(idx.try_into().unwrap());
        let next = curr / base;
        curr = next;
    }
    Some(ret)
}

#[test]
fn test_indexes() {
    // scale = 3
    //           11111111112222222222333333
    // 012345678901234567890123456789012345
    //
    // 000000000000000000000000000111111111 lvl=4
    // 000000000111111111222222222000000000     3
    // 000111222000111222000111222000111222     2
    // 012012012012012012012012012012012012     1

    assert_eq!(vec![2, 2, 0, 1], indexes(35, 4, 3).unwrap());
    assert_eq!(None, indexes(35, 3, 3));
    assert_eq!(None, indexes(35, 2, 3));
    assert_eq!(None, indexes(35, 1, 3));

    assert_eq!(vec![1, 2, 0, 1], indexes(34, 4, 3).unwrap());
    assert_eq!(vec![0, 2, 0, 1], indexes(33, 4, 3).unwrap());
    assert_eq!(vec![2, 1, 0, 1], indexes(32, 4, 3).unwrap());
    assert_eq!(vec![2, 2, 2, 0], indexes(26, 4, 3).unwrap());
    assert_eq!(vec![2, 2, 2], indexes(26, 3, 3).unwrap());
    assert_eq!(None, indexes(27, 3, 3));
}
