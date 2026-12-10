use std::io::BufRead;
use std::cell::RefCell;

use std::collections::{VecDeque,BTreeSet,BTreeMap,HashSet,HashMap};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Pos {
    x: i64,
    y: i64,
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

fn print<T: std::fmt::Display>(m: &HashMap<Pos, T>, default: &T) {
    let min_x = m.keys().map(|p| p.x).min().unwrap();
    let max_x = m.keys().map(|p| p.x).max().unwrap();
    let min_y = m.keys().map(|p| p.y).min().unwrap();
    let max_y = m.keys().map(|p| p.y).max().unwrap();
    println!();
    println!("              11111111112222222222333333344444444445555555555666666666677777777778888");
    println!("    012345678901234567890123456789012345601234567890123456789012345678901234567890123");
    for y in min_y..=max_y {
        print!("{:3} ", y);
        for x in min_x..=max_x {
            print!("{}", m.get(&Pos{x, y}).unwrap_or(default));
        }
        println!("{:3} ", y);
    }
    println!("              11111111112222222222333333344444444445555555555666666666677777777778888");
    println!("    012345678901234567890123456789012345601234567890123456789012345678901234567890123");
}

fn path(from: &Pos, to: &Pos, keys: &BTreeSet<char>, map: &HashMap<Pos, char>) -> Vec<Pos> {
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
        for n in next.neighbours(|p| !seen.contains(p) && is_free(map.get(p).unwrap_or(&'#'), &keys)) {
            prev.insert(n.clone(), next.clone());
            todo.push_back(n.clone());
            if &n == to {
                todo.clear();
            }
        }
    }
    if let None = prev.get(&to) {
        return vec![]
    }

    let mut ret = vec![];
    let mut current = to.clone();
    while &current != from {
        ret.push(current.clone());
        current = prev.get(&current).unwrap().clone();
    }
    ret.push(current.clone());
    ret
}

fn is_key(c: &char) -> bool {
    c.is_ascii_lowercase() && *c != '#' && *c != '.'
}

fn is_door(c: &char) -> bool {
    !c.is_ascii_lowercase() && *c != '#' && *c != '.'
}

fn is_free(c: &char, keys: &BTreeSet<char>) -> bool {
    *c == '.' || is_key(c) || (is_door(c) && keys.contains(&c.to_lowercase().next().unwrap()))
}

fn get_keys(maze: &HashMap<Pos, char>) -> HashMap<char, Pos> {
    maze
        .iter()
        .filter(|c| *c.1 != '@' && *c.1 != '.' && *c.1 != '#')
        .filter(|c| c.1.is_ascii_lowercase())
        .map(|p| (p.1.clone(), p.0.clone()))
        .collect()
}

fn open(maze: &mut HashMap<Pos, char>, c: char) {
    if let Some(pos) = maze.iter().find(|p| p.1 == &c) {
        maze.insert(pos.0.clone(), '.');
    }
}

fn open_doors(m: &HashMap<Pos, char>, have_keys: &BTreeSet<char>) -> HashMap<Pos, char> {
    let mut maze = m.clone();
    for door in have_keys.iter().map(|c| c.to_uppercase().next().unwrap()) {
        open(&mut maze, door);
        open(&mut maze, door.to_lowercase().next().unwrap());
    }
    maze
}

fn solve_a(current: &Pos, have_keys: &BTreeSet<char>, maze: &HashMap<Pos, char>, sum: usize, best: &RefCell<usize>, mut cache: &mut HashMap<(BTreeSet<char>, Pos), (usize, usize)>) -> Option<usize> {
    if let Some((s,total)) = cache.get(&(have_keys.clone(), current.clone())) {
        if *s <= sum {
            return Some(*total)
        }
    }
    if sum >= *best.borrow() {
        return None;
    }
    let keys_to_get = get_keys(&maze);
    if keys_to_get.is_empty() {
        if sum < *best.borrow() {
            best.replace(sum);
        }
        println!("Done {} best {:?}" , sum, best);
        return Some(sum);
    }
    let mut by_keys : Vec<(usize, Pos, BTreeSet<char>)> = vec![];
    for key in &keys_to_get {
        let p = path(current, &key.1, &have_keys, &maze);
        if p.is_empty() {
            continue;
        }
        let p_len = p.len()-1;
        let mut new_have_keys = have_keys.clone();
        new_have_keys.extend(p.iter().map(|p| maze.get(p).unwrap_or(&'#').clone()).filter(is_key));
        by_keys.push((p_len, key.1.clone(), new_have_keys));
    }
    by_keys.sort_by_key(|(_,_,ks)| ks.len());
    let mut all = vec![];
    for (p_len, new_current, new_have_keys) in by_keys.iter().rev() {
        if sum == 0 {
            println!("> {:?}", new_current);
        }
        let new_maze = open_doors(&maze, &new_have_keys);
        let s = solve_a(&new_current, &new_have_keys, &new_maze, sum+p_len, &best, &mut cache);
        if s.is_none() {
            continue;
        }
        let s = s.unwrap();
        all.push(s);
    }
    let ret = all.iter().min().cloned();
    if let Some(v) = ret {
        cache.insert((have_keys.clone(), current.clone()), (sum,v));
    }
    ret
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Pos4 {
    current: Vec<Pos>,
}

impl Pos4 {
    fn neighbours<F: Fn(&Pos4)->bool>(&self, f: F) -> HashSet<Pos4> {
        let mut ret = HashSet::new();
        for i in 0..self.current.len() {
            let local_n = self.current[i].neighbours(|_| true);
            for n in &local_n {
                let mut new = self.clone();
                new.current[i] = n.clone();
                if f(&new) {
                    ret.insert(new);
                }
            }
        }
        ret
    }
}

fn prepare_b(m: &HashMap<Pos, char>, old_start: &Pos) -> (Pos4, HashMap<Pos, char>) {
    let mut copy = m.clone();
    copy.insert(old_start.clone(), '#');
    copy.insert(old_start.move_by(Dir::N), '#');
    copy.insert(old_start.move_by(Dir::S), '#');
    copy.insert(old_start.move_by(Dir::E), '#');
    copy.insert(old_start.move_by(Dir::W), '#');
    let starts = [
        old_start.move_by(Dir::E).move_by(Dir::N),
        old_start.move_by(Dir::E).move_by(Dir::S),
        old_start.move_by(Dir::W).move_by(Dir::N),
        old_start.move_by(Dir::W).move_by(Dir::S),
    ];
    for s in &starts {
        copy.insert(s.clone(), '.');
    }
    print(&copy, &'#');
    (Pos4{current: starts.to_vec()}, copy)
}

#[derive(Debug, Eq, Clone)]
struct State {
    keys: BTreeSet<char>,
    positions: Vec<Pos>,
    len: usize,
}

impl PartialEq for State {
    fn eq(&self, o: &Self) -> bool {
        self.keys == o.keys && self.positions == o.positions
    }
}

impl std::hash::Hash for State {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.keys.hash(state);
        self.positions.hash(state);
    }
}

impl State {
    fn possible_target_keys(&self, m: &HashMap<Pos, char>) -> HashMap<char, Pos> {
        m.iter().filter(|(p, c)| is_key(&c)).filter(|(p,c)| !self.keys.contains(&c)).map(|(p,c)|(*c,p.clone())).collect()
    }

    fn neighbours(&self, m: &HashMap<Pos, char>, paths: &mut HashMap<(Pos, Pos, BTreeSet<char>), Vec<Pos>>) -> HashSet<State> {
        let mut m = m.clone();
        let mut ret = HashSet::new();
        let keys = self.possible_target_keys(&m);
        for (name, key_pos) in &keys {
            for i in 0..self.positions.len() {
                if let Some(p) = paths.get(&(self.positions[i].clone(), key_pos.clone(), self.keys.clone())) {
                    // assert_eq!(p, &path(&self.positions[i], key_pos, &self.keys, &m));
                    // println!("Used cache!");
                    let mut copy = self.clone();
                    copy.positions[i] = key_pos.clone();
                    copy.len += p.len()-1;
                    copy.keys.extend(p.iter().map(|p| m.get(p).unwrap_or(&'#').clone()).filter(is_key));
                    ret.insert(copy);
                } else {
                    let p = path(&self.positions[i], key_pos, &self.keys, &m);
                    if !p.is_empty() {
                        paths.insert((self.positions[i].clone(), key_pos.clone(), self.keys.clone()), p.clone());
                        let mut copy = self.clone();
                        copy.positions[i] = key_pos.clone();
                        copy.len += p.len()-1;
                        copy.keys.extend(p.iter().map(|p| m.get(p).unwrap_or(&'#').clone()).filter(is_key));
                        ret.insert(copy);
                    }
                }
            }
        }
        ret
    }
}

fn get_best(m: &mut HashSet<State>, rand: usize) -> State {
    if rand % 100 == 0 {
        let ret = m.iter().min_by_key(|s| s.len).unwrap().clone();
        m.remove(&ret);
        return ret;
    }
    let ret = m.iter().max_by_key(|s| s.keys.len()).unwrap().clone();
    m.remove(&ret);
    ret
}

fn cleanup(m: &mut HashSet<State>, max_len: usize, seen: &HashMap<(BTreeSet<char>, Vec<Pos>), usize>) {
    let mut copy : HashSet<State> = m.iter()
        .filter(|s| s.len < max_len)
        .filter(|s| if let Some(l) = seen.get(&(s.keys.clone(), s.positions.clone())) { s.len <= *l } else { true })
        .cloned().collect();
    *m = copy;
}

fn solve_b(m: &HashMap<Pos, char>, start: &Pos4) {
    let mut state = State{keys: BTreeSet::new(), positions: start.current.clone(), len: 0};
    let mut paths : HashMap<(Pos, Pos, BTreeSet<char>), Vec<Pos>> = HashMap::new();
    let all_keys = get_keys(&m).keys().cloned().collect(); 

    let mut todo = HashSet::new();
    todo.insert(state);
    /*
    let mut todo = VecDeque::new();
    todo.push_back(state);
    */

    let mut prev = HashMap::new();
    let mut seen = HashMap::new();
    let mut best = 9999999;
    let mut c = 0;

    while !todo.is_empty() {
        c += 1;
        cleanup(&mut todo, best, &seen);
        if c%1000 == 0 {
            let mut v = todo.iter().map(|s| s.len).collect::<Vec<_>>();
            v.sort();
            println!("best: {} med: {} size {}", best, v[v.len()/2], v.len());
            println!("todo size: {} most keys: {:?} min: {:?}", todo.len(),
                todo.iter().map(|s| s.keys.len()).max(),
                todo.iter().map(|s| s.keys.len()).min());
            println!("len max: {:?} min: {:?}",
                todo.iter().map(|s| s.len).max(),
                todo.iter().map(|s| s.len).min());
        }
        let next = get_best(&mut todo, c);
        // let next = todo.pop_front().unwrap();
        if next.keys == all_keys {
            if best > next.len {
                best = next.len;
                println!("Found {:?}", next.len);
                println!("todo size: {} most keys: {:?} min: {:?}", todo.len(),
                    todo.iter().map(|s| s.keys.len()).max(),
                    todo.iter().map(|s| s.keys.len()).min());
                println!("{:?}", todo.iter().map(|s| s.len).collect::<BTreeSet<_>>());
            }
            continue;
        }
        // println!("Next state: {:?}", next);
        let neighbours = next.neighbours(&m, &mut paths);
        // println!("Neighbours of {:?}: {:?}", next, neighbours.len());
        for n in neighbours {
            if n.len > best {
                continue
            }
            if let Some(best_len) = seen.get(&(n.keys.clone(), n.positions.clone())) {
                if *best_len < n.len {
                    continue;
                }
            }
            seen.insert((n.keys.clone(), n.positions.clone()), n.len);
            prev.insert(n.clone(), next.clone());
            todo.insert(n);
            // todo.push_back(n);
        }
    }

    // 2498 is too high
    // 1908 is too high

    unimplemented!()
}

fn main() {
    let maze : Vec<Vec<char>> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|s| s.unwrap().chars().collect())
        .collect();
    let mut maze : HashMap<_, char> = maze.iter()
        .enumerate()
        .flat_map(|(row, line)| 
             line.iter()
                 .enumerate()
                 .map(move |(col, c)| (Pos{x: col as i64, y: row as i64}, *c)))
        .collect();
    print(&maze, &'#');

    let start = maze.iter().find(|p| *p.1 == '@').unwrap().0.clone();
    let mut have_keys : BTreeSet<char> = BTreeSet::new();
    open(&mut maze, '@');
    println!("get keys: {}", get_keys(&maze).len());
    let best = RefCell::new(888888);
    let mut cache : HashMap<(BTreeSet<char>, Pos), (usize, usize)> = HashMap::new();
    // dbg!(solve_a(&start, &have_keys, &maze, 0, &best, &mut cache));
    let (start, maze) = prepare_b(&maze, &start);
    solve_b(&maze, &start);
}
