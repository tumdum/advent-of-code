use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::stdin,
};

type P = (i16, i16);
type Map = Vec<Vec<char>>;

const D: [P; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn find_poi(m: &Map) -> HashMap<char, P> {
    let mut ret: HashMap<char, P> = Default::default();
    let (w, h) = (m[0].len(), m.len());
    for y in 0..h {
        for x in 0..w {
            let p: P = (x.try_into().unwrap(), y.try_into().unwrap());
            if m[y][x] != '.' && m[y][x] != '#' {
                ret.insert(m[y][x], p);
            }
        }
    }
    ret
}

fn get(m: &Map, (x, y): P) -> Option<char> {
    if x < 0 || y < 0 || y >= m.len() as i16 {
        return None;
    }
    let row = &m[y as usize];
    if x >= row.len() as i16 {
        return None;
    }
    Some(row[x as usize])
}

fn best_path_len(m: &Map, from: P, to: P) -> usize {
    let mut seen: HashSet<P> = Default::default();
    let mut todo = VecDeque::new();
    todo.push_back((0, from));
    seen.insert(from);

    while let Some((d, (x, y))) = todo.pop_front() {
        if (x, y) == to {
            return d;
        }

        for (dx, dy) in D {
            let n = (x + dx, y + dy);
            if let Some(t) = get(m, n) {
                if t != '#' {
                    if !seen.contains(&n) {
                        todo.push_back((d + 1, n));
                        seen.insert(n);
                    }
                }
            }
        }
    }

    unreachable!();
}

fn assign_cost(points: &[P], best: &HashMap<(P, P), usize>) -> usize {
    points.windows(2).map(|w| best[&(w[0], w[1])]).sum()
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();

    let map: Vec<Vec<char>> = lines.into_iter().map(|l| l.chars().collect()).collect();
    let poi: HashMap<char, P> = find_poi(&map);

    let mut best_paths: HashMap<(P, P), usize> = Default::default();
    for (_, p1) in &poi {
        for (_, p2) in &poi {
            if p1 != p2 {
                let best_path = best_path_len(&map, *p1, *p2);
                best_paths.insert((*p1, *p2), best_path);
            }
        }
    }

    let points: Vec<P> = poi
        .iter()
        .filter(|(t, _)| **t != '0')
        .map(|(_, p)| *p)
        .collect();

    let perms: Vec<Vec<P>> = points.iter().copied().permutations(points.len()).collect();
    let zero: P = poi[&'0'];
    let perms: Vec<Vec<P>> = perms
        .into_iter()
        .map(|mut v| {
            v.insert(0, zero);
            v
        })
        .collect();

    println!(
        "{}",
        perms
            .clone()
            .into_iter()
            .map(|p| assign_cost(&p, &best_paths))
            .min()
            .unwrap()
    );

    let perms: Vec<Vec<P>> = perms
        .into_iter()
        .map(|mut v| {
            v.push(zero);
            v
        })
        .collect();
    println!(
        "{}",
        perms
            .clone()
            .into_iter()
            .map(|p| assign_cost(&p, &best_paths))
            .min()
            .unwrap()
    );
}
