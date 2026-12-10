use std::{collections::HashMap, io::stdin};

fn parse_line(l: &str) -> (String, i32, String) {
    let l = l.strip_suffix(".").unwrap();
    let s: Vec<_> = l.split_whitespace().collect();
    let who = s[0];
    let sign = if s[2] == "gain" { 1 } else { -1 };
    let amount: i32 = s[3].parse().unwrap();
    let with = *s.last().unwrap();
    let ret = (who.to_owned(), sign * amount, with.to_owned());
    ret
}

fn main() {
    let lines: Result<_, _> = stdin().lines().collect();
    let lines: Vec<String> = lines.unwrap();
    let lines: Vec<_> = lines.into_iter().map(|s| parse_line(&s)).collect();
    let mut happiness: HashMap<String, HashMap<String, i32>> = HashMap::default();
    for (who, amount, with) in lines {
        happiness.entry(who).or_default().insert(with, amount);
    }

    let old_names: Vec<String>;
    {
        let names: Vec<&str> = happiness.keys().map(|s| s.as_str()).collect();

        let max = perms(&names)
            .into_iter()
            .map(|order| score(&order, &happiness))
            .max()
            .unwrap();

        println!("{max}");
        old_names = names.into_iter().map(|s| s.to_owned()).collect();
    }

    for name in &old_names {
        happiness
            .entry(name.to_owned())
            .or_default()
            .insert("ME".to_owned(), 0);
        happiness
            .entry("ME".to_owned())
            .or_default()
            .insert(name.to_owned(), 0);
    }
    let names: Vec<&str> = happiness.keys().map(|s| s.as_str()).collect();

    let max = perms(&names)
        .into_iter()
        .map(|order| score(&order, &happiness))
        .max()
        .unwrap();

    println!("{max}");
}

fn score(order: &[&str], happiness: &HashMap<String, HashMap<String, i32>>) -> i32 {
    let mut total = 0;
    for w in order.windows(2) {
        let (l, r) = (w[0], w[1]);
        total += happiness[l][r];
        total += happiness[r][l];
    }
    let l = *order.last().unwrap();
    let r = *order.first().unwrap();
    total += happiness[l][r];
    total += happiness[r][l];
    total
}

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
