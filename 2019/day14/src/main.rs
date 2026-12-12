#[macro_use]
extern crate lazy_static;
use regex::Regex;
use std::collections::{BTreeMap};
use std::io::BufRead;

lazy_static! {
    static ref RE : Regex =
        Regex::new(r"^(.*) => (\d+) (.+)$").unwrap();
    static ref REQ : Regex =
        Regex::new(r"(\d+) ([A-Z]+)").unwrap();
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Rule {
    reqs: BTreeMap<String, i64>,
    amount: i64,
}

fn parse_line(s: &str) -> (String, Rule) {
    let cap = RE.captures(&s).unwrap();
    let mut req = BTreeMap::new();
    for pair in cap[1].split(", ") {
        let c = REQ.captures(pair).unwrap();
        req.insert(c[2].to_owned(), c[1].parse().unwrap());
    }
    (cap[3].to_owned(), Rule{
        reqs: req,
        amount: cap[2].parse().unwrap()})
}

#[cfg(test)]
fn parse(s: &str) -> BTreeMap<String, Rule> {
    s.split("\n").filter(|l| l.len() > 0).map(|l| parse_line(&l)).collect()
}

fn solve(
    mut req: BTreeMap<String, i64>,
    mut over: BTreeMap<String, i64>, 
    rules: &BTreeMap<String, Rule>) -> (i64, BTreeMap<String, i64>)
{
    if req.len() == 1 && req.contains_key("ORE") {
        return (req["ORE"], over);
    }
    let name;
    {
        let next = req.iter().filter(|p| p.0 != "ORE").next().unwrap().clone();
        name = next.0.clone();
        let amount = next.1;
        let amount = amount - over.get(&name).unwrap_or(&0);
        over.remove(&name);
        let r = rules.get(&name).unwrap();
        let times = (amount as f64/ r.amount as f64).ceil() as i64;
        let not_used = times*r.amount - amount;
        if not_used > 0 {
            *over.entry(name.clone()).or_insert(0) += not_used;
        }
        for (name, amount) in &r.reqs {
            *req.entry(name.to_string()).or_insert(0) += amount*times;
        }
    }
    req.remove(&name);
    solve(req, over, &rules)
}

fn solve_b(
    rules: &BTreeMap<String, Rule>) -> i64
{
    let mut fuel = 0;
    let mut ore = 1000000000000;
    let mut over = BTreeMap::new();
    loop {
        let (needed_ore, new_over) = solve([("FUEL".to_owned(), 1)].iter().cloned().collect(),
            over, &rules);
        if ore < needed_ore {
            break
        }
        ore = ore - needed_ore;
        over = new_over;
        fuel += 1;
    }
    fuel
}

fn main() {
    let lines : BTreeMap<_,_> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|l| parse_line(&l.unwrap()))
        .collect();
    let (part_a, _) = solve([("FUEL".to_owned(), 1)].iter().cloned().collect(), 
          BTreeMap::new(),
          &lines);
    println!("{}", part_a);
    println!("{}", solve_b(&lines));
}

#[test]
fn solve_test() {
    let input = include_str!("../input_test");
    let rules = parse(&input);
    assert_eq!(31, solve([("FUEL".to_owned(), 1)].iter().cloned().collect(), 
                        BTreeMap::new(),
                        &rules).0);

    let input = include_str!("../input_test2");
    let rules = parse(&input);
    assert_eq!(165, solve([("FUEL".to_owned(), 1)].iter().cloned().collect(), 
                        BTreeMap::new(),
                        &rules).0);

    let input = include_str!("../input_test3");
    let rules = parse(&input);
    assert_eq!(13312, solve([("FUEL".to_owned(), 1)].iter().cloned().collect(), 
                        BTreeMap::new(),
                        &rules).0);

    let input = include_str!("../input_test4");
    let rules = parse(&input);
    assert_eq!(180697, solve([("FUEL".to_owned(), 1)].iter().cloned().collect(), 
                        BTreeMap::new(),
                        &rules).0);

    let input = include_str!("../input_test5");
    let rules = parse(&input);
    assert_eq!(2210736, solve([("FUEL".to_owned(), 1)].iter().cloned().collect(), 
                        BTreeMap::new(),
                        &rules).0);
}

#[test]
fn solve_b_test() {
    let input = include_str!("../input_test5");
    let rules = parse(&input);
    assert_eq!(460664, solve_b(&rules));
}
