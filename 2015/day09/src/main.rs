use std::{
    collections::{HashMap, HashSet},
    io::stdin,
};

fn perms<'a, 'b>(input: &'b [&'a str]) -> Vec<Vec<&'a str>> {
    assert!(!input.is_empty());
    let mut ret: Vec<Vec<&str>> = vec![];
    if input.len() == 1 {
        ret.push(vec![&input[0]]);
    } else {
        for i in 0..input.len() {
            let v = input[i];
            let mut rest = input.to_vec();
            rest.remove(i);
            let mut rest = perms(&rest);
            for r in &mut rest {
                r.push(&v);
            }
            ret.extend_from_slice(&rest);
        }
    }
    ret
}

fn path_len(cities: &[&str], dists: &HashMap<(String, String), usize>) -> Option<usize> {
    let mut total = 0;
    for w in cities.windows(2) {
        let d = dists.get(&(w[0].to_owned(), w[1].to_owned()))?;
        total += d;
    }
    Some(total)
}

fn main() {
    let lines: Result<Vec<String>, _> = stdin().lines().collect();
    let lines = lines.unwrap();

    let mut dists: HashMap<(String, String), usize> = HashMap::new();
    for line in lines {
        let mut split = line.split(" = ");
        let cities = split.next().unwrap();
        let dist: usize = split.next().unwrap().parse().unwrap();
        let mut a_to_b = cities.split(" to ");
        let a = a_to_b.next().unwrap();
        let b = a_to_b.next().unwrap();

        dists.insert((a.to_owned(), b.to_owned()), dist);
        dists.insert((b.to_owned(), a.to_owned()), dist);
    }
    let cities: HashSet<String> = dists.keys().map(|(a, _)| a.clone()).collect();
    let cities: Vec<_> = cities.into_iter().collect();
    let refs: Vec<&str> = cities.iter().map(|s| s.as_str()).collect();

    let p = perms(&refs);
    let mut p: Vec<(Vec<_>, usize)> = p
        .into_iter()
        .flat_map(|cities| path_len(&cities, &dists).map(|d| (cities, d)))
        .collect();
    p.sort_unstable_by_key(|(_, d)| *d);
    dbg!(p.len());
    println!("{}", p.first().unwrap().1);
    println!("{}", p.last().unwrap().1);
}
