use std::{
    collections::{HashMap, hash_map::Entry},
    io::stdin,
};

fn hash(salt: &str, i: i64) -> String {
    let cand = format!("{salt}{i}");
    let h = md5::compute(cand);
    return format!("{h:x}");
}

fn shash(salt: &str, i: i64, n: usize) -> String {
    let mut curr = hash(&salt, i);
    for _ in 0..n {
        curr = format!("{:x}", md5::compute(&curr));
    }
    curr
}

fn in_row(s: &str, n: usize) -> Option<char> {
    let s: Vec<char> = s.chars().collect();
    for w in s.windows(n) {
        let f = w[0];
        if w.iter().all(|c| *c == f) {
            return Some(f);
        }
    }
    None
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();
    println!("{}", solve(&lines[0], hash));
    println!("{}", solve(&lines[0], |s, i| shash(s, i, 2016)));
}

fn solve(salt: &str, mk_hash: impl Fn(&str, i64) -> String) -> usize {
    let mut cache: HashMap<i64, String> = Default::default();
    let mut found = 0;

    for i in 0.. {
        let h = match cache.entry(i as i64) {
            Entry::Occupied(occupied_entry) => occupied_entry.get().clone(),
            Entry::Vacant(vacant_entry) => {
                let h = mk_hash(salt, i as i64);
                vacant_entry.insert(h).clone()
            }
        };

        if let Some(c) = in_row(&h, 3) {
            let needle = format!("{c}{c}{c}{c}{c}");
            for j in (i + 1)..=(i + 1000) {
                let h2 = match cache.entry(j as i64) {
                    Entry::Occupied(occupied_entry) => occupied_entry.get().clone(),
                    Entry::Vacant(vacant_entry) => {
                        let h = mk_hash(salt, j as i64);
                        vacant_entry.insert(h).clone()
                    }
                };
                if h2.contains(&needle) {
                    found += 1;
                    if found == 64 {
                        return i;
                    }
                    break;
                }
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash() {
        assert!(hash("abc", 18).contains("cc38887a5"));
        assert!(hash("abc", 39).contains("eee"));
        assert!(hash("abc", 816).contains("eeeee"));

        assert!(shash("abc", 0, 2016).starts_with("a107ff"));
    }
}
