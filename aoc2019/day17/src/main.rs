mod intcode;

use std::collections::{BTreeMap,HashSet,HashMap};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Pos {
    x: intcode::Word,
    y: intcode::Word,
}

fn is_free(c: &char) -> bool {
    *c != '.'
}

impl Pos {
    fn move_by(&self, dir: &Dir) -> Pos {
        match dir {
            Dir::U => Pos{x: self.x, y: self.y-1},
            Dir::D => Pos{x: self.x, y: self.y+1},
            Dir::L => Pos{x: self.x-1, y: self.y},
            Dir::R => Pos{x: self.x+1, y: self.y},
        }
    }

    fn next_unseen(&self, seen: &HashSet<Pos>, m: &HashMap<Pos, char>) -> Option<Pos> {
        [ self.move_by(&Dir::U), self.move_by(&Dir::D), self.move_by(&Dir::L), self.move_by(&Dir::R) ]
            .iter()
            .filter(|p| !seen.contains(p))
            .filter(|p| m.get(p).unwrap_or(&'.') != &'.')
            .cloned().next()
    }

    fn rotate_to(&self, next: &Pos, dir: &Dir) -> (Rotation, Dir) {
        if next.x == self.x {
            assert!(*dir == Dir::L || *dir == Dir::R);
            let target = if self.y > next.y { Dir::U } else { Dir::D };
            return dir.to(&target);
        } else if next.y == self.y {
            assert!(*dir == Dir::U || *dir == Dir::D);
            let target = if next.x > self.x { Dir::R } else { Dir::L };
            return dir.to(&target);
        }
        unimplemented!()
    }
}

fn print<T: std::fmt::Display>(m: &HashMap<Pos, T>, default: &T) {
    let min_x = m.keys().map(|p| p.x).min().unwrap();
    let max_x = m.keys().map(|p| p.x).max().unwrap();
    let min_y = m.keys().map(|p| p.y).min().unwrap();
    let max_y = m.keys().map(|p| p.y).max().unwrap();
    println!();
    println!("    0123456789012345678901234567890123456");
    println!("              111111111122222222223333333");
    for y in min_y..=max_y {
        print!("{:3} ", y);
        for x in min_x..=max_x {
            print!("{}", m.get(&Pos{x, y}).unwrap_or(default));
        }
        println!("{:3} ", y);
    }
    println!("    0123456789012345678901234567890123456");
    println!("              111111111122222222223333333");
}

fn move_robot(prog: &[intcode::Word]) -> Vec<Vec<char>> {
    let mut ret : Vec<Vec<char>> = vec![vec![]];
    let input = || { panic!() };
    let output = |i: &intcode::Word| {
        let c = *i as u8 as char;
        if c != '\n' {
            ret.last_mut().unwrap().push(c);
        } else {
            ret.push(vec![]);
        }
    };
    let prog = intcode::Program::new(&prog);
    intcode::run_internal(prog, input, output);
    ret
}

#[derive(Debug, PartialEq, Clone)]
enum Rotation { Left, Right }

#[derive(Debug, PartialEq)]
enum Dir { U, D, L, R }

impl Dir {
    fn left(&self) -> Dir {
        match self {
            Dir::U => Dir::L,
            Dir::L => Dir::D,
            Dir::D => Dir::R,
            Dir::R => Dir::U,
        }
    }

    fn right(&self) -> Dir {
        self.left().left().left()
    }

    fn to(&self, o: &Dir) -> (Rotation, Dir) {
        if self.left() == *o {
            (Rotation::Left, self.left())
        } else if self.right() == *o {
            (Rotation::Right, self.right())
        } else {
            unreachable!()
        }
    }
}

fn is_robot(c: char) -> bool {
    c == '<' || c == '>' || c == '^' || c == 'v'
}

fn move_in_direction(start: &Pos, dir: &Dir, m: &HashMap<Pos, char>) -> Vec<Pos> {
    let mut ret = vec![start.clone()];
    let mut current = start.clone();
    loop {
        let next = current.move_by(dir);
        if !is_free(m.get(&next).unwrap_or(&'.')) {
            break;
        }
        ret.push(next.clone());
        current = next;
    }
    ret
}

#[derive(PartialEq)]
enum Command {
    Rotate(Rotation),
    Move(usize),
}

impl std::fmt::Debug for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Command::*;
        use Rotation::*;
        match self {
            Rotate(Left)  => write!(f, "L"),
            Rotate(Right) => write!(f, "R"),
            Move(n)       => write!(f, "{:x}", n),
        }
    }
}

fn find_path(m: &HashMap<Pos, char>) -> Vec<Command> {

    let mut commands = vec![];
    let mut seen : HashSet<Pos> = HashSet::new();
    let mut dir = Dir::U;
    let mut pos = m.iter().find(|(_, v)| is_robot(**v)).unwrap().0.clone();
    seen.insert(pos.clone());

    loop {
        let next = pos.next_unseen(&seen, m);
        if next.is_none() {
            break;
        }
        let next = next.unwrap();
        let (rot, next_dir) = pos.rotate_to(&next, &dir);
        dir = next_dir;
        commands.push(Command::Rotate(rot.clone()));
        let mov = move_in_direction(&pos, &dir, &m);
        let move_len = mov.len()-1;
        commands.push(Command::Move(move_len));
        pos = mov.last().unwrap().clone();
        seen.extend(mov);
    }
    commands
}

fn lcs(s: &str, name: &str) -> BTreeMap<usize, (String, String)> {
    let mut m = BTreeMap::new();
    for start in 0..s.len()-1 {
        for end in start+1..s.len()-1 {
            let what = &s[start..end];
            if what.len() == 1 {
                continue;
            }
            if what.len()*2-1 > 20 {
                continue;
            }
            if what.find('A').is_some() || what.find('B').is_some() {
                continue;
            }
            let a = aho_corasick::AhoCorasick::new(&[what]);
            let c = a.find_iter(s).count();
            if c == 1 {
                continue;
            }
            let dst = a.replace_all(s, &[name]);
            m.insert(dst.len(), (what.to_string(), dst));
        }
    }
    m
}

fn compress_to_funs(s: &str) -> (String, String, String, String) {
    for (_, (whata, next)) in lcs(s, "A") {
        for (_, (whatb, next)) in lcs(&next, "B") {
            for (_, (whatc, next)) in lcs(&next, "C") {
                if next.chars().all(|c| c == 'A' || c == 'B' || c == 'C') {
                    return (next.to_string(),
                        whata.to_string(),
                        whatb.to_string(),
                        whatc.to_string()
                    );
                }
            }
        }
    }
    unreachable!();
}

fn char_in_int(c: char) -> usize {
    usize::from_str_radix(&format!("{}", c), 16).unwrap()
}

#[test]
fn char_in_int_test() {
    assert_eq!(0, char_in_int('0'));
    assert_eq!(1, char_in_int('1'));
    assert_eq!(2, char_in_int('2'));
    assert_eq!(3, char_in_int('3'));
    assert_eq!(4, char_in_int('4'));
    assert_eq!(5, char_in_int('5'));
    assert_eq!(6, char_in_int('6'));
    assert_eq!(7, char_in_int('7'));
    assert_eq!(8, char_in_int('8'));
    assert_eq!(9, char_in_int('9'));
    assert_eq!(10, char_in_int('a'));
    assert_eq!(11, char_in_int('b'));
    assert_eq!(12, char_in_int('c'));
    assert_eq!(13, char_in_int('d'));
    assert_eq!(14, char_in_int('e'));
    assert_eq!(15, char_in_int('f'));
}

fn make_input(fs: &[String]) -> String {
    let mut s = String::new();
    for (j, f) in fs.iter().enumerate() {
        for (i,c) in f.chars().enumerate() {
            let mut tmp = format!("{}", c);
            if j > 0 && i%2==1{
                tmp = format!("{}", char_in_int(c));
            }
            if i == 0 {
                s = format!("{}\n{}", &s, tmp);
            } else {
                s = format!("{},{}", &s, tmp);
            }
        }
    }
    s[1..].to_string()
}

fn is_cross(p: &Pos, m: &HashMap<Pos, char>) -> bool {
    let c     = m.get(&p).unwrap();
    let up    = m.get(&Pos{x: p.x,     y: p.y - 1}).unwrap_or(&'.');
    let down  = m.get(&Pos{x: p.x,     y: p.y + 1}).unwrap_or(&'.');
    let left  = m.get(&Pos{x: p.x - 1, y: p.y    }).unwrap_or(&'.');
    let right = m.get(&Pos{x: p.x + 1, y: p.y    }).unwrap_or(&'.');
    [*c, *up, *down, *left, *right] == ['#','#','#','#','#']
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let prog = intcode::parse_from_str(&input);
    let map = move_robot(&prog);
    let mut m = HashMap::new();
    for row in 0..map.len() {
        for col in 0..map[row].len() {
            m.insert(Pos{x: col as i128, y: row as i128}, map[row][col]);
        }
    }
    let mut sum = 0;
    for row in 0..map.len() {
        for col in 0..map[row].len() {
            let p = Pos{x: col as i128, y: row as i128};
            if is_cross(&p, &m) {
                sum += p.x*p.y;
                m.insert(p.clone(), 'O');
            }
        }
    }
    print(&m, &'.');
    println!("{}", sum);
    let commands = find_path(&m);
    let cs : String = commands.iter().flat_map(|c| format!("{:?}", c).chars().collect::<Vec<_>>()).collect();
    let (main, a, b, c) = compress_to_funs(&cs);
    let prog_input = format!("{}\nn\n", make_input(&[main,a,b,c]));
    println!("{}", prog_input);
    println!("{:?}", prog_input.chars().map(|c| c as i32).collect::<Vec<_>>());

    let mut chars = prog_input.chars();
    let input = || { chars.next().map(|c| c as intcode::Word) };
    let mut last = 0;
    let output = |i: &intcode::Word| { if *i < 128 { print!("{}", *i as u8 as char); } last = *i; };
    let mut mem = prog.clone();
    mem[0] = 2;
    let prog = intcode::Program::new(&mem);
    intcode::run_internal(prog, input, output);
    println!("dust: {}", last);
}
