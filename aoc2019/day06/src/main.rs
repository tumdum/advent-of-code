use std::io::BufRead;
use std::collections::{HashSet,HashMap};

fn parse(s: &str) -> (String, String) {
    let mut i = s.split(')');
    let a = i.next().unwrap().to_owned();
    let b = i.next().unwrap().to_owned();
    (a, b)
}

fn path_from_to(from: &str, to: &str, rel: &HashMap<String, String>) -> Vec<String> {
    let mut path : Vec<String> = vec![];
    let mut current = from.to_owned();
    while current != to {
        current = rel[&current].to_owned();
        path.push(current.clone());
    }
    path
}

fn main() {
    let orbits : HashMap<_,_> = std::io::BufReader::new(std::io::stdin())
        .lines()
        .map(|l| parse(&l.unwrap()))
        .map(|p| (p.1, p.0))
        .collect();
    let all : HashSet<_> = orbits.keys().chain(orbits.values()).collect();
    println!("{}", all
            .iter()
            .map(|start| path_from_to(start, "COM", &orbits).len())
            .sum::<usize>());
    let p1 = path_from_to("YOU", "COM", &orbits);
    let p2 = path_from_to("SAN", "COM", &orbits);
    let p1set : HashSet<_> = p1.iter().collect();
    let p2set : HashSet<_> = p2.iter().collect();
    let common : HashSet<_> = p1set.intersection(&p2set).collect();
    let intersection_in_p1 = p1.iter().enumerate().find(|(_,x)| common.contains(x)).unwrap().0;
    let intersection_in_p2 = p2.iter().enumerate().find(|(_,x)| common.contains(x)).unwrap().0;
    let p1 = &p1[..intersection_in_p1];
    let p2 = &p2[..intersection_in_p2];
    println!("{}", p1.len() + p2.len());
}
