use std::{collections::HashSet, io::stdin, ops::Index};

fn step2(start: &str, prods: &[(&str, &str)]) -> HashSet<String> {
    let mut output: HashSet<String> = HashSet::default();
    for (from, to) in prods {
        for (i, _) in start.match_indices(from) {
            let mut out = start.to_owned();
            let r = i..(i + from.len());

            out.replace_range(r, to);
            output.insert(out);
        }
    }

    output
}

fn main() {
    let lines: Result<_, _> = stdin().lines().collect();
    let lines: Vec<String> = lines.unwrap();

    let mut s = lines.split(|l| l.is_empty());
    let prods = s.next().unwrap();
    let med: String = s.next().unwrap()[0].clone();

    let prods: Vec<(_, _)> = prods
        .into_iter()
        .map(|p| {
            let mut s = p.split(" => ");
            let from = s.next().unwrap();
            let to = s.next().unwrap();
            (from, to)
        })
        .collect();

    let output: HashSet<String> = step2(&med, &prods);

    println!("{}", output.len());

    let mut curr = med.clone();
    let mut count = 0;
    while curr != "e" {
        for (to, from) in &prods {
            if curr.contains(from) {
                curr = curr.replacen(from, to, 1);
                count += 1;
            }
        }
    }

    println!("{count}");
}
