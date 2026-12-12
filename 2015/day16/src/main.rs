#[macro_use]
extern crate lazy_static;

use std::io::{BufRead,BufReader};
use std::collections::HashMap;

use regex::Regex;
lazy_static! {
    static ref RE : Regex =
        Regex::new(r"Sue (\d+): (\w+): (\d+), (\w+): (\d+), (\w+): (\d+)").unwrap();
}

fn parse(s: &str) -> (String, HashMap<String, i32>) {
    let c = RE.captures(s).unwrap();
    let mut h = HashMap::new();
    let name = c[1].to_owned();
    h.insert(c[2].to_owned(), c[3].parse().unwrap());
    h.insert(c[4].to_owned(), c[5].parse().unwrap());
    h.insert(c[6].to_owned(), c[7].parse().unwrap());
    (name, h)
}

fn matching(exp: &HashMap<String, i32>, got: &HashMap<String, i32>) -> bool {
    for (name, val) in got {
        if exp[name] != *val {
            return false;
        }
    }
    true
}

fn matching2(aunt: &str, exp: &HashMap<String, i32>, got: &HashMap<String, i32>) -> bool {
    for (name, val) in got {
        if name == "cats" || name == "trees" {
            if exp[name] >= *val {
                return false;
            }
            continue;
        }
        if name == "pomeranians" || name == "goldfish" {
            if exp[name] <= *val {
                return false;
            }
            continue;
        }
        if exp[name] != *val {
            return false;
        }
    }
    true
}

fn main() {
    let expected : HashMap<String, i32> = [
        ("children".to_owned(), 3i32),
        ("cats".to_owned(), 7),
        ("samoyeds".to_owned(), 2),
        ("pomeranians".to_owned(), 3),
        ("akitas".to_owned(), 0),
        ("vizslas".to_owned(), 0),
        ("goldfish".to_owned(), 5),
        ("trees".to_owned(), 3),
        ("cars".to_owned(), 2),
        ("perfumes".to_owned(), 1)].into_iter().cloned().collect();


    let aunts : HashMap<_, _> = BufReader::new(std::io::stdin())
        .lines()
        .map(|r| parse(&r.unwrap()))
        .collect();
    dbg!(aunts.iter().find(|a| matching(&expected, a.1)).unwrap());
    dbg!(aunts.iter().find(|a| matching2(a.0, &expected, a.1)).unwrap());
    // dbg!(aunts);
    // 446 is too high
    // 316 part 2 is too low
}
